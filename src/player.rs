use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use crate::combat::{sample_attack_pose, ComboState};
use crate::dummy::TargetPoint;
use crate::level::{clamp_to_arena, CurrentArena};
use crate::AppState;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_player)
            .add_systems(
                Update,
                player_movement
                    .in_set(PlayerSet::Movement)
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(
                Update,
                animate_player_pose
                    .in_set(PlayerSet::Animation)
                    .run_if(in_state(AppState::Playing)),
            );
    }
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum PlayerSet {
    Movement,
    Animation,
}

#[derive(Component)]
pub struct Player;

#[derive(Component, Default)]
pub struct MovementState {
    pub forward_speed: f32,
    pub orbit_speed: f32,
    pub turn_speed: f32,
    pub stride_phase: f32,
    pub roll_timer: f32,
    pub roll_direction: f32,
    pub roll_cooldown: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BodyPart {
    Torso,
    Head,
    UpperArmLeft,
    LowerArmLeft,
    HandLeft,
    UpperArmRight,
    LowerArmRight,
    HandRight,
    UpperLegLeft,
    LowerLegLeft,
    FootLeft,
    UpperLegRight,
    LowerLegRight,
    FootRight,
    WeaponSocket,
}

#[derive(Component, Clone)]
pub struct RestTransform(pub Transform);

#[derive(Component)]
pub struct WeaponSocket;

#[derive(Component)]
pub struct SwordBladeBase;

#[derive(Component)]
pub struct SwordBladeTip;

const MAX_FORWARD_SPEED: f32 = 7.0;
const MAX_BACKPEDAL_SPEED: f32 = 3.2;
const MAX_ORBIT_SPEED: f32 = 5.4;
const MOVE_ACCEL: f32 = 26.0;
const ORBIT_ACCEL: f32 = 30.0;
const FACE_TURN_RATE: f32 = 12.5;
const TURN_RESPONSE: f32 = 28.0;
const MAX_VISUAL_TURN_SPEED: f32 = 8.5;
const MAX_PLANAR_SPEED: f32 = 8.6;
const ROLL_SPEED: f32 = 9.4;
const ROLL_DURATION: f32 = 0.34;
const ROLL_COOLDOWN: f32 = 0.22;

pub fn reset_player_state(
    transform: &mut Transform,
    movement: &mut MovementState,
    spawn: Vec3,
    face_target: Vec3,
) {
    *transform = Transform::from_translation(spawn);
    let flat_target = Vec3::new(face_target.x, spawn.y, face_target.z);
    transform.look_at(flat_target, Vec3::Y);
    movement.forward_speed = 0.0;
    movement.orbit_speed = 0.0;
    movement.turn_speed = 0.0;
    movement.stride_phase = 0.0;
    movement.roll_timer = 0.0;
    movement.roll_direction = 0.0;
    movement.roll_cooldown = 0.0;
}

fn setup_player(
    mut commands: Commands,
    arena: Res<CurrentArena>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let body_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.78, 0.76, 0.70),
        perceptual_roughness: 0.92,
        ..default()
    });
    let accent_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.26, 0.36, 0.44),
        perceptual_roughness: 0.78,
        metallic: 0.08,
        ..default()
    });
    let metal_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.74, 0.76, 0.82),
        metallic: 0.72,
        perceptual_roughness: 0.25,
        ..default()
    });
    let grip_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.22, 0.14, 0.10),
        perceptual_roughness: 0.96,
        ..default()
    });

    let torso_mesh = meshes.add(Cuboid::new(0.95, 1.15, 0.48));
    let head_mesh = meshes.add(Sphere::new(0.3));
    let upper_arm_mesh = meshes.add(Capsule3d::new(0.11, 0.34));
    let lower_arm_mesh = meshes.add(Capsule3d::new(0.09, 0.28));
    let hand_mesh = meshes.add(Cuboid::new(0.18, 0.18, 0.18));
    let upper_leg_mesh = meshes.add(Capsule3d::new(0.12, 0.42));
    let lower_leg_mesh = meshes.add(Capsule3d::new(0.1, 0.38));
    let foot_mesh = meshes.add(Cuboid::new(0.22, 0.12, 0.38));
    let sword_blade_mesh = meshes.add(Cuboid::new(0.12, 1.1, 0.06));
    let sword_guard_mesh = meshes.add(Cuboid::new(0.42, 0.08, 0.08));
    let sword_grip_mesh = meshes.add(Cuboid::new(0.08, 0.42, 0.08));
    let pommel_mesh = meshes.add(Sphere::new(0.08));

    let mut player_transform = Transform::from_translation(arena.0.player_spawn);
    player_transform.look_at(
        Vec3::new(
            arena.0.dummy_spawn.x,
            arena.0.player_spawn.y,
            arena.0.dummy_spawn.z,
        ),
        Vec3::Y,
    );

    commands
        .spawn((
            Player,
            MovementState::default(),
            ComboState::default(),
            Visibility::default(),
            player_transform,
        ))
        .with_children(|parent| {
            let torso_transform = Transform::from_xyz(0.0, 1.35, 0.0);
            parent
                .spawn((
                    Mesh3d(torso_mesh.clone()),
                    MeshMaterial3d(accent_material.clone()),
                    torso_transform,
                    BodyPart::Torso,
                    RestTransform(torso_transform.clone()),
                ))
                .with_children(|torso| {
                    let head_transform = Transform::from_xyz(0.0, 0.88, 0.0);
                    torso.spawn((
                        Mesh3d(head_mesh.clone()),
                        MeshMaterial3d(body_material.clone()),
                        head_transform,
                        BodyPart::Head,
                        RestTransform(head_transform.clone()),
                    ));

                    let left_upper_arm_transform = Transform::from_xyz(-0.64, 0.38, 0.0);
                    torso
                        .spawn((
                            Mesh3d(upper_arm_mesh.clone()),
                            MeshMaterial3d(body_material.clone()),
                            left_upper_arm_transform,
                            BodyPart::UpperArmLeft,
                            RestTransform(left_upper_arm_transform.clone()),
                        ))
                        .with_children(|upper_arm| {
                            let left_lower_arm_transform = Transform::from_xyz(0.0, -0.36, 0.0);
                            upper_arm
                                .spawn((
                                    Mesh3d(lower_arm_mesh.clone()),
                                    MeshMaterial3d(body_material.clone()),
                                    left_lower_arm_transform,
                                    BodyPart::LowerArmLeft,
                                    RestTransform(left_lower_arm_transform.clone()),
                                ))
                                .with_children(|lower_arm| {
                                    let left_hand_transform = Transform::from_xyz(0.0, -0.28, 0.0);
                                    lower_arm.spawn((
                                        Mesh3d(hand_mesh.clone()),
                                        MeshMaterial3d(body_material.clone()),
                                        left_hand_transform,
                                        BodyPart::HandLeft,
                                        RestTransform(left_hand_transform.clone()),
                                    ));
                                });
                        });

                    let right_upper_arm_transform = Transform::from_xyz(0.64, 0.38, 0.0);
                    torso
                        .spawn((
                            Mesh3d(upper_arm_mesh.clone()),
                            MeshMaterial3d(body_material.clone()),
                            right_upper_arm_transform,
                            BodyPart::UpperArmRight,
                            RestTransform(right_upper_arm_transform.clone()),
                        ))
                        .with_children(|upper_arm| {
                            let right_lower_arm_transform = Transform::from_xyz(0.0, -0.36, 0.0);
                            upper_arm
                                .spawn((
                                    Mesh3d(lower_arm_mesh.clone()),
                                    MeshMaterial3d(body_material.clone()),
                                    right_lower_arm_transform,
                                    BodyPart::LowerArmRight,
                                    RestTransform(right_lower_arm_transform.clone()),
                                ))
                                .with_children(|lower_arm| {
                                    let right_hand_transform = Transform::from_xyz(0.0, -0.28, 0.0);
                                    lower_arm
                                        .spawn((
                                            Mesh3d(hand_mesh.clone()),
                                            MeshMaterial3d(body_material.clone()),
                                            right_hand_transform,
                                            BodyPart::HandRight,
                                            RestTransform(right_hand_transform.clone()),
                                        ))
                                        .with_children(|hand| {
                                            let socket_transform = Transform {
                                                translation: Vec3::new(0.02, -0.1, 0.0),
                                                rotation: Quat::from_rotation_z(-0.2),
                                                ..default()
                                            };
                                            hand.spawn((
                                                socket_transform,
                                                BodyPart::WeaponSocket,
                                                WeaponSocket,
                                                Visibility::default(),
                                                RestTransform(socket_transform.clone()),
                                            ))
                                            .with_children(|socket| {
                                                socket.spawn((
                                                    Mesh3d(sword_grip_mesh.clone()),
                                                    MeshMaterial3d(grip_material.clone()),
                                                    Transform::from_xyz(0.0, -0.12, 0.0),
                                                ));
                                                socket.spawn((
                                                    Mesh3d(sword_guard_mesh.clone()),
                                                    MeshMaterial3d(metal_material.clone()),
                                                    Transform::from_xyz(0.0, 0.12, 0.0),
                                                ));
                                                socket.spawn((
                                                    Mesh3d(pommel_mesh.clone()),
                                                    MeshMaterial3d(metal_material.clone()),
                                                    Transform::from_xyz(0.0, -0.34, 0.0),
                                                ));
                                                socket
                                                    .spawn((
                                                        Mesh3d(sword_blade_mesh.clone()),
                                                        MeshMaterial3d(metal_material.clone()),
                                                        Transform::from_xyz(0.0, 0.72, 0.0),
                                                    ))
                                                    .with_children(|blade| {
                                                        blade.spawn((
                                                            Transform::from_xyz(0.0, -0.55, 0.0),
                                                            SwordBladeBase,
                                                        ));
                                                        blade.spawn((
                                                            Transform::from_xyz(0.0, 0.55, 0.0),
                                                            SwordBladeTip,
                                                        ));
                                                    });
                                            });
                                        });
                                });
                        });
                });

            let left_upper_leg_transform = Transform::from_xyz(-0.28, 0.72, 0.0);
            parent
                .spawn((
                    Mesh3d(upper_leg_mesh.clone()),
                    MeshMaterial3d(body_material.clone()),
                    left_upper_leg_transform,
                    BodyPart::UpperLegLeft,
                    RestTransform(left_upper_leg_transform.clone()),
                ))
                .with_children(|upper_leg| {
                    let left_lower_leg_transform = Transform::from_xyz(0.0, -0.42, 0.0);
                    upper_leg
                        .spawn((
                            Mesh3d(lower_leg_mesh.clone()),
                            MeshMaterial3d(body_material.clone()),
                            left_lower_leg_transform,
                            BodyPart::LowerLegLeft,
                            RestTransform(left_lower_leg_transform.clone()),
                        ))
                        .with_children(|lower_leg| {
                            let left_foot_transform = Transform::from_xyz(0.0, -0.32, -0.08);
                            lower_leg.spawn((
                                Mesh3d(foot_mesh.clone()),
                                MeshMaterial3d(accent_material.clone()),
                                left_foot_transform,
                                BodyPart::FootLeft,
                                RestTransform(left_foot_transform.clone()),
                            ));
                        });
                });

            let right_upper_leg_transform = Transform::from_xyz(0.28, 0.72, 0.0);
            parent
                .spawn((
                    Mesh3d(upper_leg_mesh),
                    MeshMaterial3d(body_material),
                    right_upper_leg_transform,
                    BodyPart::UpperLegRight,
                    RestTransform(right_upper_leg_transform.clone()),
                ))
                .with_children(|upper_leg| {
                    let right_lower_leg_transform = Transform::from_xyz(0.0, -0.42, 0.0);
                    upper_leg
                        .spawn((
                            Mesh3d(lower_leg_mesh),
                            MeshMaterial3d(accent_material.clone()),
                            right_lower_leg_transform,
                            BodyPart::LowerLegRight,
                            RestTransform(right_lower_leg_transform.clone()),
                        ))
                        .with_children(|lower_leg| {
                            let right_foot_transform = Transform::from_xyz(0.0, -0.32, -0.08);
                            lower_leg.spawn((
                                Mesh3d(foot_mesh),
                                MeshMaterial3d(accent_material),
                                right_foot_transform,
                                BodyPart::FootRight,
                                RestTransform(right_foot_transform.clone()),
                            ));
                        });
                });
        });
}

fn player_movement(
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    arena: Res<CurrentArena>,
    target_q: Query<&GlobalTransform, (With<TargetPoint>, Without<Player>)>,
    mut player_q: Query<(&mut Transform, &mut MovementState, &ComboState), With<Player>>,
) {
    let Ok((mut transform, mut movement, combo)) = player_q.single_mut() else {
        return;
    };

    let dt = time.delta_secs();
    movement.roll_timer = (movement.roll_timer - dt).max(0.0);
    movement.roll_cooldown = (movement.roll_cooldown - dt).max(0.0);

    let attacking = crate::combat::player_is_attacking(combo);
    let can_roll = !attacking && movement.roll_timer <= 0.0 && movement.roll_cooldown <= 0.0;
    if can_roll {
        if keyboard.just_pressed(KeyCode::KeyQ) {
            start_roll(&mut movement, -1.0);
        } else if keyboard.just_pressed(KeyCode::KeyE) {
            start_roll(&mut movement, 1.0);
        }
    }

    let current_position = transform.translation;
    let current_forward = horizontal(transform.forward().as_vec3());
    let current_right = horizontal(transform.right().as_vec3());
    let target_position = nearest_target_position(current_position, &target_q);
    let desired_facing = if let Some(target_position) = target_position {
        let radial = horizontal(target_position - current_position);
        if radial.length_squared() > 0.0 {
            radial.normalize_or_zero()
        } else {
            current_forward
        }
    } else {
        current_forward
    };

    let planar_velocity = if movement.roll_timer > 0.0 {
        movement.forward_speed = approach(movement.forward_speed, 0.0, MOVE_ACCEL * 2.0 * dt);
        movement.orbit_speed = approach(movement.orbit_speed, 0.0, ORBIT_ACCEL * 2.0 * dt);

        let roll_progress = 1.0 - (movement.roll_timer / ROLL_DURATION).clamp(0.0, 1.0);
        let roll_speed = ROLL_SPEED * ((roll_progress * PI).sin().max(0.22));
        current_right * movement.roll_direction * roll_speed
    } else {
        let mut target_forward = 0.0;
        let mut target_orbit = 0.0;

        if !attacking {
            if keyboard.pressed(KeyCode::KeyW) {
                target_forward += MAX_FORWARD_SPEED;
            }
            if keyboard.pressed(KeyCode::KeyS) {
                target_forward -= MAX_BACKPEDAL_SPEED;
            }
            if keyboard.pressed(KeyCode::KeyA) {
                target_orbit -= MAX_ORBIT_SPEED;
            }
            if keyboard.pressed(KeyCode::KeyD) {
                target_orbit += MAX_ORBIT_SPEED;
            }
        }

        movement.forward_speed = approach(movement.forward_speed, target_forward, MOVE_ACCEL * dt);
        movement.orbit_speed = approach(movement.orbit_speed, target_orbit, ORBIT_ACCEL * dt);

        if let Some(target_position) = target_position {
            let radial = horizontal(target_position - current_position).normalize_or_zero();
            let tangent = Vec3::new(-radial.z, 0.0, radial.x);
            radial * movement.forward_speed + tangent * movement.orbit_speed
        } else {
            let forward = current_forward;
            let right = current_right;
            let lateral_speed = movement.orbit_speed;
            forward * movement.forward_speed + right * lateral_speed
        }
    };

    let max_speed = if movement.roll_timer > 0.0 {
        ROLL_SPEED
    } else {
        MAX_PLANAR_SPEED
    };
    let planar_velocity = planar_velocity.clamp_length_max(max_speed);
    transform.translation += planar_velocity * dt;
    clamp_to_arena(&mut transform.translation, &arena.0, 1.2);
    update_facing(&mut transform, &mut movement, desired_facing, dt);

    let stride_scale = if movement.roll_timer > 0.0 {
        1.0
    } else {
        (planar_velocity.length() / MAX_PLANAR_SPEED).clamp(0.0, 1.0)
    };
    movement.stride_phase = (movement.stride_phase + stride_scale * 8.0 * dt).rem_euclid(TAU);
}

fn animate_player_pose(
    defs: Res<crate::combat::AttackDefinitions>,
    player_q: Query<(&MovementState, &ComboState), With<Player>>,
    mut part_q: Query<(&BodyPart, &RestTransform, &mut Transform)>,
) {
    let Ok((movement, combo)) = player_q.single() else {
        return;
    };

    let attack_pose = sample_attack_pose(combo, &defs);
    let planar_speed = Vec2::new(movement.forward_speed, movement.orbit_speed).length();
    let move_blend = (planar_speed / MAX_PLANAR_SPEED).clamp(0.0, 1.0);
    let stride = movement.stride_phase.sin();
    let bob = (movement.stride_phase * 2.0).sin() * 0.05 * move_blend;
    let forward_factor = if planar_speed > 0.01 {
        movement.forward_speed / planar_speed
    } else {
        0.0
    };
    let orbit_factor = if planar_speed > 0.01 {
        movement.orbit_speed / planar_speed
    } else {
        0.0
    };
    let turn_lean = (movement.turn_speed / MAX_VISUAL_TURN_SPEED).clamp(-1.0, 1.0) * 0.16;
    let orbit_lean = (-movement.orbit_speed / MAX_ORBIT_SPEED).clamp(-1.0, 1.0) * 0.12;
    let forward_phase = if forward_factor < -0.2 { -0.6 } else { 1.0 };
    let leg_swing = stride * 0.75 * move_blend * forward_phase;
    let arm_swing = stride * 0.45 * move_blend * forward_phase;
    let orbit_step = stride * 0.22 * move_blend * orbit_factor;
    let roll_progress = 1.0 - (movement.roll_timer / ROLL_DURATION).clamp(0.0, 1.0);
    let roll_blend = if movement.roll_timer > 0.0 {
        (roll_progress * PI).sin().max(0.22)
    } else {
        0.0
    };
    let roll_dir = movement.roll_direction;

    for (part, rest, mut transform) in &mut part_q {
        let mut posed = rest.0.clone();
        match part {
            BodyPart::Torso => {
                posed.translation.y += bob - 0.22 * roll_blend;
                posed.rotation *= quat_xyz(
                    -0.06 * move_blend + 0.46 * roll_blend,
                    0.0,
                    -turn_lean + orbit_lean - roll_dir * 0.58 * roll_blend,
                );
                posed.rotation *= attack_pose.torso;
            }
            BodyPart::Head => {
                posed.translation.y += bob * 0.2 - 0.04 * roll_blend;
                posed.rotation *= quat_xyz(
                    0.04 * move_blend - 0.22 * roll_blend,
                    0.0,
                    orbit_lean * 0.3 + roll_dir * 0.18 * roll_blend,
                );
                posed.rotation *= attack_pose.head;
            }
            BodyPart::UpperArmLeft => {
                posed.rotation *= quat_xyz(
                    -arm_swing - 0.58 * roll_blend,
                    0.0,
                    0.18 - orbit_step * 0.4 + 0.24 * roll_blend,
                );
                posed.rotation *= attack_pose.left_upper_arm;
            }
            BodyPart::LowerArmLeft => {
                let bend = leg_swing.max(0.0) * 0.18;
                posed.rotation *= quat_xyz(-bend - 0.52 * roll_blend, 0.0, -orbit_step * 0.2);
                posed.rotation *= attack_pose.left_lower_arm;
            }
            BodyPart::HandLeft => {
                posed.rotation *= quat_xyz(0.18 * roll_blend, 0.0, 0.12 * roll_blend);
                posed.rotation *= attack_pose.left_hand;
            }
            BodyPart::UpperArmRight => {
                posed.rotation *= quat_xyz(
                    arm_swing - 0.54 * roll_blend,
                    0.0,
                    -0.18 - orbit_step * 0.4 - 0.18 * roll_blend,
                );
                posed.rotation *= attack_pose.right_upper_arm;
            }
            BodyPart::LowerArmRight => {
                let bend = (-leg_swing).max(0.0) * 0.18;
                posed.rotation *= quat_xyz(-bend - 0.46 * roll_blend, 0.0, -orbit_step * 0.2);
                posed.rotation *= attack_pose.right_lower_arm;
            }
            BodyPart::HandRight => {
                posed.rotation *= quat_xyz(0.12 * roll_blend, 0.0, -0.12 * roll_blend);
                posed.rotation *= attack_pose.right_hand;
            }
            BodyPart::UpperLegLeft => {
                posed.rotation *= quat_xyz(
                    leg_swing + 0.34 * roll_blend,
                    0.0,
                    -orbit_step - roll_dir * 0.24 * roll_blend,
                );
            }
            BodyPart::LowerLegLeft => {
                posed.rotation *= quat_xyz(
                    (-leg_swing).max(0.0) * 0.55 + 0.48 * roll_blend,
                    0.0,
                    -orbit_step * 0.4,
                );
            }
            BodyPart::FootLeft => {
                posed.rotation *= quat_xyz(
                    -leg_swing * 0.3 - 0.18 * roll_blend,
                    0.0,
                    -orbit_step * 0.35,
                );
            }
            BodyPart::UpperLegRight => {
                posed.rotation *= quat_xyz(
                    -leg_swing + 0.34 * roll_blend,
                    0.0,
                    -orbit_step - roll_dir * 0.24 * roll_blend,
                );
            }
            BodyPart::LowerLegRight => {
                posed.rotation *= quat_xyz(
                    leg_swing.max(0.0) * 0.55 + 0.48 * roll_blend,
                    0.0,
                    -orbit_step * 0.4,
                );
            }
            BodyPart::FootRight => {
                posed.rotation *=
                    quat_xyz(leg_swing * 0.3 - 0.18 * roll_blend, 0.0, -orbit_step * 0.35);
            }
            BodyPart::WeaponSocket => {
                posed.rotation *= quat_xyz(0.18 * roll_blend, 0.0, roll_dir * 0.12 * roll_blend);
                posed.rotation *= attack_pose.weapon_socket;
            }
        }
        *transform = posed;
    }
}

fn nearest_target_position(
    player_position: Vec3,
    target_q: &Query<&GlobalTransform, (With<TargetPoint>, Without<Player>)>,
) -> Option<Vec3> {
    target_q
        .iter()
        .map(|target| target.translation())
        .min_by(|a, b| {
            player_position
                .distance_squared(*a)
                .partial_cmp(&player_position.distance_squared(*b))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
}

fn start_roll(movement: &mut MovementState, direction: f32) {
    movement.forward_speed = 0.0;
    movement.orbit_speed = 0.0;
    movement.roll_timer = ROLL_DURATION;
    movement.roll_direction = direction.signum();
    movement.roll_cooldown = ROLL_DURATION + ROLL_COOLDOWN;
}

fn update_facing(
    transform: &mut Transform,
    movement: &mut MovementState,
    desired_facing: Vec3,
    dt: f32,
) {
    let desired_facing = horizontal(desired_facing).normalize_or_zero();
    let current_forward = horizontal(transform.forward().as_vec3()).normalize_or_zero();
    if desired_facing.length_squared() <= 0.001 || current_forward.length_squared() <= 0.001 {
        movement.turn_speed = approach(movement.turn_speed, 0.0, TURN_RESPONSE * dt);
        return;
    }

    let signed_angle = current_forward
        .cross(desired_facing)
        .y
        .atan2(current_forward.dot(desired_facing));
    let desired_turn_speed = if dt > 0.0 {
        (signed_angle / dt).clamp(-MAX_VISUAL_TURN_SPEED, MAX_VISUAL_TURN_SPEED)
    } else {
        0.0
    };
    movement.turn_speed = approach(movement.turn_speed, desired_turn_speed, TURN_RESPONSE * dt);

    let target_rotation = Quat::from_rotation_arc(Vec3::NEG_Z, desired_facing);
    transform.rotation = transform
        .rotation
        .slerp(target_rotation, (FACE_TURN_RATE * dt).min(1.0));
}

fn horizontal(vector: Vec3) -> Vec3 {
    Vec3::new(vector.x, 0.0, vector.z).normalize_or_zero()
}

fn approach(current: f32, target: f32, max_delta: f32) -> f32 {
    let delta = target - current;
    if delta.abs() <= max_delta {
        target
    } else {
        current + delta.signum() * max_delta
    }
}

fn quat_xyz(x: f32, y: f32, z: f32) -> Quat {
    Quat::from_euler(EulerRot::XYZ, x, y, z)
}
