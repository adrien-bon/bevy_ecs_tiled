# Changelog

## [unreleased]

## v0.16.2

### Bugfixes

- World streaming uses the actual bounding box of the map rendered tiles, including tiles images overflowing the map grid (see new `TiledMapAsset::render_aabb()` and `TiledMapAsset::local_aabb()` methods), instead of the map rect from the `.world` file. World rotation and scale are now taken into account, and `TiledDebugWorldStreamingPlugin` draws map boundaries rotated along with the world. `TiledDebugMapAabbPlugin` now draws the bounding box of the rendered tiles, including tiles images
- World streaming area is given in screen pixels: it is scaled by the camera `OrthographicProjection::scale`, so it follows the camera zoom. `TiledDebugWorldStreamingPlugin` draws the scaled area
- World streaming area is centered on the camera `GlobalTransform` instead of its `Transform`, so cameras with a parent entity (for instance following a player) are handled

## v0.16.1

### Features

- Bump geo to v0.34 (#261)

## v0.16.0

**BREAKING CHANGES**
This version brings breaking changes.
A [migration guide](https://adrien-bon.github.io/bevy_ecs_tiled/migrations/v0_16.html) is available to help adapt to these.

### Features

- Maps can be modified after they have been loaded: tilemaps, objects visuals, image sprites and physics colliders are derived from tiles, objects and images entities, and are automatically updated when these entities are spawned, despawned or modified
- Add `map_dynamic` example and a "Modify a map at runtime" book guide
- Add `demo_topdown` example: a small top-down game with tiles properties, mouse picking, pathfinding, maps switching and a custom tilemap material
- Rework `demo_platformer` example: one-way platforms, dynamic props spawned from the Tiled map and tiles colliders split in chunks. `physics_avian_controller` and `physics_rapier_controller` examples spawn dynamic objects from the map
- Add `TiledProperties` component, holding the class and custom properties of the map, layers and objects as defined in Tiled, whether the `user_properties` feature is enabled or not
- Add `TiledTileLayerStorage` component on layers entities, giving the tile at a given position of a tiles layer
- Add `TiledTilemapOf` / `TiledTilemaps` relationship between a tilemap and its layer
- Add `TiledMapAsset::tileset()`, `tile()`, `layer()`, `object()` and `tile_size()` methods and `map_type` and `grid_size` fields: `tileset()` and `tile()` also handle tilesets only used by templates, and `layer()` also finds group layers
- Add `TiledEvent<ColliderCreated>::source_entity()`, giving the tiles layer or object entity a collider is created for
- Add `TiledEvent::tile_tileset_id()`, and `TiledEvent::is_original()` to tell the original event from its copies bubbling up the entity hierarchy
- Add `TiledMapHelper` system parameter, retrieving the map asset and anchor of any Tiled entity, and the position of a tile
- Add `TiledMapQuery` system parameter and its `TiledMapLayers`, `TiledMapTiles` and `TiledMapObjects` aliases, iterating over the layers, tiles or objects entities of a given map
- Add `TiledWorldReference` component on the maps of a world, giving their world entity and `WorldMapId`, and `TiledWorldMaps` system parameter, iterating over the spawned maps of a given world or finding one from its `WorldMapId`
- `TiledObject` implements `Display`, giving its kind (eg. `Rectangle`)
- Add `SyncTiles`, `SyncRender` and `SyncPhysics` variants to `TiledPostUpdateSystems`
- Tile objects inherit the custom properties of their tile, and tile properties are inserted on tiles and tile objects spawned after the map has been loaded
- Add `world` feature, enabled by default: without it, Tiled worlds (`.world` files) support is not compiled
- Add isometric and hexagonal worlds, and the `world_orientation` example
- Add `TiledDebugGizmos` gizmo config group, used by all debug plugins, and `tiled_debug_gizmos_enabled` run condition: debug gizmos can be configured or hidden at runtime using `GizmoConfigStore`
- Add `TiledDebugTogglePlugin`, part of `TiledDebugPluginGroup`, to toggle debug gizmos display using a keyboard key (none by default)
- `TiledFilter` can be built from an array or a `Vec` of names, and implements `FromIterator` for any iterator of names
- `TiledLayer`, `TiledTile`, `TiledTilemap`, `TiledName` and `TiledObject` implement `PartialEq` (and `Eq` / `Hash` when possible)
- Physics: add `TiledColliderStrategy` (`Polyline`, `Triangulation`, `LineStrip` or `Disabled`), selecting how colliders are created from Tiled shapes, if they are created at all. It is set for a whole map using `TiledPhysicsSettings::collider_strategy` and can be overridden for a given layer or object by inserting it as a component on this entity (or from Tiled, using a custom property). Inserting `TiledColliderStrategy::Disabled` on a tile excludes it from the colliders of its layer
- Physics: colliders of tiles layers can be split in chunks, so only the chunks whose tiles are modified are computed again instead of the whole layer. The chunk size is set for a whole map using `TiledPhysicsSettings::tiles_chunk_size` (no chunk by default) and can be overridden for a given layer by inserting a `TiledColliderChunkSize` component on it. Each chunk colliders are held by a `TiledColliderChunk` entity. With the `Polyline` and `LineStrip` strategies, edges shared by adjacent chunks are not part of their colliders, so the layer outline is the same than without chunks
- Add `TiledDebugColliderChunksPlugin`, part of `TiledDebugPluginGroup` when the `physics` feature is enabled, displaying the bounding box of physics collider chunks
- Physics: add `TiledColliderShape` and the `collider_shapes()` helper, to easily write a custom physics backend supporting all collider strategies
- Add `TiledPhysicsDisableGeometrySimplification` to the prelude
- Add an "API overview" book page, and show which features enable each item on docs.rs

### Changed

- Tiles are direct children of their `TiledLayer::Tiles` entity instead of their `TiledTilemap`, and have a `TiledMapReference`
- Tilemaps, objects visuals and image sprites are spawned during `TiledPostUpdateSystems::SyncRender` instead of when spawning the map; empty tilemaps are despawned
- `TiledEvent<TilemapCreated>` is sent whenever a tilemap is spawned during `TiledPostUpdateSystems::SyncRender`, only with the `render` feature
- `TiledTile` holds its tileset ID and tile ID, and `TiledTilemap` holds its tileset ID: `TiledTilesetId` and `TiledTileId` components are removed
- `TiledLayerId` and `TiledObjectId` components are removed. `TiledEvent::layer_id()`, `layer()`, `object_id()` and `object()` are removed
- `TiledMapStorage` component is removed: use the `TiledMapLayers`, `TiledMapTiles` and `TiledMapObjects` system parameters to iterate over the entities of a map
- `TiledWorldStorage` component is removed: use the `TiledWorldMaps` system parameter and the `TiledWorldReference` component of maps
- Tileset, layer and object IDs and world maps indexes use the dedicated `TilesetId`, `LayerId`, `ObjectId` and `WorldMapId` types instead of `u32`
- `TileCreated` is renamed `TileWithPropertiesCreated`, and does not hold tilemap information anymore
- `TiledObject::Tile` holds its tileset ID, tile ID and flip flags; `TiledObject::from_object_data()` takes the `TiledMapAsset` as first argument
- `TiledImage` holds the image handle and repeat settings, and is not `Copy` anymore
- `TiledObjectVisualOf` no longer requires a `Sprite` and is also used for text objects text box
- Without the `render` feature, images and texture atlas layouts are not loaded anymore: `ImagePlugin` and `TextureAtlasPlugin` are no longer required to load a map, which can be done on a headless server
- Without the `render` feature, nothing is displayed: objects do not have any visual (tile sprite or text), image layers do not have a `Sprite`, and `TiledImage::image`, `TiledAnimation` and the rendering components of the `render` module (`TiledTilemap*`, `TiledObjectVisual*`, `TiledObjectText*`) do not exist
- The `text` and `debug` features now enable the `render` feature
- Repeated images position and size are only updated once per frame, during `TiledPostUpdateSystems::SyncRender`
- Tiles entities only have a `Name` component when the `debug` feature is enabled
- Helper functions `tileset_from_map()`, `tile_from_map()`, `layer_from_map()`, `object_from_map()`, `tilemap_type_from_map()`, `try_tilemap_type_from_map()`, `grid_size_from_map()` and `tile_size()` are removed: use `TiledMapAsset::tileset()`, `tile()`, `layer()`, `object()`, `map_type`, `grid_size` and `tile_size()`
- `TiledEvent` can no longer be built nor sent from outside the crate (`new()`, `transmute()`, `with_*()` and `send()` are private), its kind is bound by the sealed `TiledEventKind` trait, and it is no longer a `Component`
- `TiledObject::center()`, `vertices()`, `line_string()` and `polygon()` are no longer public: use `TiledMapAsset::object_*()` functions
- `TiledObject::Text::font_size` is a `f32`
- `TiledPluginConfig` is removed: its fields are directly on `TiledPlugin`, renamed `types_export_file` and `types_filter`, and types are no longer exported by default
- The `tiled` module is split into `asset`, `ecs`, `render` and `properties` modules; `TiledPlugin` and `sets` move to the crate root
- The prelude only holds commonly used items: the `tiled`, `geo` and `regex` crates are re-exported at the crate root, physics geometry helpers are in `physics::geometry` and `tiled_debug_gizmos_enabled()` in `debug`
- `TiledWorldChunking` is renamed `TiledWorldStreaming`, along with its module, system set, debug plugin and example, and is an enum instead of a wrapper around an `Option`
- `TiledLayerParallax` holds a `parallax: Vec2` instead of `parallax_x` and `parallax_y`
- `TiledMapAsset::tile_relative_position()` takes a `TiledTile` and returns an `Option`
- `TiledObject::kind()` and `TiledName::matches()` are removed
- `TiledObject` and system sets enums are `#[non_exhaustive]`
- `physics_settings` and `physics_orientation` examples replace their Avian and Rapier variants
- `TiledUpdateSystems::UpdateTiledImagePositionAndSize` is removed
- `TiledMapReference`, `TiledLayer`, `TiledTilemap`, `TiledName`, `TiledColliderSource` and `TiledColliderPolygons` are immutable components: insert them again to replace them
- `TiledMapReference` field is private: use `TiledMapReference::entity()` or `Deref`
- `TiledAnimation` fields are private: use `TiledAnimation::frames()`
- Debug plugins draw their gizmos using the `TiledDebugGizmos` group instead of `DefaultGizmoConfigGroup`
- Examples add all debug plugins through their helper plugin when the `debug` feature is enabled, and debug gizmos can be toggled using the F2 key: `map_anchor`, `orientation_*`, `world_streaming` and `world_orientation` examples no longer require the `debug` feature
- Physics: colliders are computed from ECS components and spawned during `TiledPostUpdateSystems::SyncPhysics`, and spawned again when their source changes; `TiledPreUpdateSystems::SpawnPhysicsColliders` is removed
- Physics: `TiledPhysicsBackend` trait only creates colliders, through its new `Collider` associated type and `colliders()` function replacing `spawn_colliders()`: colliders entities are now spawned and despawned by `bevy_ecs_tiled`. Its geometry is a new `TiledColliderGeometry`, whose `outline()` excludes the edges shared with adjacent collider chunks
- Physics: `TiledPhysicsSettings` `objects_layer_filter`, `objects_filter` and `tiles_layer_filter` are removed: use `TiledColliderStrategy::Disabled` on the map, or on given layers or objects, instead. `tiles_objects_filter` is renamed `tile_shapes_filter`
- Physics: `TiledPhysicsAvianBackend` and `TiledPhysicsRapierBackend` are unit structs: their `Polyline`, `Triangulation` and `LineStrip` variants moved to `TiledColliderStrategy`
- Physics: the first collider of a tiles layer or an object is always the layer or object entity itself (or its `TiledColliderChunk` entity when colliders are split in chunks), next ones (if any) are children entities named `TiledCollider(<index>)`. Each of them has the `TiledColliderOf`, `TiledColliderSource` and `TiledColliderPolygons` components, and gets its own `TiledEvent<ColliderCreated>`
- Physics: `multi_polygon_as_line_strings()` returns an iterator over borrowed line strings, and `multi_polygon_as_triangles()` returns an empty list instead of panicking when triangulation fails
- Physics: `ColliderCreated::collider_of`, `ColliderCreated::new()` and `TiledEvent<ColliderCreated>::tiles()` are removed: the event origin is the collider entity
- Physics: `simplify_geometry()` is removed
- Physics: modifying `TiledPhysicsSettings` no longer respawns the map (or world): only colliders are spawned again, so modifications made to the map at runtime are kept
- Physics: colliders are computed much faster. Polygons of each kind of tile are only computed once per layer, and are merged using a single union operation instead of pairwise unions

### Fixed

- Physics: colliders of tiles layers take tiles flips (including diagonal flip) into account
- World streaming: a map visible from several cameras is no longer spawned once per camera
- World streaming: a map of a world despawned by the user is spawned again when it should be visible, instead of being considered as still spawned
- Tilesets and templates cache is actually cleared when a map is hot-reloaded, and a panic while using it no longer makes it unusable
- Tilesets and templates with an upper case extension (eg. `.TSX`) are preloaded, so they can be used on WASM
- Infinite maps whose tiles layers do not have any chunk no longer get an invalid size
- `TiledAnimation` no longer drifts: time left when a frame ends is carried over to the next frame
- User properties: a Bevy `Name` property (as a component, or as a field of a custom type) is correctly deserialized and inserted, instead of being dropped with an error
- User properties: a `Handle<T>` property (eg. the `image` of a `Sprite`) is loaded as an asset of type `T`, from a path relative to the map or tileset it is defined in, instead of giving a handle to an unrelated asset (#59)
- `TiledEvent::tilemap_tileset()` and `TiledEvent::tile()` work for tilesets only used by object templates

## v0.15.1

### Fixed

- User properties: exporting a self-referencing type (eg. `enum A { B(Vec<A>) }`, like avian's `ColliderConstructor`) no longer crashes the application with a stack overflow (#246)

## v0.15.0

**BREAKING CHANGES**
This version brings breaking changes.
A [migration guide](https://adrien-bon.github.io/bevy_ecs_tiled/migrations/v0_15.html) is available to help adapt to these.

### Features

- Add `TiledDebugMapAabbPlugin` debug plugin to display maps bounding boxes
- Add `try_tilemap_type_from_map()` helper, a non-panicking version of `tilemap_type_from_map()`

### Changed

- Maps with an unsupported orientation (staggered or oblique) now fail to load with `TiledMapLoaderError::UnsupportedOrientation` instead of panicking
- Tiled parsing errors are now reported as `TiledMapLoaderError::Tiled` / `TiledWorldLoaderError::Tiled` (holding the original `tiled::Error`) instead of being converted to `std::io::Error`
- `TiledMapLoaderError` and `TiledWorldLoaderError` are now `#[non_exhaustive]`
- `export_types()` now returns a `std::io::Result<()>` instead of panicking; failing to export types at startup logs an error instead of crashing the application
- `TiledEvent` accessors (`get_map()`, `get_layer()`, `get_object()`, ...) and `TiledEvent<ColliderCreated>::get_tiles()` now take a `&Assets<T>` instead of a `&Res<Assets<T>>`, so they can also be used outside of systems (eg. from a `World` or a `Command`). Existing calls passing `&Res<Assets<T>>` still compile thanks to deref coercion
- `TiledMapStorage` and `TiledWorldStorage` iterators (`layers()`, `objects()`, `tiles()`, `maps()`) now return `impl Iterator` yielding owned IDs and entities (and `&[Entity]` for tiles) instead of exposing the inner `HashMap` iterator
- `TiledMapStorage::get_tile_entities()` now returns a `&[Entity]` instead of cloning a `Vec<Entity>`
- `TiledMapStorage::clear()` and `TiledWorldStorage::clear()` are no longer public: use `RespawnTiledMap` / `RespawnTiledWorld` to respawn a map or a world
- `TiledEvent` accessors drop their `get_` prefix to follow Rust API guidelines: `get_map_entity()` becomes `map_entity()`, `get_map()` becomes `map()`, `get_object()` becomes `object()`, etc.
  Same for `TiledEvent<ColliderCreated>::get_tiles()`, now `tiles()`.
- `TiledMapStorage` and `TiledWorldStorage` lookup methods drop their `get_` prefix as well, eg. `get_object_entity()` becomes `object_entity()`, `get_tile_entities()` becomes `tile_entities()` and `get_map_id()` becomes `map_id()`.
- Helper functions are renamed for consistency: `get_layer_from_map()`, `get_tileset_from_map()`, `get_tile_from_map()` and `get_object_from_map()` become `layer_from_map()`, `tileset_from_map()`, `tile_from_map()` and `object_from_map()`.

### Fixed

- World chunking no longer despawns all visible maps on frames where no camera moved
- `TiledFilter::Names` matching is now really case-insensitive: names provided with uppercase letters were never matched
- Physics: do not panic when a layer or object event refers to a map that was despawned or has no `TiledPhysicsSettings`, log a warning instead
- User properties: invalid values coming from Tiled (out of range integers, empty `char`, reference to a missing object, ...) no longer panic, an error is logged and the property is skipped
- User properties: fixed-size array properties (`[T; N]`) were always deserialized as empty arrays
- Hexagonal maps: `TiledMapAsset::rect` now accounts for the last half column (or row) and for the half tile shift of staggered columns (or rows), so it matches the actual map size
- Hexagonal maps: maps staggered along the Y axis ("pointy-top") with an odd height had their staggered rows inverted, every other row being shifted by half a tile compared to Tiled and to objects
- Hexagonal maps: the `hexsidelength` map attribute is now taken into account. Tiles used to be laid out as if it was half the tile size, so maps with a different value (or without this attribute, which Tiled treats as `0`) had their rows (or columns) misplaced. `TiledMapAsset::grid_size` is adjusted along the stagger axis accordingly
- Isometric maps: tiles bigger than the map grid are now aligned on their cell bottom-left corner like in Tiled (they used to be centered on their cell), and objects are no longer shifted down by one tile height. Tiles colliders follow the same alignment
- Isometric maps: image layers are now positioned like in Tiled for infinite and non-square maps (their origin was computed from the tiles chunks extent instead of the map size declared in Tiled)
- Isometric maps: non-square maps (eg. infinite maps with a different number of chunks along each axis) now have a correct `TiledMapAsset::rect` and their objects are no longer vertically shifted

### Internal

- Refactor map spawning around a `SpawnContext` struct instead of passing up to 16 arguments to each function, and drop the crate-wide `clippy::too_many_arguments` allow

### Documentation

- Fix inaccurate API documentation: `TiledEvent` world / map / object getters, `TiledWorldStorage` keys (map index, not Tiled ID), `TiledPhysicsBackend::spawn_colliders` arguments and return value
- book: rework hierarchy and add a dedicated guide for coordinates conversion between Tiled and Bevy

## v0.14.0

**BREAKING CHANGES**
This version brings breaking changes.
A [migration guide](https://adrien-bon.github.io/bevy_ecs_tiled/migrations/v0_14.html) is available to help adapt to these.

### Features

- Update for Bevy v0.20 (#235)

## v0.13.4

### Features

- Bump bevy_rapier to v0.36

### Fixed

- Load nested external templates when Tiled resolves them through equivalent paths containing `..`

## v0.13.3

### Features

- use `just` for project commands (#222)
- improve WASM support (#117)

## v0.13.2

### Features

- Update tiled-rs v0.16
- Add support for capsule objects
- Allow self-referential for physics colliders
- Use gizmos for rendering TiledDebugTilesPlugin text
- Add support for list properties (#212)
- Make `TiledMap` and `TiledWorld` components useable with bsn!()

### Fixed

- Improve error handling for tilesets not compatible with the `atlas` feature (#225)

## v0.13.1

### Features

- Add back support for Rapier physics

## v0.13.0

**BREAKING CHANGES**
This version brings breaking changes.
A [migration guide](https://adrien-bon.github.io/bevy_ecs_tiled/migrations/v0_13.html) is available to help adapt to these.

### Features

- Update for Bevy v0.19

## v0.12.0

**BREAKING CHANGES**
This version brings breaking changes.
A [migration guide](https://adrien-bon.github.io/bevy_ecs_tiled/migrations/v0_12.html) is available to help adapt to these.

### Features

- Add basic support for text objects (#56)
- Add support for group layers (#17)

### Fixed

- Object-layer tile animations with non-consecutive frame IDs now work correctly instead of being silently dropped (#12)
- Object-layer tile animations with non-uniform per-frame durations now work correctly instead of being silently dropped (#12)

### Changed

- `TiledAnimation` struct redesigned: `start` and `end` fields replaced with `frames: Vec<(usize, f32)>` (atlas index, duration in seconds) and `current_frame: usize`
- Tile-layer animations (via `bevy_ecs_tilemap`'s `AnimatedTile`) still require consecutive IDs and uniform duration; a warning is emitted when those constraints are violated
- Bump bevy_rapier to v0.34
- Bump avian to v0.6
- Rework physics colliders spawning (#179) :
  - Only send a single `ColliderCreated` event per physics object, not once per collider
  - Let physics backend decide of the ECS hierarchy, typically for Avian and Rapier will have a collider
    directly attached to the physics object and not always as child entity
  - Give control to the user to prevent simplifying colliders geometry (ie. aggregating all of them)
    - Globally, using the `TiledPhysicsSettings<T>::simplify_geometry` setting
    - Only for a given Tiled item, using the `TiledPhysicsDisableGeometrySimplification` component

## v0.11.4

### Features

- Store Tiled IDs as ECS components
- Bump `geo` crate to improve wasm support (#190)

## v0.11.3

### Features

- Add back support for Rapier physics

## v0.11.2

### Documentation

- Fix doc.rs build

## v0.11.1

### Features

- Add back support for Avian physics

## v0.11.0

**BREAKING CHANGES**
This version brings breaking changes.
A [migration guide](https://adrien-bon.github.io/bevy_ecs_tiled/migrations/v0_11.html) is available to help adapt to these.

**SPECIAL CONSIDERATIONS**
To ensure timely compatibility with Bevy v0.18, physics features depending on external crates have been temporarily disabled.
They will be restored once the external crates release versions compatible with Bevy v0.18.

### Features

- Update for Bevy v0.18
- Add a `TiledName` component to hold the name used in the Tiled editor for layers, tilesets (ie. TiledTilemap entities) and objects (#177)

## v0.10.0

**BREAKING CHANGES**
This version brings breaking changes.
A [migration guide](https://adrien-bon.github.io/bevy_ecs_tiled/migrations/v0_10.html) is available to help adapt to these.

### Features

- Update for Bevy v0.17
- Properly re-export external dependencies types (#152)
- Try to stabilize custom properties IDs by sorting Bevy registry before usage
- Add a new `demo_platformer` example to illustrates some key concepts (#79)

### Changed

- Rename `TiledColliderOrigin` to `TiledColliderSource`
- Improve `ColliderCreated` event so it now includes a direct reference to the collider's parent entity
- Remove dependency against `iyes_perf_ui` for examples

## v0.9.6

### Bugfixes

- Fix compilation failure with `ReflectMut::Function` when `reflect_functions` Bevy feature is enabled (#159)

## v0.9.5

### Features

- Make `TiledMapAsset::world_space_from_tiled_position()` public again

## v0.9.4

### Features

- Re-export all prelude from `bevy_ecs_tilemap` (#150)

## v0.9.3

### Features

- Add a new component on the map entity, `TiledMapImageRepeatMargin`, to control the margin to apply for repeating images
- Add a new component, `TiledMapReference`, to track from which map a Tiled item belongs to
- Add helpers on `TiledMapAsset` to ease the usage of `TiledObject` functions

### Documentation

- Improve documentation for world and map base components
- Improve documentation for `TiledMapAsset` functions

## v0.9.2

### Features

- Repeat image layer 'Sprite' based upon Tiled repeat x / repeat y settings (#123)

### Bugfixes

- TiledParallaxCamera Shifts Y Axis of Parallax Layers (#140)
- Messed up image layer position when enabling parallax

## v0.9.1

### Features

- Add `TiledParallaxCamera` camera marker component to choose the camera used for map layers parallax calculations.
- `ImageLayer`'s `Image` should be loaded during map loading and not during map spawning (#118)
- Add separate new relationships between `TiledObjects` and `TiledObjectVisuals` as well as `TiledObjects`, `TiledTilesLayers` and `TiledColliders` (#138)

### Changed

- Update `TiledMapAsset` tilesets lookup table naming and usage: we don't use a path anymore

## v0.9.0

**BREAKING CHANGES**
This version brings breaking changes.
A [migration guide](https://adrien-bon.github.io/bevy_ecs_tiled/migrations/v0_9.html) is available to help adapt to these.

### Changed

- Rationalize usage of `tile_size` vs. `grid_size`
- Deduce the largest `tile_size` of a given map and use that to perform map-level operations needing a `tile_size`
  instead of relying upon the `grid_size`

### Bugfixes

- Break apart object layer colliders and project to isometric coords (#32)
- Image layers on isometric maps are not properly positioned (#127)
- `TiledObject::vertices()` does not work properly for objects with a rotation on isometric maps (#131)

## v0.8.2

### Bugfixes

- Fix crash with negative drawing offsets and ensure positive offsets are handled correctly (#122).

## v0.8.1

### Bugfixes

- Support scaling tile objects from image collections (#119).

## v0.8.0

**BREAKING CHANGES**
This version brings breaking changes.
A [migration guide](https://adrien-bon.github.io/bevy_ecs_tiled/migrations/v0_8.html) is available to help adapt to these.

### Features

- Integrate the `geo` crate and rework how we handle physics colliders.
  Special thanks to @Niashi24 for inspiration on the polygons aggregation code !
- Colliders entity now have `TiledColliderOrigin` and `TiledColliderPolygons` components
- Explicit `SystemSet` to allow systems ordering for user applications.
- Rationalize which types we re-export (#88).
- Attach shape information to `TiledObject` (#77).
- Automatically adjust translation for objects on the same layer to avoid Z-fighting (#81).
- Apply scaling and flipping for tile objects (#99).

### Changed

- Several types or functions have been renamed to better reflect what they actually do.
- Rework the `Event` APi and provide an unified way to handle events and access underlying Tiled data.
- Add helpers functions to the `TiledMapStorage` component so it's easier to work with.
- Several files have been moved around or renamed.
- Improve the physics colliders filter API and use it for filtering exported types (#102).

### Bugfixes

- Rotation is not taken into account for tile objects (#76).
- Tile objects position for isometric maps (#105).
- Fix `bevy_color::color::Color` type export, it's directly mapped to Tiled own color type.

### Documentation

- Overall improvement of the documentation.
- Add some example to enable `physics` and `user_properties` features (#100).
- Add a FAQ entry about `.world` loading (#82).

## v0.7.5

### Bugfixes

- Avoid crash when targeting `wasm` (#115).

## v0.7.4

### Features

- Add `iyes_perf_ui` debug UI when running examples

### Bugfixes

- Fix regression introduced in v0.7.3, prevent crash when using embedded tilesets (#110)

## v0.7.3

### Features

- Add support for object templates files (.tx) (#98)

## v0.7.2

### Bugfixes

- Properly spawn all maps from a world when not using chunking, we were missing the last one (#96)

## v0.7.1

### Features

- Add a new `TiledColliderCreated` event and an associated observer, when a new collider is spawned.

### Bugfixes

- Do not restrict `world_chunking` system to camera with `Changed<Transform>` (#94)

## v0.7.0

**BREAKING CHANGES**
This version brings breaking changes.
A [migration guide](https://adrien-bon.github.io/bevy_ecs_tiled/migrations/v0_7.html) is available to help adapt to these.

### Features

- Update for Bevy v0.16
- Add support for `bevy_ecs_tilemap::TilemapAnchor`
- Make `export_types()`and `export_types_filtered()` public
- Add `Visibility::Hidden` to objects marked not visible in Tiled

## v0.6.0

### Features

- Add Tiled .world file support (#55)
- Aggregate tiles colliders together: likely to reduce the overall number of colliders which improves performances (#68)
- Most of `bevy_ecs_tiled` Components and Resources are now registered in Bevy type registry
- Properly spawn colliders for `TileOjbect`
- Add a new debug plugin for tiles position
- Create a `PluginGroup` to centralize all debug plugins
- Add a new debug plugin to visualize world chunking and map AABB
- Properly handle world chunking with a non null rotation
- Order plugin systems. Instead of doing everything in `Update`, schedule systems that spawn stuff in `PreUpdate` and systems that despawn stuff in `PostUpdate`
- Properly use the `Visible` flag for objects
- Properly react to components change: automatically respawn maps / worlds in case of update
- Automatically register `bevy_ecs_tilemap::TilemapPlugin` plugin when registering `TiledMapPlugin`

### Changed

- `TiledPhysicsBackend` now requires to implement the `Clone`, `Reflect` and `Debug` traits
- Switched some map logs from `info!()` to `debug!()`
- `TiledPhysicsBackend::spawn_collider()` is now expected to spawn several colliders in on call. To reflect that, now it returns a `Vec<TiledColliderSpawnInfos>` instead of an `Option<TiledColliderSpawnInfos>`
- Remove the `TiledColliderSourceType::Tile` which is superseded by `TiledColliderSourceType::TilesLayer`
- Update Map, World and Physics events to use safe methods for getting their inner data
- Update Map and physics events to use `AsssetId` instead of a direct `Handle`
- Update the `TiledMapLayer` marker component to not contains a reference to the map `AssetId`, we should instead query the map directly
- Prevent mutating our Map and World asset for nothing: it was triggering an additionnal asset reload
- Clear our tileset cache when we receive an `AssetEvent::Modified` (ie. the asset is reloaded from disk)
- Rename `TiledIdStorage` component to `TiledMapStorage` to be consistent with the new world API
- Rename `ObjectNameFilter` to `TiledNameFilter` since we also use it for layer name
- Rework physics backend: remove collider spawn events, rename types so they are easier to use
- Update `TiledPhysicsBackend::spawn_colliders` signature so it can now take an object name filter
- Change the way we retrieve `PhysicsSettings` so we don't require to get the map event first
- Replace global observers with an entity scoped observer + a global event writer
- Rework how we store tileset data in `TiledMap`
- Add new examples to test 'infinite' maps and rework how we organize our assets
- Rename `LayerPositioning::TiledOffset` to `LayerPositioning::BottomLeft`
- Split `TiledMapSettings` in `TiledMapAnchor` + `TiledMapLayerZOffset` and rename `TiledWorldSettings` into `TiledWorldChunking`
- Store all tiles in `TiledMapStorage`, not just ones which have user properties
- Renamed `from_tiled_coords_to_bevy` to `from_tiled_position_to_world_space`

### Bugfixes

- Various fixes around infinite maps: we should now have proper location for objects and tile layer chunks
- Fix `TilemapRenderSettings::chunk_size` value for isometric examples (#73)
- Properly load unit-variant enums as components without needing to encapsulate them in another component (#75)

### Documentation

- Rework documentation and examples related to map events (#74)

## v0.5.1

### Features

- Take into account the layer visibility information from Tiled and set Bevy Visibility component accordingly
- Add the 'Magic Market' tileset and example to showcase a more realistic / complex map
- Handle objects with embedded TileData: we will spawn a (potentially animated) Sprite using the corresponding tile image

### Bugfixes

- Fixed debug and info logging in `process_loaded_maps` to handle cases where a map handle's path is unavailable, using the handle ID as a fallback.
- Properly abort map loading and despawn map entity in case of asset load error
- Layers Z-offset was not correct in case of non-default value for 'layer_z_offset' setting
- Fix animated tiles animation speed
- Prevent bevy_ecs_tilemap panic when using a tileset with non constant image size

## v0.5.0

**BREAKING CHANGES**
This version brings breaking changes.
A [migration guide](https://adrien-bon.github.io/bevy_ecs_tiled/migrations/v0_5.html) is available to help adapt to these.

### Features

- Update to Bevy 0.15
- Support Tiled image layers (#16)
- Add support for non-unit enums user properties (#49)
- Better handling for user properties default values: you should now be able to load
  properties without having to fully define them

### Changed

- Remove `map_initial_transform` and `map_initial_visibility` from `TiledMapSettings`, use required components instead
- Simplify map reload mechanisms and update corresponding example
- Only export custom properties that are related to either a Component, a Bundle or a Resource (#50)
  This should reduce the clutter when adding a new property

### Bugfixes

- Do not skip last frame for animated tiles (#61)
- Make sure all custom properties we export have the 'useAs property' flag set (and only this one)
  Not having this flag was preventing to use some some of the properties
- Prevent infinite loop in case of an asset loading error
- Fix typo which was preventing to load the first object collider (#64)
- Fix convex polygon colliders (#65)

## v0.4.2

### Changed

- Removed the `dbg!` macro from the codebase and replaced it with `trace!` (#54)

### Documentation

- Added a note about the `logging` and `tracing` features in the debugging guide (#54)

## v0.4.1

### Changed

- Enable Bevy `file_watcher` feature when running examples to enable assets hot-reloading

### Documentation

- Add a note in the FAQ about assets hot-reloading

### Bugfixes

- Fix hot-reload (#52)

## v0.4.0

**BREAKING CHANGES**
This version brings breaking changes.
A [migration guide](https://adrien-bon.github.io/bevy_ecs_tiled/migrations/v0_4.html) is available to help adapt to these.

### Features

- Add map loading events to give user access to Tiled internal data structure.
- Add various settings to control where we spawn the map.

### Changed

- Rework how user properties are loaded from Tiled. Don't use macros anymore and instead rely upon `bevy_reflect`.
- Take advantage of map loading events and move everything related to physics in a dedicated plugin.
- Rework how we manage physics backends with the perspective to provide more advanced ones in the future.
- Do not insert a `Transform` on every tiles anymore, only do it for tiles with a collider which actually need it (which is likely to improve performances).
- Get ride of `TiledMapBundle` and add a dedicated component to hold the `Handle<TiledMap>`.
- Rename `MapPositioning` to `LayerPositioning`.

### Documentation

- Finalize API reference documentation: all public API are now documented.
- Add various guides and explanations to the book.

### Bugfixes

- Fix tiles colliders position for hexagonal maps (#40)

## v0.3.11

### Bugfixes

- Fix crash when the top-left tile of an infinite map is used (#46)

### Documentation

- Add debug guide
- Add map spawn/despawn/reload guide

## v0.3.10

### Documentation

- Initialize `bevy_ecs_tiled` book (#15)
- Update code documentation

## v0.3.9

### Bugfixes

- Fix compilation issue when not using `physics` feature

## v0.3.8

### Features

- Add the possibility for the user to use a custom physics backend and add an associated example (#30)
- Add a note about isometric (staggered) maps which are not supported and add a dedicated example
- Add a bit of documentation
- Update layers Z-offset so the upper layer will be at offset 0 and layers behind will have negative offset values

### Bugfixes

- Fix objects position for isometric (diamond) maps and update associated example

## v0.3.7

### Features

- Add dedicated marker for Tiled objects (#22), object layers, group layers and image layers
- Regroup tilemaps from the same tile layer but using different tilesets under a common parent entity `TiledMapTileLayerForTileset`
- Add a new `TiledMapDebugPlugin` to draw a simple `arrow_2d` gizmo where Tiled objects are spawned (#18)
- Add a `README.md` file to describe Tiled maps used in examples
- Add `simple hex flat top` asset so we can have some hexagonal 'flat-top' examples
- Rework the `hex_map` example to cycle through different kinds of hexagonal maps

### Bugfixes

- Prevent duplicating objects when there are multiple tilesets (#28)
- Do not rely upon `AssetEvent::added()` to actually spawn a map (#23)
  Instead, query all maps that have a `Changed<Handle<TiledMap>>` or are explictelly marked for reload.
  This allows to delay actual map spawn from asset loading (hence allowing to pre-load maps).
- Fix objects position for hexagonal maps: may not work in all cases, especially for 'infinite' maps

## v0.3.6

### Bugfixes

- Remove the need to add an explicit dependency against 'tiled' crate when using the 'user_properties' feature flag (#21)

## v0.3.5

### Features

- Add support for Avian2D Colliders added from tilesets and object layers (`avian` feature flag) (#14 and #20)

## v0.3.4

### Features

- Add a new example with a simple player-controlled object using Rapier physics
- Add a new example with an isometric map
- Properly handle layers Z-order (see #4, #7 and #9)
- Provide a callback to attach additional components to tiles / objects colliders to improve collisions detection (#7 and #9)
- New feature flag: `user_properties`, map Tiled user properties on tiles and objects to Bevy components (#5 and #10)

### Bugfixes

- Fix bad positioning of objects collider when using MapPositioning::Centered (#11)

## v0.3.3

### Features

- Add support for animated tiles (#4) (note: the Z-layer fix have been reverted, see #7)
- Add `wasm` feature
- Add support for transforming TilemapBundle using (0, 0) as the center (#8)

## v0.3.1

### Features

- Properly handle hexagonal maps (#3)

### Bugfixes

- Do not duplicate path when loading a tilesheet (#2)

## v0.3.0

### Features

- Finite and infinite maps
- Embedded and separate tileset
- Layers are children of the tilemap entity. Tiles are children of layers.
- Visibility is inherited: map -> layer -> tile
- Spawn/despawn
- Rapier Colliders added from tilesets and object layers (`rapier` feature flag)
