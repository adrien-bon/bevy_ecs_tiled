//! Debug plugin for visualizing Tiled maps bounding boxes.
//!
//! This module provides a plugin and configuration for drawing the bounding box (AABB)
//! of the rendered tiles of each Tiled map using Bevy [`Gizmos`]. The AABB is computed in the map local space,
//! so the drawn box follows the map [`Transform`] (including rotation and scale). It is useful for debugging
//! map placement, anchoring and coordinate conversions.
//!
//! The AABB contains the tiles images, which can be bigger than the map grid cells (for instance isometric
//! tiles drawing a building). When enabled, the plugin draws two rectangles for each map, computed differently:
//!   - the AABB of the map tilemaps, as computed by `bevy_ecs_tilemap` helpers (ie. where tiles are rendered);
//!   - the AABB obtained by converting the map corners from Tiled coordinates using
//!     [`TiledMapAsset::world_space_from_tiled_position`], enlarged to contain tiles images
//!     (see [`TiledMapAsset::render_aabb`]). This is the AABB used by world streaming to decide whether
//!     a map should be spawned.
//!
//! Both rectangles should overlap: any mismatch hints at an issue in coordinates conversion.

use super::tiled_debug_gizmos_enabled;
use crate::prelude::*;
use bevy::{
    color::palettes::css::{AQUA, ORANGE},
    prelude::*,
};

/// Configuration for the [`TiledDebugMapAabbPlugin`].
///
/// Allows customization of the appearance of the rectangles [`Gizmos`] drawn for each map.
#[derive(Resource, Reflect, Copy, Clone, Debug)]
#[reflect(Resource, Debug)]
pub struct TiledDebugMapAabbConfig {
    /// [`Color`] of the [`Gizmos`] for the map tiles grid AABB as computed by `bevy_ecs_tilemap`.
    ///
    /// If [`None`], this AABB will not be displayed.
    pub tilemap_aabb_color: Option<Color>,
    /// [`Color`] of the [`Gizmos`] for the map AABB as computed using
    /// [`TiledMapAsset::world_space_from_tiled_position`].
    ///
    /// If [`None`], this AABB will not be displayed.
    pub tiled_aabb_color: Option<Color>,
}

impl Default for TiledDebugMapAabbConfig {
    fn default() -> Self {
        Self {
            tilemap_aabb_color: Some(Color::from(ORANGE)),
            tiled_aabb_color: Some(Color::from(AQUA)),
        }
    }
}

/// Debug [`Plugin`] for visualizing Tiled maps bounding boxes.
///
/// Add this plugin to your app to display, for each [`TiledMap`], three colored rectangles:
/// - the AABB of the map tiles grid as computed by `bevy_ecs_tilemap` (ie. where tiles are rendered),
/// - the map AABB obtained by converting the map corners from Tiled coordinates to world space,
/// - the AABB of the map rendered tiles, including tiles images overflowing the grid
///   (also used by world streaming).
///
/// If the first two rectangles do not overlap, there is probably an issue with coordinates conversion.
///
/// Note that for infinite maps, the AABB only covers the chunks containing tiles: objects
/// located outside of these chunks will lie outside of the AABB.
///
/// # Example
/// ```rust,no_run
/// use bevy::prelude::*;
/// use bevy_ecs_tiled::prelude::*;
///
/// App::new()
///     .add_plugins(TiledDebugMapAabbPlugin::default());
/// ```
#[derive(Default, Copy, Clone, Debug)]
pub struct TiledDebugMapAabbPlugin(pub TiledDebugMapAabbConfig);

impl Plugin for TiledDebugMapAabbPlugin {
    fn build(&self, app: &mut bevy::prelude::App) {
        app.register_type::<TiledDebugMapAabbConfig>()
            .insert_resource(self.0)
            .init_gizmo_group::<TiledDebugGizmos>()
            .add_systems(Update, draw_maps_aabb.run_if(tiled_debug_gizmos_enabled));
    }
}

fn draw_maps_aabb(
    map_query: Query<(&TiledMap, &GlobalTransform, &TilemapAnchor)>,
    assets: Res<Assets<TiledMapAsset>>,
    config: Res<TiledDebugMapAabbConfig>,
    mut gizmos: Gizmos<TiledDebugGizmos>,
) {
    if config.tilemap_aabb_color.is_none() && config.tiled_aabb_color.is_none() {
        return;
    }
    for (tiled_map, transform, anchor) in map_query.iter() {
        let Some(map_asset) = assets.get(&tiled_map.0) else {
            continue;
        };
        if let Some(color) = config.tilemap_aabb_color {
            draw_aabb(
                &mut gizmos,
                transform,
                tilemap_corners(map_asset, anchor),
                color,
            );
        }
        if let Some(color) = config.tiled_aabb_color {
            draw_aabb(
                &mut gizmos,
                transform,
                tiled_corners(map_asset, anchor),
                color,
            );
        }
    }
}

/// Rendered tiles corners, relative to the map entity, as computed by `bevy_ecs_tilemap`.
///
/// Each tileset used by the map tiles layers is rendered using its own tilemap: compute the AABB
/// of each of these tilemaps as they are spawned (see `tilemap_bundle()`), then merge them.
fn tilemap_corners(map_asset: &TiledMapAsset, anchor: &TilemapAnchor) -> [Vec2; 4] {
    let map_type = map_asset.map_type;
    let grid_size = map_asset.grid_size;
    let map_size = map_asset.tilemap_size;
    let tilemap_aabb = |tile_size: TilemapTileSize, offset: Vec2| {
        // Border of the AABB already accounts for tiles bigger than the grid
        let aabb = chunk_aabb(
            UVec2::new(map_size.x - 1, map_size.y - 1),
            &grid_size,
            &tile_size,
            &map_type,
        );
        let offset = offset + anchor.as_offset(&map_size, &grid_size, &tile_size, &map_type);
        Rect::from_corners(
            Vec2::new(aabb.min().x, aabb.min().y) + offset,
            Vec2::new(aabb.max().x, aabb.max().y) + offset,
        )
    };
    let aabb = map_asset
        .tiles_tilesets
        .iter()
        .filter_map(|id| map_asset.tilesets.get(id))
        .map(|tileset| {
            let tileset = &tileset.tileset;
            tilemap_aabb(
                TilemapTileSize::new(tileset.tile_width as f32, tileset.tile_height as f32),
                crate::asset::helpers::tilemap_offset(map_asset, tileset),
            )
        })
        .reduce(|a, b| a.union(b))
        // Map without any tile: only consider its grid
        .unwrap_or_else(|| tilemap_grid_aabb(map_asset, anchor));
    rect_corners(aabb)
}

/// Map grid AABB, relative to the map entity, as computed by `bevy_ecs_tilemap`.
///
/// Only consider the grid footprint, not the tiles images.
fn tilemap_grid_aabb(map_asset: &TiledMapAsset, anchor: &TilemapAnchor) -> Rect {
    let map_type = map_asset.map_type;
    let grid_size = map_asset.grid_size;
    let map_size = map_asset.tilemap_size;
    let aabb = chunk_aabb(
        UVec2::new(map_size.x - 1, map_size.y - 1),
        &grid_size,
        &TilemapTileSize::new(grid_size.x, grid_size.y),
        &map_type,
    );
    // Anchor offset still depends on the actual tile size
    let offset = anchor.as_offset(
        &map_size,
        &grid_size,
        &map_asset.largest_tile_size,
        &map_type,
    );
    Rect::from_corners(
        Vec2::new(aabb.min().x, aabb.min().y) + offset,
        Vec2::new(aabb.max().x, aabb.max().y) + offset,
    )
}

/// Rendered tiles corners, relative to the map entity, as computed by converting
/// Tiled coordinates using [`TiledMapAsset::world_space_from_tiled_position`].
fn tiled_corners(map_asset: &TiledMapAsset, anchor: &TilemapAnchor) -> [Vec2; 4] {
    rect_corners(map_asset.render_aabb(anchor))
}

fn rect_corners(aabb: Rect) -> [Vec2; 4] {
    [
        Vec2::new(aabb.min.x, aabb.min.y),
        Vec2::new(aabb.min.x, aabb.max.y),
        Vec2::new(aabb.max.x, aabb.max.y),
        Vec2::new(aabb.max.x, aabb.min.y),
    ]
}

fn draw_aabb(
    gizmos: &mut Gizmos<TiledDebugGizmos>,
    transform: &GlobalTransform,
    corners: [Vec2; 4],
    color: Color,
) {
    // Compute the AABB in map local space, then transform its corners to world space:
    // the resulting box follows the map rotation and scale. Computing the AABB after
    // transforming the corners would give different results for non-rectangular
    // corners (eg. isometric maps diamond) as soon as the map is rotated.
    let aabb = Aabb2d::from_point_cloud(Isometry2d::IDENTITY, &corners);
    let [a, b, c, d] = [
        Vec2::new(aabb.min.x, aabb.min.y),
        Vec2::new(aabb.min.x, aabb.max.y),
        Vec2::new(aabb.max.x, aabb.max.y),
        Vec2::new(aabb.max.x, aabb.min.y),
    ]
    .map(|p| transform.transform_point(p.extend(0.)).truncate());
    gizmos.linestrip_2d([a, b, c, d, a], color);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::asset::LoadState;
    use std::time::{Duration, Instant};

    const ANCHORS: [TilemapAnchor; 11] = [
        TilemapAnchor::None,
        TilemapAnchor::TopLeft,
        TilemapAnchor::TopRight,
        TilemapAnchor::TopCenter,
        TilemapAnchor::CenterRight,
        TilemapAnchor::CenterLeft,
        TilemapAnchor::BottomLeft,
        TilemapAnchor::BottomRight,
        TilemapAnchor::BottomCenter,
        TilemapAnchor::Center,
        TilemapAnchor::Custom(Vec2::new(0.25, -0.1)),
    ];

    fn maps_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Image>();
        app.init_asset::<TextureAtlasLayout>();
        app.add_plugins((crate::asset::cache::plugin, crate::asset::map::plugin));
        app
    }

    /// Load the map at the given path, relative to the `assets` directory.
    fn load_map(app: &mut App, path: &str) -> Handle<TiledMapAsset> {
        let handle: Handle<TiledMapAsset> =
            app.world().resource::<AssetServer>().load(path.to_owned());
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            assert!(
                Instant::now() < deadline,
                "{path}: map did not load in time"
            );
            app.update();
            match app.world().resource::<AssetServer>().load_state(&handle) {
                LoadState::Loaded => return handle,
                LoadState::Failed(error) => panic!("{path}: failed to load: {error}"),
                _ => std::thread::sleep(Duration::from_millis(1)),
            }
        }
    }

    /// Load all maps from the given `assets` sub-directories.
    fn load_maps(dirs: &[&str]) -> (App, Vec<(String, Handle<TiledMapAsset>)>) {
        let mut app = maps_app();
        let mut maps = vec![];
        for dir in dirs {
            for entry in std::fs::read_dir(format!("assets/{dir}")).unwrap() {
                let path = entry.unwrap().path();
                if path.extension().is_none_or(|ext| ext != "tmx") {
                    continue;
                }
                let path = format!("{dir}/{}", path.file_name().unwrap().to_string_lossy());
                let handle = load_map(&mut app, &path);
                maps.push((path, handle));
            }
        }
        assert!(!maps.is_empty());
        (app, maps)
    }

    fn aabb(corners: [Vec2; 4]) -> Aabb2d {
        Aabb2d::from_point_cloud(Isometry2d::IDENTITY, &corners)
    }

    /// Map grid AABB computed from Tiled coordinates conversion must match the one
    /// computed by `bevy_ecs_tilemap`, whatever the map orientation and anchor.
    #[test]
    fn tiled_grid_aabb_matches_tilemap_grid_aabb() {
        let (app, maps) = load_maps(&["maps/orthogonal", "maps/isometric", "maps/hexagonal"]);
        let assets = app.world().resource::<Assets<TiledMapAsset>>();
        for (path, handle) in maps {
            let map_asset = assets.get(&handle).unwrap();
            for anchor in ANCHORS {
                let tilemap = tilemap_grid_aabb(map_asset, &anchor);
                let tiled = map_asset.local_aabb(&anchor);
                assert!(
                    tilemap.min.abs_diff_eq(tiled.min, 0.01)
                        && tilemap.max.abs_diff_eq(tiled.max, 0.01),
                    "{path} ({anchor:?}): tilemap grid AABB {tilemap:?} != tiled grid AABB {tiled:?}"
                );
            }
        }
    }

    /// Rendered tiles AABB computed from Tiled coordinates conversion must match the one
    /// computed by `bevy_ecs_tilemap`, whatever the map orientation and anchor.
    #[test]
    fn tiled_aabb_matches_tilemap_aabb() {
        let (app, maps) = load_maps(&[
            "maps/orthogonal",
            "maps/isometric",
            "maps/hexagonal",
            "worlds/isometric",
        ]);
        let assets = app.world().resource::<Assets<TiledMapAsset>>();
        for (path, handle) in maps {
            let map_asset = assets.get(&handle).unwrap();
            for anchor in ANCHORS {
                let tilemap = aabb(tilemap_corners(map_asset, &anchor));
                let tiled = aabb(tiled_corners(map_asset, &anchor));
                assert!(
                    tilemap.min.abs_diff_eq(tiled.min, 0.01)
                        && tilemap.max.abs_diff_eq(tiled.max, 0.01),
                    "{path} ({anchor:?}): tilemap AABB {tilemap:?} != tiled AABB {tiled:?}"
                );
            }
        }
    }

    /// For isometric maps, Tiled "screen" origin (used to position image layers) is located
    /// `map.height * tile_width / 2` pixels on the left of tile `(0, 0)` top corner.
    ///
    /// Expected position is computed from `bevy_ecs_tilemap` tiles positions.
    #[test]
    fn isometric_screen_origin() {
        let (app, maps) = load_maps(&["maps/isometric"]);
        let assets = app.world().resource::<Assets<TiledMapAsset>>();
        for (path, handle) in maps {
            let map_asset = assets.get(&handle).unwrap();
            let grid_size = map_asset.grid_size;
            let map_size = map_asset.tilemap_size;
            // Top-left tile in bevy_ecs_tilemap coordinates (Y axis is flipped)
            // and its coordinates in Tiled (offset by the top-left chunk for infinite maps)
            let tile_pos = TilePos::new(0, map_size.y - 1);
            let tiled_tile = Vec2::new(
                (map_asset.topleft_chunk.0 * tiled::ChunkData::WIDTH as i32) as f32,
                (map_asset.topleft_chunk.1 * tiled::ChunkData::HEIGHT as i32) as f32,
            );
            // Tiled screen position of this tile top corner, relative to Tiled screen origin
            let tiled_screen = Vec2::new(
                (tiled_tile.x - tiled_tile.y + map_asset.map.height as f32) * grid_size.x / 2.,
                (tiled_tile.x + tiled_tile.y) * grid_size.y / 2.,
            );
            for anchor in ANCHORS {
                let top_corner = tile_pos.center_in_world(
                    &map_size,
                    &grid_size,
                    &map_asset.largest_tile_size,
                    &map_asset.map_type,
                    &anchor,
                ) + Vec2::new(0., grid_size.y / 2.);
                // Tiled Y axis points down
                let expected = top_corner + Vec2::new(-tiled_screen.x, tiled_screen.y);
                let origin = map_asset.screen_origin(&anchor);
                assert!(
                    origin.abs_diff_eq(expected, 0.01),
                    "{path} ({anchor:?}): screen origin {origin:?} != expected {expected:?}"
                );
            }
        }
    }

    /// Tiles layers of a map, including the ones nested in group layers.
    fn tiles_layers<'a>(
        layers: impl Iterator<Item = tiled::Layer<'a>>,
        out: &mut Vec<tiled::TileLayer<'a>>,
    ) {
        for layer in layers {
            match layer.layer_type() {
                tiled::LayerType::Tiles(tiles_layer) => out.push(tiles_layer),
                tiled::LayerType::Group(group) => tiles_layers(group.layers(), out),
                _ => {}
            }
        }
    }

    /// Rendered tiles AABB must contain the map grid AABB and the image of each tile,
    /// as positioned when rendering the map.
    #[test]
    #[cfg_attr(
        feature = "atlas",
        ignore = "image collection tilesets are skipped with the atlas feature"
    )]
    fn render_aabb_contains_tiles_images() {
        let (app, maps) = load_maps(&[
            "maps/orthogonal",
            "maps/isometric",
            "maps/hexagonal",
            "worlds/isometric",
        ]);
        let assets = app.world().resource::<Assets<TiledMapAsset>>();
        let mut errors = vec![];
        for (path, handle) in maps {
            let map_asset = assets.get(&handle).unwrap();
            let mut layers = vec![];
            tiles_layers(map_asset.map.layers(), &mut layers);
            for anchor in ANCHORS {
                let render = map_asset.render_aabb(&anchor);
                let grid = map_asset.local_aabb(&anchor);
                if !render.contains(grid.min) || !render.contains(grid.max) {
                    errors.push(format!(
                        "{path} ({anchor:?}): render AABB {render:?} does not contain grid AABB {grid:?}"
                    ));
                }
                for layer in &layers {
                    map_asset.for_each_tile(layer, |layer_tile, _, tile_pos, _| {
                        let tileset = layer_tile.get_tileset();
                        // Same tile size and anchor as the tilemap rendering this tile
                        let tile_size =
                            TilemapTileSize::new(tileset.tile_width as f32, tileset.tile_height as f32);
                        let center = tile_pos.center_in_world(
                            &map_asset.tilemap_size,
                            &map_asset.grid_size,
                            &tile_size,
                            &map_asset.map_type,
                            &anchor,
                        ) + crate::asset::helpers::tilemap_offset(map_asset, tileset);
                        let half_size = Vec2::new(tile_size.x, tile_size.y) / 2.;
                        let image = Rect::from_corners(center - half_size, center + half_size);
                        if !render.inflate(0.01).contains(image.min)
                            || !render.inflate(0.01).contains(image.max)
                        {
                            errors.push(format!(
                                "{path} ({anchor:?}): render AABB {render:?} does not contain tile {tile_pos:?} image {image:?}"
                            ));
                        }
                    });
                }
            }
        }
        // Only report a few errors
        errors.truncate(20);
        assert!(errors.is_empty(), "\n{}", errors.join("\n"));
    }

    /// Only the tilesets used by tiles layers are taken into account: a tileset only used by objects,
    /// with images much bigger than the grid, does not change the rendered tiles AABB.
    #[test]
    #[cfg_attr(
        feature = "atlas",
        ignore = "image collection tilesets are skipped with the atlas feature"
    )]
    fn render_aabb_ignores_objects_tilesets() {
        let mut app = maps_app();
        let handle = load_map(&mut app, "tests/loader/objects_only_tileset.tmx");
        let map_asset = app
            .world()
            .resource::<Assets<TiledMapAsset>>()
            .get(&handle)
            .unwrap();
        assert_eq!(map_asset.tilesets.len(), 2);
        assert_eq!(
            map_asset.tiles_tilesets.iter().copied().collect::<Vec<_>>(),
            vec![TilesetId(0)]
        );
        for anchor in ANCHORS {
            let render = map_asset.render_aabb(&anchor);
            let grid = map_asset.local_aabb(&anchor);
            assert!(
                render.min.abs_diff_eq(grid.min, 0.01) && render.max.abs_diff_eq(grid.max, 0.01),
                "({anchor:?}): render AABB {render:?} != grid AABB {grid:?}"
            );
            let tilemap = aabb(tilemap_corners(map_asset, &anchor));
            assert!(
                tilemap.min.abs_diff_eq(grid.min, 0.01) && tilemap.max.abs_diff_eq(grid.max, 0.01),
                "({anchor:?}): tilemap AABB {tilemap:?} != grid AABB {grid:?}"
            );
        }
    }

    /// Isometric tiles drawing buildings (256x352 px) overflow their grid cell (232x110 px):
    /// the image keeps the cell bottom-left corner, so it overflows on the right and on the top.
    #[test]
    #[cfg_attr(
        feature = "atlas",
        ignore = "image collection tilesets are skipped with the atlas feature"
    )]
    fn render_aabb_isometric_overflow() {
        let (app, maps) = load_maps(&["worlds/isometric"]);
        let assets = app.world().resource::<Assets<TiledMapAsset>>();
        for (path, handle) in maps {
            let map_asset = assets.get(&handle).unwrap();
            for anchor in ANCHORS {
                let render = map_asset.render_aabb(&anchor);
                let grid = map_asset.local_aabb(&anchor);
                assert!(
                    render.min.abs_diff_eq(grid.min, 0.01)
                        && render
                            .max
                            .abs_diff_eq(grid.max + Vec2::new(24., 242.), 0.01),
                    "{path} ({anchor:?}): render AABB {render:?}, grid AABB {grid:?}"
                );
            }
        }
    }
}
