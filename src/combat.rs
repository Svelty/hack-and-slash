use bevy::prelude::*;

use crate::dummy::{apply_dummy_hit, DummyHitOutcome, DummyHurtbox, DummyState, TrainingDummy};
use crate::level::{clamp_to_arena, CurrentArena};
use crate::player::{MovementState, Player, SwordBladeBase, SwordBladeTip};
use crate::AppState;

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AttackDefinitions>()
            .init_resource::<CombatTelemetry>()
            .add_systems(
                Update,
                (
                    handle_attack_input.in_set(CombatSet::Input),
                    advance_combo_state.in_set(CombatSet::State),
                    tick_telemetry.in_set(CombatSet::State),
                )
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(
                PostUpdate,
                weapon_hit_detection
                    .in_set(CombatSet::Hit)
                    .run_if(in_state(AppState::Playing)),
            );
    }
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum CombatSet {
    Input,
    State,
    Hit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttackButton {
    Light,
    Heavy,
}

#[derive(Clone, Copy, Debug)]
pub enum AttackPoseProfile {
    Opener,
    CrossSlash,
    OverheadFinisher,
}

#[derive(Clone, Copy, Debug)]
pub struct AttackDefinition {
    pub name: &'static str,
    pub duration: f32,
    pub hit_start: f32,
    pub hit_end: f32,
    pub combo_start: f32,
    pub combo_end: f32,
    pub damage: f32,
    pub lunge_distance: f32,
    pub next_light: Option<usize>,
    pub next_heavy: Option<usize>,
    pub pose: AttackPoseProfile,
}

impl AttackDefinition {
    pub fn next_attack(self, button: AttackButton) -> Option<usize> {
        match button {
            AttackButton::Light => self.next_light,
            AttackButton::Heavy => self.next_heavy,
        }
    }
}

#[derive(Resource, Clone)]
pub struct AttackDefinitions(pub [AttackDefinition; 3]);

impl Default for AttackDefinitions {
    fn default() -> Self {
        Self([
            AttackDefinition {
                name: "Opening Slash",
                duration: 0.82,
                hit_start: 0.30,
                hit_end: 0.50,
                combo_start: 0.44,
                combo_end: 0.68,
                damage: 22.0,
                lunge_distance: 0.88,
                next_light: Some(1),
                next_heavy: Some(2),
                pose: AttackPoseProfile::Opener,
            },
            AttackDefinition {
                name: "Backhand Slash",
                duration: 0.74,
                hit_start: 0.24,
                hit_end: 0.43,
                combo_start: 0.34,
                combo_end: 0.58,
                damage: 26.0,
                lunge_distance: 0.85,
                next_light: None,
                next_heavy: Some(2),
                pose: AttackPoseProfile::CrossSlash,
            },
            AttackDefinition {
                name: "Overhead Finisher",
                duration: 0.96,
                hit_start: 0.42,
                hit_end: 0.62,
                combo_start: 0.0,
                combo_end: 0.0,
                damage: 40.0,
                lunge_distance: 1.05,
                next_light: None,
                next_heavy: None,
                pose: AttackPoseProfile::OverheadFinisher,
            },
        ])
    }
}

impl AttackDefinitions {
    pub fn definition(&self, index: usize) -> AttackDefinition {
        self.0[index]
    }
}

#[derive(Component, Default)]
pub struct ComboState {
    pub current_attack: Option<usize>,
    pub elapsed: f32,
    pub queued_input: Option<AttackButton>,
    pub invalid_chain: bool,
    pub hit_registered: bool,
    pub applied_lunge: f32,
    pub previous_blade_base: Option<Vec3>,
    pub previous_blade_tip: Option<Vec3>,
}

#[derive(Resource, Default)]
pub struct CombatTelemetry {
    pub last_event: String,
    pub timer: f32,
}

#[derive(Clone)]
pub struct AttackPoseSample {
    pub torso: Quat,
    pub head: Quat,
    pub left_upper_arm: Quat,
    pub left_lower_arm: Quat,
    pub left_hand: Quat,
    pub right_upper_arm: Quat,
    pub right_lower_arm: Quat,
    pub right_hand: Quat,
    pub weapon_socket: Quat,
}

impl Default for AttackPoseSample {
    fn default() -> Self {
        Self {
            torso: Quat::IDENTITY,
            head: Quat::IDENTITY,
            left_upper_arm: Quat::IDENTITY,
            left_lower_arm: Quat::IDENTITY,
            left_hand: Quat::IDENTITY,
            right_upper_arm: Quat::IDENTITY,
            right_lower_arm: Quat::IDENTITY,
            right_hand: Quat::IDENTITY,
            weapon_socket: Quat::IDENTITY,
        }
    }
}

pub fn player_is_attacking(combo: &ComboState) -> bool {
    combo.current_attack.is_some()
}

pub fn reset_combo_state(combo: &mut ComboState, telemetry: &mut CombatTelemetry) {
    combo.current_attack = None;
    combo.elapsed = 0.0;
    combo.queued_input = None;
    combo.invalid_chain = false;
    combo.hit_registered = false;
    combo.applied_lunge = 0.0;
    combo.previous_blade_base = None;
    combo.previous_blade_tip = None;
    telemetry.last_event = "Training reset".to_string();
    telemetry.timer = 1.5;
}

pub fn sample_attack_pose(combo: &ComboState, defs: &AttackDefinitions) -> AttackPoseSample {
    let Some(index) = combo.current_attack else {
        return AttackPoseSample::default();
    };
    let definition = defs.definition(index);
    let progress = (combo.elapsed / definition.duration).clamp(0.0, 1.0);

    match definition.pose {
        AttackPoseProfile::Opener => AttackPoseSample {
            torso: quat_deg(
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.24, -14.0), (0.58, 8.0), (1.0, 0.0)],
                ),
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.24, 42.0), (0.58, -36.0), (1.0, 0.0)],
                ),
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.24, -24.0), (0.58, 18.0), (1.0, 0.0)],
                ),
            ),
            head: quat_deg(
                sample_curve(progress, &[(0.0, 0.0), (0.35, 6.0), (1.0, 0.0)]),
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.24, -14.0), (0.58, 10.0), (1.0, 0.0)],
                ),
                0.0,
            ),
            left_upper_arm: quat_deg(
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.26, -30.0), (0.6, 14.0), (1.0, 0.0)],
                ),
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.26, -24.0), (0.6, 16.0), (1.0, 0.0)],
                ),
                18.0,
            ),
            left_lower_arm: quat_deg(
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.26, -34.0), (0.6, 10.0), (1.0, 0.0)],
                ),
                0.0,
                0.0,
            ),
            left_hand: quat_deg(0.0, 0.0, -16.0),
            right_upper_arm: quat_deg(
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.24, 58.0), (0.58, -68.0), (1.0, 0.0)],
                ),
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.24, 30.0), (0.58, -58.0), (1.0, 0.0)],
                ),
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.24, -74.0), (0.58, 24.0), (1.0, 0.0)],
                ),
            ),
            right_lower_arm: quat_deg(
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.24, -46.0), (0.58, 84.0), (1.0, 0.0)],
                ),
                0.0,
                0.0,
            ),
            right_hand: quat_deg(
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.24, -20.0), (0.58, 28.0), (1.0, 0.0)],
                ),
                0.0,
                0.0,
            ),
            weapon_socket: quat_deg(
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.24, 54.0), (0.58, -82.0), (1.0, 0.0)],
                ),
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.24, 20.0), (0.58, -56.0), (1.0, 0.0)],
                ),
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.24, -34.0), (0.58, 78.0), (1.0, 0.0)],
                ),
            ),
        },
        AttackPoseProfile::CrossSlash => AttackPoseSample {
            torso: quat_deg(
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.22, -5.0), (0.55, 2.0), (1.0, 0.0)],
                ),
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.22, -26.0), (0.58, 24.0), (1.0, 0.0)],
                ),
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.22, 12.0), (0.58, -10.0), (1.0, 0.0)],
                ),
            ),
            head: quat_deg(
                0.0,
                sample_curve(progress, &[(0.0, 0.0), (0.5, 8.0), (1.0, 0.0)]),
                0.0,
            ),
            left_upper_arm: quat_deg(
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.24, -12.0), (0.58, 20.0), (1.0, 0.0)],
                ),
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.24, -10.0), (0.58, 18.0), (1.0, 0.0)],
                ),
                -8.0,
            ),
            left_lower_arm: quat_deg(
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.24, -18.0), (0.58, 22.0), (1.0, 0.0)],
                ),
                0.0,
                0.0,
            ),
            left_hand: quat_deg(0.0, 0.0, 6.0),
            right_upper_arm: quat_deg(
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.22, -26.0), (0.56, 48.0), (1.0, 0.0)],
                ),
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.22, -34.0), (0.56, 28.0), (1.0, 0.0)],
                ),
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.22, 14.0), (0.56, -40.0), (1.0, 0.0)],
                ),
            ),
            right_lower_arm: quat_deg(
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.22, 20.0), (0.56, -35.0), (1.0, 0.0)],
                ),
                0.0,
                0.0,
            ),
            right_hand: quat_deg(
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.22, 15.0), (0.56, -18.0), (1.0, 0.0)],
                ),
                0.0,
                0.0,
            ),
            weapon_socket: quat_deg(
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.22, -18.0), (0.56, 40.0), (1.0, 0.0)],
                ),
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.22, -20.0), (0.56, 30.0), (1.0, 0.0)],
                ),
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.22, 26.0), (0.56, -44.0), (1.0, 0.0)],
                ),
            ),
        },
        AttackPoseProfile::OverheadFinisher => AttackPoseSample {
            torso: quat_deg(
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.25, -18.0), (0.65, 12.0), (1.0, 0.0)],
                ),
                0.0,
                0.0,
            ),
            head: quat_deg(
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.25, 6.0), (0.65, -4.0), (1.0, 0.0)],
                ),
                0.0,
                0.0,
            ),
            left_upper_arm: quat_deg(
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.25, -48.0), (0.65, 28.0), (1.0, 0.0)],
                ),
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.25, -18.0), (0.65, 8.0), (1.0, 0.0)],
                ),
                0.0,
            ),
            left_lower_arm: quat_deg(
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.25, -36.0), (0.65, 20.0), (1.0, 0.0)],
                ),
                0.0,
                0.0,
            ),
            left_hand: quat_deg(0.0, 0.0, 0.0),
            right_upper_arm: quat_deg(
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.25, -72.0), (0.65, 62.0), (1.0, 0.0)],
                ),
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.25, 10.0), (0.65, -8.0), (1.0, 0.0)],
                ),
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.25, -12.0), (0.65, 26.0), (1.0, 0.0)],
                ),
            ),
            right_lower_arm: quat_deg(
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.25, -52.0), (0.65, 52.0), (1.0, 0.0)],
                ),
                0.0,
                0.0,
            ),
            right_hand: quat_deg(
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.25, -24.0), (0.65, 34.0), (1.0, 0.0)],
                ),
                0.0,
                0.0,
            ),
            weapon_socket: quat_deg(
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.25, -92.0), (0.65, 68.0), (1.0, 0.0)],
                ),
                0.0,
                sample_curve(
                    progress,
                    &[(0.0, 0.0), (0.25, 0.0), (0.65, 12.0), (1.0, 0.0)],
                ),
            ),
        },
    }
}

fn handle_attack_input(
    mouse: Res<ButtonInput<MouseButton>>,
    defs: Res<AttackDefinitions>,
    mut telemetry: ResMut<CombatTelemetry>,
    mut player_q: Query<(&mut ComboState, &MovementState), With<Player>>,
) {
    let Ok((mut combo, movement)) = player_q.single_mut() else {
        return;
    };
    if movement.roll_timer > 0.0 {
        return;
    }

    if mouse.just_pressed(MouseButton::Left) {
        handle_input_button(AttackButton::Light, &defs, &mut combo, &mut telemetry);
    }
    if mouse.just_pressed(MouseButton::Right) {
        handle_input_button(AttackButton::Heavy, &defs, &mut combo, &mut telemetry);
    }
}

fn advance_combo_state(
    time: Res<Time>,
    defs: Res<AttackDefinitions>,
    arena: Res<CurrentArena>,
    mut telemetry: ResMut<CombatTelemetry>,
    mut player_q: Query<(&mut ComboState, &mut Transform), With<Player>>,
) {
    let Ok((mut combo, mut transform)) = player_q.single_mut() else {
        return;
    };
    let Some(index) = combo.current_attack else {
        return;
    };

    let definition = defs.definition(index);
    combo.elapsed += time.delta_secs();

    let progress = (combo.elapsed / definition.duration).clamp(0.0, 1.0);
    let target_lunge = definition.lunge_distance * attack_motion_curve(progress);
    let lunge_delta = target_lunge - combo.applied_lunge;
    if lunge_delta.abs() > f32::EPSILON {
        let forward = transform.forward().as_vec3();
        transform.translation += forward * lunge_delta;
        clamp_to_arena(&mut transform.translation, &arena.0, 1.2);
        combo.applied_lunge = target_lunge;
    }

    let in_combo_window =
        combo.elapsed >= definition.combo_start && combo.elapsed <= definition.combo_end;
    if in_combo_window && !combo.invalid_chain {
        if let Some(button) = combo.queued_input.take() {
            if let Some(next_index) = definition.next_attack(button) {
                start_attack(next_index, &defs, &mut combo, &mut telemetry);
                return;
            }

            combo.invalid_chain = true;
            telemetry.last_event = "Mistimed input broke the combo".to_string();
            telemetry.timer = 1.2;
        }
    }

    if combo.elapsed >= definition.duration {
        combo.current_attack = None;
        combo.elapsed = 0.0;
        combo.queued_input = None;
        combo.invalid_chain = false;
        combo.hit_registered = false;
        combo.applied_lunge = 0.0;
        telemetry.last_event = "Combo reset".to_string();
        telemetry.timer = 0.8;
    }
}

fn tick_telemetry(time: Res<Time>, mut telemetry: ResMut<CombatTelemetry>) {
    if telemetry.timer <= 0.0 {
        return;
    }

    telemetry.timer = (telemetry.timer - time.delta_secs()).max(0.0);
    if telemetry.timer <= 0.0 {
        telemetry.last_event.clear();
    }
}

fn weapon_hit_detection(
    defs: Res<AttackDefinitions>,
    mut telemetry: ResMut<CombatTelemetry>,
    mut player_q: Query<(&Transform, &mut ComboState), (With<Player>, Without<TrainingDummy>)>,
    base_q: Query<&GlobalTransform, With<SwordBladeBase>>,
    tip_q: Query<&GlobalTransform, With<SwordBladeTip>>,
    mut dummy_q: Query<
        (&mut DummyState, &mut Transform, &DummyHurtbox),
        (With<TrainingDummy>, Without<Player>),
    >,
) {
    let Ok((player_transform, mut combo)) = player_q.single_mut() else {
        return;
    };
    let Ok(base_transform) = base_q.single() else {
        return;
    };
    let Ok(tip_transform) = tip_q.single() else {
        return;
    };

    let current_base = base_transform.translation();
    let current_tip = tip_transform.translation();

    let Some(index) = combo.current_attack else {
        combo.previous_blade_base = Some(current_base);
        combo.previous_blade_tip = Some(current_tip);
        return;
    };

    let definition = defs.definition(index);
    let in_hit_window =
        combo.elapsed >= definition.hit_start && combo.elapsed <= definition.hit_end;
    if in_hit_window && !combo.hit_registered {
        let Ok((mut dummy_state, dummy_transform, hurtbox)) = dummy_q.single_mut() else {
            combo.previous_blade_base = Some(current_base);
            combo.previous_blade_tip = Some(current_tip);
            return;
        };

        if dummy_state.respawn_timer <= 0.0 {
            let center = dummy_transform.translation + hurtbox.offset;
            let radius = hurtbox.radius;
            let hit = if let (Some(previous_base), Some(previous_tip)) =
                (combo.previous_blade_base, combo.previous_blade_tip)
            {
                blade_sweep_hits(
                    center,
                    radius,
                    previous_base,
                    previous_tip,
                    current_base,
                    current_tip,
                )
            } else {
                distance_to_segment(center, current_base, current_tip) <= radius
            };

            if hit {
                combo.hit_registered = true;
                let direction = (dummy_transform.translation - player_transform.translation)
                    .normalize_or_zero();
                let outcome = apply_dummy_hit(&mut dummy_state, direction, definition.damage);
                telemetry.last_event = match outcome {
                    DummyHitOutcome::Hit => {
                        format!("{} connected for {:.0}", definition.name, definition.damage)
                    }
                    DummyHitOutcome::Defeated => "Finisher crushed the dummy".to_string(),
                };
                telemetry.timer = 1.1;
            }
        }
    }

    combo.previous_blade_base = Some(current_base);
    combo.previous_blade_tip = Some(current_tip);
}

fn handle_input_button(
    button: AttackButton,
    defs: &AttackDefinitions,
    combo: &mut ComboState,
    telemetry: &mut CombatTelemetry,
) {
    if combo.current_attack.is_none() {
        if button == AttackButton::Light {
            start_attack(0, defs, combo, telemetry);
        } else {
            telemetry.last_event = "Open the combo with left click".to_string();
            telemetry.timer = 0.9;
        }
        return;
    }

    combo.queued_input = Some(button);
    telemetry.last_event = match button {
        AttackButton::Light => "Queued light follow-up".to_string(),
        AttackButton::Heavy => "Queued heavy finisher".to_string(),
    };
    telemetry.timer = 0.55;
}

fn start_attack(
    index: usize,
    defs: &AttackDefinitions,
    combo: &mut ComboState,
    telemetry: &mut CombatTelemetry,
) {
    combo.current_attack = Some(index);
    combo.elapsed = 0.0;
    combo.queued_input = None;
    combo.invalid_chain = false;
    combo.hit_registered = false;
    combo.applied_lunge = 0.0;

    let definition = defs.definition(index);
    telemetry.last_event = definition.name.to_string();
    telemetry.timer = 0.8;
}

fn attack_motion_curve(progress: f32) -> f32 {
    if progress < 0.2 {
        progress * 0.5
    } else if progress < 0.6 {
        sample_curve(progress, &[(0.2, 0.1), (0.6, 1.0)])
    } else {
        sample_curve(progress, &[(0.6, 1.0), (1.0, 1.0)])
    }
}

fn blade_sweep_hits(
    center: Vec3,
    radius: f32,
    previous_base: Vec3,
    previous_tip: Vec3,
    current_base: Vec3,
    current_tip: Vec3,
) -> bool {
    let distances = [
        distance_to_segment(center, previous_base, previous_tip),
        distance_to_segment(center, current_base, current_tip),
        distance_to_segment(center, previous_tip, current_tip),
        distance_to_segment(center, previous_base, current_base),
    ];

    distances.into_iter().fold(f32::INFINITY, f32::min) <= radius
}

fn distance_to_segment(point: Vec3, start: Vec3, end: Vec3) -> f32 {
    let segment = end - start;
    let length_sq = segment.length_squared();
    if length_sq <= f32::EPSILON {
        return point.distance(start);
    }

    let t = ((point - start).dot(segment) / length_sq).clamp(0.0, 1.0);
    point.distance(start + segment * t)
}

fn sample_curve(progress: f32, points: &[(f32, f32)]) -> f32 {
    if progress <= points[0].0 {
        return points[0].1;
    }

    for window in points.windows(2) {
        let [(start_t, start_value), (end_t, end_value)] = [window[0], window[1]];
        if progress <= end_t {
            let blend = ((progress - start_t) / (end_t - start_t)).clamp(0.0, 1.0);
            return start_value + (end_value - start_value) * blend;
        }
    }

    points.last().map(|(_, value)| *value).unwrap_or_default()
}

fn quat_deg(x: f32, y: f32, z: f32) -> Quat {
    Quat::from_euler(
        EulerRot::XYZ,
        x.to_radians(),
        y.to_radians(),
        z.to_radians(),
    )
}
