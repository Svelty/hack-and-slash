use bevy::prelude::*;
use bevy::render::camera::CameraRenderGraph;
use bevy::ui::IsDefaultUiCamera;
use bevy_core_pipeline::core_3d::graph::Core3d;

use crate::player::Player;
use crate::AppState;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CameraRig>()
            .add_systems(Startup, setup_camera)
            .add_systems(Update, follow_player.run_if(in_state(AppState::Playing)));
    }
}

#[derive(Component)]
struct GameCamera;

#[derive(Resource)]
struct CameraRig {
    height: f32,
    distance: f32,
    look_height: f32,
}

impl Default for CameraRig {
    fn default() -> Self {
        Self {
            height: 3.8,
            distance: 6.8,
            look_height: 1.45,
        }
    }
}

fn setup_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        CameraRenderGraph::new(Core3d),
        Msaa::Off,
        IsDefaultUiCamera,
        GameCamera,
        Transform::from_xyz(0.0, 6.5, 12.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn follow_player(
    time: Res<Time>,
    rig: Res<CameraRig>,
    player_q: Query<&Transform, With<Player>>,
    mut camera_q: Query<&mut Transform, (With<GameCamera>, Without<Player>)>,
) {
    let Ok(player_transform) = player_q.single() else {
        return;
    };
    let Ok(mut camera_transform) = camera_q.single_mut() else {
        return;
    };

    let forward = player_transform.forward().as_vec3();
    let desired_position =
        player_transform.translation - forward * rig.distance + Vec3::Y * rig.height;
    let look_target = player_transform.translation + Vec3::Y * rig.look_height;
    let blend = (1.0 - (-time.delta_secs() * 8.0).exp()).clamp(0.0, 1.0);

    camera_transform.translation = camera_transform.translation.lerp(desired_position, blend);
    camera_transform.look_at(look_target, Vec3::Y);
}
