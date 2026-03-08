use bevy::prelude::*;

use crate::level::CurrentArena;
use crate::AppState;

pub struct DummyPlugin;

impl Plugin for DummyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_dummy).add_systems(
            Update,
            (tick_dummy_state, update_dummy_material).run_if(in_state(AppState::Playing)),
        );
    }
}

#[derive(Component)]
pub struct TrainingDummy;

#[derive(Component)]
pub struct TargetPoint;

#[derive(Component, Debug)]
pub struct DummyState {
    pub max_health: f32,
    pub health: f32,
    pub flash_timer: f32,
    pub respawn_timer: f32,
    pub recent_hit_timer: f32,
    pub stagger_offset: Vec3,
    pub last_damage: f32,
}

impl Default for DummyState {
    fn default() -> Self {
        Self {
            max_health: 100.0,
            health: 100.0,
            flash_timer: 0.0,
            respawn_timer: 0.0,
            recent_hit_timer: 0.0,
            stagger_offset: Vec3::ZERO,
            last_damage: 0.0,
        }
    }
}

#[derive(Component)]
pub struct DummyHurtbox {
    pub offset: Vec3,
    pub radius: f32,
}

#[derive(Component)]
struct DummyMaterial(pub Handle<StandardMaterial>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DummyHitOutcome {
    Hit,
    Defeated,
}

pub fn reset_dummy_state(transform: &mut Transform, state: &mut DummyState, spawn: Vec3) {
    state.health = state.max_health;
    state.flash_timer = 0.0;
    state.respawn_timer = 0.0;
    state.recent_hit_timer = 0.0;
    state.stagger_offset = Vec3::ZERO;
    state.last_damage = 0.0;
    transform.translation = spawn;
}

pub fn apply_dummy_hit(state: &mut DummyState, direction: Vec3, damage: f32) -> DummyHitOutcome {
    if state.respawn_timer > 0.0 {
        return DummyHitOutcome::Hit;
    }

    state.health = (state.health - damage).max(0.0);
    state.flash_timer = 0.14;
    state.recent_hit_timer = 0.8;
    state.last_damage = damage;
    state.stagger_offset += direction.normalize_or_zero() * 0.42;
    if state.stagger_offset.length() > 0.8 {
        state.stagger_offset = state.stagger_offset.normalize() * 0.8;
    }

    if state.health <= 0.0 {
        state.respawn_timer = 2.2;
        DummyHitOutcome::Defeated
    } else {
        DummyHitOutcome::Hit
    }
}

fn setup_dummy(
    mut commands: Commands,
    arena: Res<CurrentArena>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let dummy_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.66, 0.48, 0.26),
        perceptual_roughness: 0.94,
        ..default()
    });
    let metal_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.20, 0.20, 0.22),
        perceptual_roughness: 0.75,
        metallic: 0.25,
        ..default()
    });

    commands
        .spawn((
            TrainingDummy,
            TargetPoint,
            DummyState::default(),
            DummyHurtbox {
                offset: Vec3::new(0.0, 1.35, 0.0),
                radius: 0.86,
            },
            DummyMaterial(dummy_material.clone()),
            Visibility::default(),
            Transform::from_translation(arena.0.dummy_spawn),
        ))
        .with_children(|parent| {
            parent.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.22, 2.3))),
                MeshMaterial3d(dummy_material.clone()),
                Transform::from_xyz(0.0, 1.3, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(1.5, 0.14, 0.16))),
                MeshMaterial3d(dummy_material.clone()),
                Transform::from_xyz(0.0, 1.48, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Sphere::new(0.28))),
                MeshMaterial3d(dummy_material),
                Transform::from_xyz(0.0, 2.55, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.68, 0.18))),
                MeshMaterial3d(metal_material),
                Transform::from_xyz(0.0, 0.09, 0.0),
            ));
        });
}

fn tick_dummy_state(
    time: Res<Time>,
    arena: Res<CurrentArena>,
    mut dummy_q: Query<(&mut DummyState, &mut Transform), With<TrainingDummy>>,
) {
    let Ok((mut state, mut transform)) = dummy_q.single_mut() else {
        return;
    };

    let dt = time.delta_secs();
    state.flash_timer = (state.flash_timer - dt).max(0.0);
    state.recent_hit_timer = (state.recent_hit_timer - dt).max(0.0);
    state.stagger_offset = state.stagger_offset.lerp(Vec3::ZERO, (dt * 10.0).min(1.0));

    if state.respawn_timer > 0.0 {
        state.respawn_timer = (state.respawn_timer - dt).max(0.0);
        if state.respawn_timer <= 0.0 {
            reset_dummy_state(&mut transform, &mut state, arena.0.dummy_spawn);
        }
    }

    transform.translation = arena.0.dummy_spawn + state.stagger_offset;
}

fn update_dummy_material(
    mut materials: ResMut<Assets<StandardMaterial>>,
    dummy_q: Query<(&DummyState, &DummyMaterial), With<TrainingDummy>>,
) {
    let Ok((state, material)) = dummy_q.single() else {
        return;
    };
    let Some(material) = materials.get_mut(&material.0) else {
        return;
    };

    if state.respawn_timer > 0.0 {
        material.base_color = Color::srgb(0.20, 0.14, 0.12);
        material.emissive = Color::BLACK.into();
        return;
    }

    if state.flash_timer > 0.0 {
        material.base_color = Color::srgb(1.0, 0.92, 0.82);
        material.emissive = Color::srgb(0.45, 0.20, 0.12).into();
    } else {
        material.base_color = Color::srgb(0.66, 0.48, 0.26);
        material.emissive = Color::BLACK.into();
    }
}
