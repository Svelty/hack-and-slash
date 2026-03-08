use bevy::prelude::*;

use crate::combat::{AttackButton, AttackDefinitions, CombatTelemetry, ComboState};
use crate::dummy::{DummyState, TrainingDummy};
use crate::player::{MovementState, Player};
use crate::AppState;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), spawn_hud)
            .add_systems(OnExit(AppState::Playing), despawn_hud)
            .add_systems(Update, update_hud.run_if(in_state(AppState::Playing)));
    }
}

#[derive(Component)]
struct HudRoot;

#[derive(Component)]
struct HudText;

fn spawn_hud(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(14.0),
                top: Val::Px(14.0),
                padding: UiRect::all(Val::Px(14.0)),
                max_width: Val::Px(420.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.03, 0.05, 0.72)),
            HudRoot,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new(""),
                TextFont {
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                HudText,
            ));
        });
}

fn update_hud(
    defs: Res<AttackDefinitions>,
    telemetry: Res<CombatTelemetry>,
    player_q: Query<(&MovementState, &ComboState), With<Player>>,
    dummy_q: Query<&DummyState, With<TrainingDummy>>,
    mut text_q: Query<&mut Text, With<HudText>>,
) {
    let Ok((movement, combo)) = player_q.single() else {
        return;
    };
    let Ok(dummy) = dummy_q.single() else {
        return;
    };
    let Ok(mut text) = text_q.single_mut() else {
        return;
    };

    let combo_label = combo
        .current_attack
        .map(|index| defs.definition(index).name)
        .unwrap_or("Idle");
    let queued = combo
        .queued_input
        .map(|button| match button {
            AttackButton::Light => "Queued: Light",
            AttackButton::Heavy => "Queued: Heavy",
        })
        .unwrap_or("Queued: None");
    let move_mode = if movement.forward_speed.abs() < 0.1
        && movement.orbit_speed.abs() < 0.1
        && movement.strafe_speed.abs() < 0.1
        && movement.turn_speed.abs() < 0.1
    {
        "Idle"
    } else if movement.orbit_speed.abs() > 0.1 && movement.strafe_speed.abs() > 0.1 {
        "Orbiting + Sidestepping"
    } else if movement.orbit_speed.abs() > 0.1 && movement.forward_speed.abs() > 0.1 {
        "Orbiting"
    } else if movement.orbit_speed.abs() > 0.1 {
        "Orbiting"
    } else if movement.strafe_speed.abs() > 0.1 {
        "Sidestepping"
    } else if movement.forward_speed < -0.1 {
        "Backpedaling"
    } else if movement.forward_speed > 0.1 {
        "Closing In"
    } else if movement.turn_speed.abs() > 0.1 {
        "Facing Target"
    } else {
        "Moving"
    };
    let dummy_status = if dummy.respawn_timer > 0.0 {
        format!("Dummy respawning in {:.1}s", dummy.respawn_timer)
    } else if dummy.recent_hit_timer > 0.0 {
        format!(
            "Dummy HP: {:.0}/{:.0}  Last hit: {:.0}",
            dummy.health, dummy.max_health, dummy.last_damage
        )
    } else {
        format!("Dummy HP: {:.0}/{:.0}", dummy.health, dummy.max_health)
    };

    text.0 = format!(
        "Controls\nW close in  S pull back  A/D orbit  Q/E sidestep  LMB combo  RMB finisher  Esc menu\n\nCombat\nAttack: {combo_label}\n{queued}\nMode: {move_mode}\n\nTraining Dummy\n{dummy_status}\n\nFeedback\n{}",
        if telemetry.last_event.is_empty() {
            "Awaiting input".to_string()
        } else {
            telemetry.last_event.clone()
        }
    );
}

fn despawn_hud(mut commands: Commands, root_q: Query<Entity, With<HudRoot>>) {
    for entity in &root_q {
        commands.entity(entity).despawn();
    }
}
