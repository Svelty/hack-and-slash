use bevy::prelude::*;
use bevy::transform::TransformSystems;
#[cfg(not(target_arch = "wasm32"))]
use bevy::window::{MonitorSelection, PrimaryWindow, WindowMode};

mod camera;
mod combat;
mod dummy;
mod hud;
mod level;
mod menu;
mod player;

use camera::CameraPlugin;
use combat::{CombatPlugin, CombatSet};
use dummy::DummyPlugin;
use hud::HudPlugin;
use level::LevelPlugin;
use menu::MenuPlugin;
use player::{PlayerPlugin, PlayerSet};

#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum AppState {
    #[default]
    Menu,
    Playing,
}

#[derive(Resource, Default)]
pub struct SessionState {
    pub started: bool,
}

fn main() {
    let mut app = App::new();

    app.insert_resource(ClearColor(Color::srgb(0.05, 0.06, 0.09)))
        .insert_resource(SessionState::default())
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Hack and Slash".into(),
                resolution: (1280u32, 720u32).into(),
                fit_canvas_to_parent: true,
                canvas: Some("#bevy".to_string()),
                ..default()
            }),
            ..default()
        }))
        .init_state::<AppState>()
        .configure_sets(
            Update,
            (
                CombatSet::Input,
                PlayerSet::Movement,
                CombatSet::State,
                PlayerSet::Animation,
            )
                .chain(),
        )
        .configure_sets(
            PostUpdate,
            CombatSet::Hit.after(TransformSystems::Propagate),
        )
        .add_plugins((
            LevelPlugin,
            PlayerPlugin,
            DummyPlugin,
            CameraPlugin,
            CombatPlugin,
            HudPlugin,
            MenuPlugin,
        ));

    #[cfg(not(target_arch = "wasm32"))]
    app.add_systems(Update, toggle_fullscreen);

    app.run();
}

#[cfg(not(target_arch = "wasm32"))]
fn toggle_fullscreen(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut query: Query<&mut Window, With<PrimaryWindow>>,
) {
    if keyboard.just_pressed(KeyCode::F11) {
        let Ok(mut window) = query.single_mut() else {
            return;
        };
        window.mode = match window.mode {
            WindowMode::Windowed => WindowMode::BorderlessFullscreen(MonitorSelection::Current),
            _ => WindowMode::Windowed,
        };
    }
}
