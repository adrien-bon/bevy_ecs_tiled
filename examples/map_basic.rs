//! This example shows the basic usage of the plugin.

use bevy::prelude::*;
use bevy_ecs_tiled::prelude::*;

mod helper;

fn main() {
    App::new()
        // Bevy default plugins: prevent blur effect by changing default sampling
        .add_plugins(DefaultPlugins.build().set(ImagePlugin::default_nearest()))
        // Add bevy_ecs_tiled plugin: bevy_ecs_tilemap::TilemapPlugin will
        // be automatically added as well if it's not already done
        .add_plugins(TiledPlugin::default())
        // Examples helper plugins, such as the logic to pan and zoom the camera
        // This should not be used directly in your game (but you can always have a look)
        .add_plugins(helper::HelperPlugin)
        // Add our systems and run the app!
        .add_systems(Startup, startup)
        .run();
}

fn startup(mut commands: Commands, asset_server: Res<AssetServer>) {
    // Spawn a 2D camera (required by Bevy)
    commands.spawn(Camera2d);

    // Load a map then spawn it (an other map can be given on the command line)
    let map = std::env::args()
        .nth(1)
        .unwrap_or_else(|| String::from("maps/orthogonal/finite.tmx"));
    let is_isometric = map.contains("isometric");
    let mut entity = commands.spawn((
        // Only the [`TiledMap`] component is actually required to spawn a map.
        TiledMap(asset_server.load(map)),
        // But you can add extra components to change the defaults settings and how
        // your map is actually displayed
        TilemapAnchor::Center,
    ));
    if is_isometric {
        // For isometric maps: sort chunks along the y-axis so tiles overlap correctly
        // (see the `orientation_isometric` example).
        entity.insert(TilemapRenderSettings {
            render_chunk_size: UVec2::new(64, 1),
            y_sort: true,
        });
    }
}
