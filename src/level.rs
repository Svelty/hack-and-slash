use bevy::prelude::*;

#[allow(dead_code)]
pub const GAME_SLUG: &str = "hack-and-slash";

pub struct LevelPlugin;

impl Plugin for LevelPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(CurrentArena(ArenaLayout::training_ground()))
            .add_systems(Startup, spawn_training_arena);
    }
}

#[derive(Resource, Clone, Debug)]
pub struct CurrentArena(pub ArenaLayout);

#[derive(Clone, Debug)]
pub struct ArenaLayout {
    #[allow(dead_code)]
    pub name: &'static str,
    pub floor_size: Vec2,
    pub floor_height: f32,
    pub player_spawn: Vec3,
    pub dummy_spawn: Vec3,
    pub walls: Vec<ArenaBox>,
    pub props: Vec<ArenaBox>,
}

#[derive(Clone, Copy, Debug)]
pub struct ArenaBox {
    pub translation: Vec3,
    pub size: Vec3,
}

#[derive(Component)]
pub struct ArenaEntity;

impl ArenaLayout {
    pub fn training_ground() -> Self {
        Self {
            name: "Steel Yard",
            floor_size: Vec2::new(22.0, 22.0),
            floor_height: 0.0,
            player_spawn: Vec3::new(0.0, 0.3, 6.5),
            dummy_spawn: Vec3::new(0.0, 0.3, -3.5),
            walls: vec![
                ArenaBox {
                    translation: Vec3::new(0.0, 1.6, -11.2),
                    size: Vec3::new(22.8, 3.2, 0.7),
                },
                ArenaBox {
                    translation: Vec3::new(0.0, 1.6, 11.2),
                    size: Vec3::new(22.8, 3.2, 0.7),
                },
                ArenaBox {
                    translation: Vec3::new(-11.2, 1.6, 0.0),
                    size: Vec3::new(0.7, 3.2, 22.8),
                },
                ArenaBox {
                    translation: Vec3::new(11.2, 1.6, 0.0),
                    size: Vec3::new(0.7, 3.2, 22.8),
                },
            ],
            props: vec![
                ArenaBox {
                    translation: Vec3::new(0.0, 0.25, -3.5),
                    size: Vec3::new(2.2, 0.5, 2.2),
                },
                ArenaBox {
                    translation: Vec3::new(-4.5, 0.2, 1.5),
                    size: Vec3::new(2.6, 0.4, 2.6),
                },
                ArenaBox {
                    translation: Vec3::new(4.5, 0.2, 1.5),
                    size: Vec3::new(2.6, 0.4, 2.6),
                },
            ],
        }
    }
}

pub fn clamp_to_arena(translation: &mut Vec3, arena: &ArenaLayout, margin: f32) {
    let half_size = arena.floor_size * 0.5 - Vec2::splat(margin);
    translation.x = translation.x.clamp(-half_size.x, half_size.x);
    translation.z = translation.z.clamp(-half_size.y, half_size.y);
    translation.y = arena.player_spawn.y;
}

fn spawn_training_arena(
    mut commands: Commands,
    arena: Res<CurrentArena>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let floor_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.20, 0.24),
        perceptual_roughness: 0.92,
        metallic: 0.05,
        ..default()
    });
    let wall_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.26, 0.32),
        perceptual_roughness: 0.88,
        ..default()
    });
    let prop_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.38, 0.30, 0.22),
        perceptual_roughness: 0.95,
        ..default()
    });
    let accent_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.62, 0.18, 0.14),
        emissive: Color::srgb(0.12, 0.02, 0.02).into(),
        ..default()
    });

    let floor = &arena.0;
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(floor.floor_size.x, 0.6, floor.floor_size.y))),
        MeshMaterial3d(floor_material),
        Transform::from_translation(Vec3::new(0.0, floor.floor_height - 0.3, 0.0)),
        ArenaEntity,
    ));

    for wall in &floor.walls {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(wall.size.x, wall.size.y, wall.size.z))),
            MeshMaterial3d(wall_material.clone()),
            Transform::from_translation(wall.translation),
            ArenaEntity,
        ));
    }

    for prop in &floor.props {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(prop.size.x, prop.size.y, prop.size.z))),
            MeshMaterial3d(prop_material.clone()),
            Transform::from_translation(prop.translation),
            ArenaEntity,
        ));
    }

    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.4, 0.05, 8.0))),
        MeshMaterial3d(accent_material),
        Transform::from_translation(Vec3::new(0.0, 0.03, 1.5)),
        ArenaEntity,
    ));

    commands.spawn((
        DirectionalLight {
            illuminance: 18_000.0,
            shadows_enabled: !cfg!(target_arch = "wasm32"),
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -1.0, -0.8, 0.0)),
        ArenaEntity,
    ));

    commands.spawn((
        PointLight {
            intensity: 30_000_000.0,
            range: 40.0,
            radius: 0.4,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(0.0, 10.5, 2.0),
        ArenaEntity,
    ));
}
