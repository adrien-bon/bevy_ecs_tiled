//! The Tiled world [`Asset`] and its loader.

mod loader;

pub use loader::TiledWorldLoaderError;

use crate::prelude::*;
use bevy::prelude::*;
use std::fmt;

/// Tiled world `Asset`.
///
/// `Asset` holding Tiled world informations.
#[derive(TypePath, Asset)]
pub struct TiledWorldAsset {
    /// The raw Tiled world data
    pub world: tiled::World,
    /// World bounding box, unanchored
    ///
    /// Minimum is set at `(0., 0.)`
    /// Maximum is set at `(world_size.x, world_size.y)`
    pub rect: Rect,
    /// List of all the maps contained in this world
    ///
    /// Contains both the [`TiledMapAsset`] handle and its associated [`Rect`] boundary
    /// as defined by the `.world` file.
    /// World streaming uses the actual map boundaries, including tiles images
    /// (see [`TiledMapAsset::render_aabb`]), once the map asset is loaded.
    pub maps: Vec<(Rect, Handle<TiledMapAsset>)>,
}

impl TiledWorldAsset {
    /// Offset that should be applied to world underlying maps to account for the [`TilemapAnchor`]
    pub(crate) fn offset(&self, anchor: &TilemapAnchor) -> Vec2 {
        let min = &self.rect.min;
        let max = &self.rect.max;
        match anchor {
            TilemapAnchor::None => Vec2::ZERO,
            TilemapAnchor::TopLeft => Vec2::new(-min.x, -max.y),
            TilemapAnchor::TopRight => Vec2::new(-max.x, -max.y),
            TilemapAnchor::TopCenter => Vec2::new(-(max.x + min.x) / 2.0, -max.y),
            TilemapAnchor::CenterRight => Vec2::new(-max.x, -(max.y + min.y) / 2.0),
            TilemapAnchor::CenterLeft => Vec2::new(-min.x, -(max.y + min.y) / 2.0),
            TilemapAnchor::BottomLeft => Vec2::new(-min.x, -min.y),
            TilemapAnchor::BottomRight => Vec2::new(-max.x, -min.y),
            TilemapAnchor::BottomCenter => Vec2::new(-(max.x + min.x) / 2.0, -min.y),
            TilemapAnchor::Center => Vec2::new(-(max.x + min.x) / 2.0, -(max.y + min.y) / 2.0),
            TilemapAnchor::Custom(v) => Vec2::new(
                (-0.5 - v.x) * (max.x - min.x) - min.x,
                (-0.5 - v.y) * (max.y - min.y) - min.y,
            ),
        }
    }

    /// Translation of the given map entity, relative to the world entity.
    ///
    /// Maps are always spawned with [`TilemapAnchor::TopLeft`] and placed so they exactly
    /// cover the [`Rect`] defined in the `.world` file.
    pub(crate) fn map_translation(
        &self,
        idx: WorldMapId,
        map_asset: Option<&TiledMapAsset>,
        anchor: &TilemapAnchor,
    ) -> Option<Vec2> {
        let (rect, _) = self.maps.get(idx.0 as usize)?;
        // Depending on the map orientation and its tiles size, `TilemapAnchor::TopLeft`
        // does not always put the top-left corner of the map, as Tiled sees it, at the
        // map origin (for instance, isometric maps with tiles larger than the grid):
        // compensate so the map exactly covers the rect defined in the `.world` file.
        let map_origin = map_asset
            .map(|map_asset| map_asset.screen_origin(&TilemapAnchor::TopLeft))
            .unwrap_or_default();
        Some(self.offset(anchor) + Vec2::new(rect.min.x, rect.max.y) - map_origin)
    }

    /// Iterate over all maps from this world, giving the corners of their bounding box in world space.
    ///
    /// The bounding box of each map is the one given by [`TiledMapAsset::render_aabb`], computed in map
    /// local space, then transformed using the world [`GlobalTransform`]: corners are not axis-aligned
    /// if the world is rotated.
    /// If the map asset is not loaded, fall back to the map [`Rect`] defined in the `.world` file.
    pub(crate) fn for_each_map<F>(
        &self,
        map_assets: &Assets<TiledMapAsset>,
        world_transform: &GlobalTransform,
        anchor: &TilemapAnchor,
        mut f: F,
    ) where
        F: FnMut(WorldMapId, [Vec2; 4]),
    {
        let offset = self.offset(anchor);
        for (idx, (rect, handle)) in self.maps.iter().enumerate() {
            let idx = WorldMapId(idx as u32);
            let map_asset = map_assets.get(handle);
            let aabb = match (map_asset, self.map_translation(idx, map_asset, anchor)) {
                (Some(map_asset), Some(translation)) => {
                    let aabb = map_asset.render_aabb(&TilemapAnchor::TopLeft);
                    Rect::from_corners(aabb.min + translation, aabb.max + translation)
                }
                _ => Rect::from_corners(rect.min + offset, rect.max + offset),
            };
            f(
                idx,
                [
                    Vec2::new(aabb.min.x, aabb.min.y),
                    Vec2::new(aabb.min.x, aabb.max.y),
                    Vec2::new(aabb.max.x, aabb.max.y),
                    Vec2::new(aabb.max.x, aabb.min.y),
                ]
                .map(|p| world_transform.transform_point(p.extend(0.)).truncate()),
            );
        }
    }
}

impl fmt::Debug for TiledWorldAsset {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_struct("TiledWorldAsset")
            .field("world.source", &self.world.source)
            .field("rect", &self.rect)
            .finish_non_exhaustive()
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.init_asset::<TiledWorldAsset>();
    app.add_plugins(loader::plugin);
}
