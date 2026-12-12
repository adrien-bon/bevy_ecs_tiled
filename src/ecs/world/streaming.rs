//! Chunk management for Tiled worlds.
//!
//! This module implements logic spawning and despawning Tiled maps based on camera position
//! and streaming configuration. It allows for efficient rendering and memory management by only
//! keeping visible maps in memory, while removing those that are not currently in view.

use crate::prelude::*;
use bevy::{
    platform::collections::{HashMap, HashSet},
    prelude::*,
    shape::Aabb2d,
};

/// [`Component`] holding Tiled world streaming configuration.
///
/// World streaming only spawns the maps of a world which are close to a [`Camera`], and despawns the others.
///
/// Must be added to the [`Entity`] holding the world.
#[derive(Component, Default, Reflect, Copy, Clone, PartialEq, Debug)]
#[reflect(Component, Default, Debug, PartialEq)]
pub enum TiledWorldStreaming {
    /// No streaming: all the maps of the world are spawned.
    #[default]
    Disabled,
    /// Only spawn the maps overlapping an area centered on each [`Camera`] (using its [`GlobalTransform`]).
    ///
    /// The value is the half size of this area, in screen pixels: a map is spawned if its bounding box overlaps
    /// the `[camera - area * scale, camera + area * scale]` rectangle, where `scale` is the camera
    /// [`OrthographicProjection::scale`] (ie. its zoom level, `1.` for other projections).
    /// The area then covers the same part of the screen whatever the camera zoom.
    Area(Vec2),
}

impl TiledWorldStreaming {
    /// Only spawn the maps within `half_width` and `half_height` screen pixels around each [`Camera`].
    pub fn new(half_width: f32, half_height: f32) -> Self {
        Self::Area(Vec2::new(half_width, half_height))
    }

    /// Half size of the area around each [`Camera`] where maps are spawned, or [`None`] if streaming is disabled.
    pub fn area(&self) -> Option<Vec2> {
        match self {
            Self::Disabled => None,
            Self::Area(area) => Some(*area),
        }
    }

    /// Area around the given [`Camera`] where maps are spawned, in world space,
    /// or [`None`] if streaming is disabled.
    ///
    /// The area is scaled according to the camera [`OrthographicProjection::scale`].
    pub(crate) fn camera_area(
        &self,
        camera_transform: &GlobalTransform,
        projection: Option<&Projection>,
    ) -> Option<Aabb2d> {
        let scale = match projection {
            Some(Projection::Orthographic(ortho)) => ortho.scale,
            _ => 1.,
        };
        self.area()
            .map(|area| Aabb2d::new(camera_transform.translation().truncate(), area * scale))
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.register_type::<TiledWorldStreaming>();
    app.add_systems(
        PostUpdate,
        handle_world_streaming.in_set(TiledPostUpdateSystems::HandleWorldStreaming),
    );
}

fn handle_world_streaming(
    // Do not filter on `Changed<Transform>`: we need all cameras every frame, otherwise
    // a frame where no camera moved would be seen as "no map visible" and despawn every map.
    //
    // Use the camera `GlobalTransform` so cameras with a parent (for instance following a player) are
    // handled: since this system runs before transform propagation, it is the one of the previous frame.
    camera_query: Query<(&GlobalTransform, Option<&Projection>), With<Camera>>,
    worlds: Res<Assets<TiledWorldAsset>>,
    maps: Res<Assets<TiledMapAsset>>,
    asset_server: Res<AssetServer>,
    mut commands: Commands,
    world_query: Query<(
        Entity,
        &TiledWorld,
        &GlobalTransform,
        &TiledWorldStreaming,
        &TilemapAnchor,
        super::TiledWorldInheritedSettings,
    )>,
    maps_query: Query<(Entity, &TiledWorldReference)>,
) {
    for (
        world_entity,
        world_handle,
        world_transform,
        world_streaming,
        anchor,
        inherited_settings,
    ) in world_query.iter()
    {
        // Make sure we have a valid reference on a fully loaded world asset
        let Some(tiled_world) = asset_server
            .get_recursive_dependency_load_state(&world_handle.0)
            .and_then(|state| {
                if state.is_loaded() {
                    return worlds.get(&world_handle.0);
                }
                None
            })
        else {
            continue;
        };

        // Maps of this world which are currently spawned
        let spawned: HashMap<WorldMapId, Entity> = maps_query
            .iter()
            .filter(|(_, world_map)| world_map.world == world_entity)
            .map(|(entity, world_map)| (world_map.map_id, entity))
            .collect();

        let mut to_remove = Vec::new();
        let mut to_spawn = Vec::new();

        if world_streaming.area().is_some() {
            // A map can be visible from several cameras: only consider it once
            let mut visible_maps = HashSet::new();
            let cameras: Vec<Aabb2d> = camera_query
                .iter()
                .filter_map(|(transform, projection)| {
                    world_streaming.camera_area(transform, projection)
                })
                .collect();
            // Check which map is visible by testing them against each camera (if there are multiple)
            // If map bounding box overlaps with the camera view, it is visible
            tiled_world.for_each_map(&maps, world_transform, anchor, |idx, corners| {
                if cameras.iter().any(|c| rect_intersects_aabb(&corners, c)) {
                    visible_maps.insert(idx);
                }
            });

            // All the maps that are visible but not already spawned should be spawned
            for idx in &visible_maps {
                if !spawned.contains_key(idx) {
                    to_spawn.push(*idx);
                }
            }

            // All the maps that are spawned but not visible should be removed
            for (idx, map_entity) in &spawned {
                if !visible_maps.contains(idx) {
                    to_remove.push((*idx, *map_entity));
                }
            }
        } else {
            // No streaming: spawn all the maps which are not spawned yet
            for idx in 0..tiled_world.maps.len() {
                let idx = WorldMapId(idx as u32);
                if !spawned.contains_key(&idx) {
                    to_spawn.push(idx);
                }
            }
        }

        // Despawn maps
        for (idx, map_entity) in to_remove {
            debug!("Despawn map (index = {}, entity = {:?})", idx, map_entity);
            commands.entity(map_entity).despawn();
        }

        // Spawn maps
        for idx in to_spawn {
            let Some((_, handle)) = tiled_world.maps.get(idx.0 as usize) else {
                continue;
            };
            let Some(translation) = tiled_world.map_translation(idx, maps.get(handle), anchor)
            else {
                continue;
            };
            // Force map anchor to TopLeft: everything is handled at world level.
            let anchor = TilemapAnchor::TopLeft;
            let map_entity = commands
                .spawn((
                    ChildOf(world_entity),
                    TiledWorldReference {
                        world: world_entity,
                        map_id: idx,
                    },
                    TiledMap(handle.clone()),
                    Transform::from_translation(translation.extend(0.0)),
                    anchor,
                    super::inherited_settings(inherited_settings),
                ))
                .id();
            debug!(
                "Spawn map (index = {}, handle = {:?},  entity = {:?})",
                idx, handle, map_entity
            );
        }
    }
}

/// Whether a (possibly rotated) rectangle, given by its 4 corners in order, intersects an [`Aabb2d`].
///
/// Uses the separating axis theorem: both shapes are convex, so they do not intersect if and only if
/// their projections do not overlap on one of the axes given by their edges normals.
fn rect_intersects_aabb(corners: &[Vec2; 4], aabb: &Aabb2d) -> bool {
    let aabb_corners = [
        Vec2::new(aabb.min.x, aabb.min.y),
        Vec2::new(aabb.min.x, aabb.max.y),
        Vec2::new(aabb.max.x, aabb.max.y),
        Vec2::new(aabb.max.x, aabb.min.y),
    ];
    let project = |points: &[Vec2; 4], axis: Vec2| {
        points.iter().fold((f32::MAX, f32::MIN), |(min, max), p| {
            let d = p.dot(axis);
            (min.min(d), max.max(d))
        })
    };
    [
        Vec2::X,
        Vec2::Y,
        (corners[1] - corners[0]).perp(),
        (corners[2] - corners[1]).perp(),
    ]
    .into_iter()
    .all(|axis| {
        let (min_a, max_a) = project(corners, axis);
        let (min_b, max_b) = project(&aabb_corners, axis);
        min_a <= max_b && min_b <= max_a
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ecs::world::tests::{load_world, spawned_maps};

    fn streaming_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin));
        app.add_plugins((
            crate::asset::cache::plugin,
            crate::asset::map::plugin,
            crate::asset::world::plugin,
        ));
        app.add_systems(PostUpdate, handle_world_streaming);
        app
    }

    #[test]
    fn static_camera_keeps_visible_maps_spawned() {
        let mut app = streaming_app();
        let handle = load_world(&mut app, "tests/chunking/two_maps.world");

        // Camera at origin only overlaps the first map (second one is 1000px away)
        app.world_mut()
            .spawn((Camera::default(), Transform::default()));
        let world_entity = app
            .world_mut()
            .spawn((TiledWorld(handle), TiledWorldStreaming::new(100., 100.)))
            .id();

        // The camera never moves: maps must stay spawned over several frames
        let mut first_map = None;
        for frame in 0..5 {
            app.update();
            let maps = spawned_maps(&mut app, world_entity);
            assert_eq!(
                maps.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
                vec![WorldMapId(0)],
                "unexpected spawned maps at frame {frame}"
            );
            // The same map entity is kept
            assert_eq!(*first_map.get_or_insert(maps[0].1), maps[0].1);
        }

        // A map despawned outside of streaming is spawned again if visible
        app.world_mut().entity_mut(first_map.unwrap()).despawn();
        app.update();
        let maps = spawned_maps(&mut app, world_entity);
        assert_eq!(
            maps.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
            vec![WorldMapId(0)]
        );
        assert_ne!(Some(maps[0].1), first_map);
    }

    /// Maps are spawned according to their actual boundaries, which follow the world rotation:
    /// a camera located in the axis-aligned bounding box of a rotated map, but outside the map itself,
    /// does not see this map.
    #[test]
    fn rotated_world_uses_map_boundaries() {
        let mut app = streaming_app();
        let handle = load_world(&mut app, "tests/chunking/two_maps.world");

        // With a TopLeft anchor, first map (64x64 px) covers x in [0, 64] and y in [-64, 0].
        // Once rotated by 45 degrees around the world origin, it becomes a diamond whose corners
        // are (0, 0), (45.25, 45.25), (90.5, 0) and (45.25, -45.25).
        let transform = Transform::from_rotation(Quat::from_rotation_z(45f32.to_radians()));
        let camera = app
            .world_mut()
            .spawn((Camera::default(), Transform::default()))
            .id();
        let world_entity = app
            .world_mut()
            .spawn((
                TiledWorld(handle),
                TiledWorldStreaming::new(1., 1.),
                TilemapAnchor::TopLeft,
                transform,
                GlobalTransform::from(transform),
            ))
            .id();

        for (position, expected) in [
            // Inside the diamond
            (Vec2::new(45., 0.), vec![WorldMapId(0)]),
            // Inside the axis-aligned bounding box of the diamond, but outside the diamond
            (Vec2::new(10., 35.), vec![]),
            (Vec2::new(80., -35.), vec![]),
        ] {
            app.world_mut()
                .get_mut::<Transform>(camera)
                .unwrap()
                .translation = position.extend(0.);
            for _ in 0..3 {
                app.update();
            }
            let spawned: Vec<WorldMapId> = spawned_maps(&mut app, world_entity)
                .into_iter()
                .map(|(id, _)| id)
                .collect();
            assert_eq!(spawned, expected, "camera at {position}");
        }
    }

    /// Streaming area is given in screen pixels: it grows with the camera zoom level.
    #[test]
    fn streaming_area_follows_camera_zoom() {
        let mut app = streaming_app();
        let handle = load_world(&mut app, "tests/chunking/two_maps.world");

        // With a TopLeft anchor, first map (64x64 px) covers x in [0, 64] and y in [-64, 0]:
        // camera is 36 px away from its right edge.
        let camera = app
            .world_mut()
            .spawn((
                Camera::default(),
                Transform::from_xyz(100., -32., 0.),
                Projection::Orthographic(OrthographicProjection::default_2d()),
            ))
            .id();
        let world_entity = app
            .world_mut()
            .spawn((
                TiledWorld(handle),
                TiledWorldStreaming::new(10., 10.),
                TilemapAnchor::TopLeft,
            ))
            .id();

        for (scale, expected) in [
            // Area covers x in [90, 110]
            (1., vec![]),
            // Zoom out: area covers x in [60, 140]
            (4., vec![WorldMapId(0)]),
            // Zoom in again
            (0.5, vec![]),
        ] {
            let mut projection = app.world_mut().get_mut::<Projection>(camera).unwrap();
            let Projection::Orthographic(ortho) = projection.as_mut() else {
                unreachable!();
            };
            ortho.scale = scale;
            for _ in 0..3 {
                app.update();
            }
            let spawned: Vec<WorldMapId> = spawned_maps(&mut app, world_entity)
                .into_iter()
                .map(|(id, _)| id)
                .collect();
            assert_eq!(spawned, expected, "camera scale {scale}");
        }
    }

    /// Streaming area is centered on the camera global position: a camera child of another
    /// entity (for instance following a player) sees the maps around its actual position.
    #[test]
    fn streaming_area_follows_camera_global_position() {
        let mut app = streaming_app();
        let handle = load_world(&mut app, "tests/chunking/two_maps.world");

        // With a TopLeft anchor, first map (64x64 px) covers x in [0, 64] and y in [-64, 0],
        // second map covers x in [1000, 1064] and the same y range.
        let parent = app.world_mut().spawn(Transform::default()).id();
        app.world_mut().spawn((
            Camera::default(),
            Transform::from_xyz(32., -32., 0.),
            ChildOf(parent),
        ));
        let world_entity = app
            .world_mut()
            .spawn((
                TiledWorld(handle),
                TiledWorldStreaming::new(10., 10.),
                TilemapAnchor::TopLeft,
            ))
            .id();

        for (parent_position, expected) in [
            // Camera is at (32, -32): it sees the first map
            (Vec2::ZERO, vec![WorldMapId(0)]),
            // Camera local position does not change, but its global position is (1032, -32)
            (Vec2::new(1000., 0.), vec![WorldMapId(1)]),
        ] {
            app.world_mut()
                .get_mut::<Transform>(parent)
                .unwrap()
                .translation = parent_position.extend(0.);
            for _ in 0..3 {
                app.update();
            }
            let spawned: Vec<WorldMapId> = spawned_maps(&mut app, world_entity)
                .into_iter()
                .map(|(id, _)| id)
                .collect();
            assert_eq!(spawned, expected, "camera parent at {parent_position}");
        }
    }

    #[test]
    fn rect_aabb_intersection() {
        let aabb = |center: Vec2| Aabb2d::new(center, Vec2::splat(1.));
        let square = [
            Vec2::new(0., 0.),
            Vec2::new(0., 10.),
            Vec2::new(10., 10.),
            Vec2::new(10., 0.),
        ];
        // Axis-aligned rectangle
        assert!(rect_intersects_aabb(&square, &aabb(Vec2::new(5., 5.))));
        assert!(rect_intersects_aabb(&square, &aabb(Vec2::new(10.5, 5.))));
        assert!(!rect_intersects_aabb(&square, &aabb(Vec2::new(12., 5.))));
        // Rectangle containing the AABB and AABB containing the rectangle
        assert!(rect_intersects_aabb(&square, &aabb(Vec2::new(2., 2.))));
        assert!(rect_intersects_aabb(
            &square,
            &Aabb2d::new(Vec2::splat(5.), Vec2::splat(100.))
        ));

        // Same square rotated by 45 degrees around its center
        let rotation = Rot2::degrees(45.);
        let center = Vec2::splat(5.);
        let diamond = square.map(|p| center + rotation * (p - center));
        assert!(rect_intersects_aabb(&diamond, &aabb(center)));
        // Tip of the diamond
        assert!(rect_intersects_aabb(
            &diamond,
            &aabb(Vec2::new(5. + 50f32.sqrt() + 0.5, 5.))
        ));
        // In the diamond AABB corner, but outside the diamond
        assert!(!rect_intersects_aabb(&diamond, &aabb(Vec2::new(11., 11.))));
        assert!(!rect_intersects_aabb(&diamond, &aabb(Vec2::new(-1., -1.))));
    }
}
