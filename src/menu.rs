use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;

use crate::combat::{reset_combo_state, CombatTelemetry, ComboState};
use crate::dummy::{reset_dummy_state, DummyState, TrainingDummy};
use crate::level::CurrentArena;
use crate::player::{reset_player_state, MovementState, Player};
use crate::{AppState, SessionState};

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Menu), spawn_menu)
            .add_systems(OnExit(AppState::Menu), despawn_menu)
            .add_systems(
                Update,
                (
                    menu_button_interaction.run_if(in_state(AppState::Menu)),
                    return_to_menu_on_esc.run_if(in_state(AppState::Playing)),
                ),
            );
    }
}

#[derive(Component)]
struct MenuRoot;

#[derive(Component)]
enum MenuButton {
    StartTraining,
    Resume,
}

fn spawn_menu(mut commands: Commands, session: Res<SessionState>) {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(12.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.03, 0.05, 0.88)),
            MenuRoot,
        ))
        .with_children(|parent| {
            spawn_title(parent);
            spawn_button(
                parent,
                if session.started {
                    "Restart Training"
                } else {
                    "Start Training"
                },
                Color::srgb(0.42, 0.17, 0.14),
                Color::srgb(0.72, 0.34, 0.28),
                MenuButton::StartTraining,
            );
            if session.started {
                spawn_button(
                    parent,
                    "Resume",
                    Color::srgb(0.16, 0.23, 0.16),
                    Color::srgb(0.34, 0.56, 0.36),
                    MenuButton::Resume,
                );
            }
        });
}

#[allow(clippy::type_complexity)]
fn menu_button_interaction(
    mut buttons: Query<
        (
            &Interaction,
            &MenuButton,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        (Changed<Interaction>, With<Button>),
    >,
    arena: Res<CurrentArena>,
    mut session: ResMut<SessionState>,
    mut telemetry: ResMut<CombatTelemetry>,
    mut next_state: ResMut<NextState<AppState>>,
    mut player_q: Query<
        (&mut Transform, &mut MovementState, &mut ComboState),
        (With<Player>, Without<TrainingDummy>),
    >,
    mut dummy_q: Query<(&mut Transform, &mut DummyState), (With<TrainingDummy>, Without<Player>)>,
) {
    for (interaction, button, mut background, mut border) in &mut buttons {
        match interaction {
            Interaction::Hovered => {
                *background = BackgroundColor(Color::srgb(0.28, 0.31, 0.38));
                *border = BorderColor::all(Color::srgb(0.82, 0.84, 0.90));
            }
            Interaction::None => {
                *background = BackgroundColor(Color::srgb(0.18, 0.20, 0.28));
                *border = BorderColor::all(Color::srgb(0.42, 0.46, 0.58));
            }
            Interaction::Pressed => match button {
                MenuButton::StartTraining => {
                    if let Ok((mut player_transform, mut movement, mut combo)) =
                        player_q.single_mut()
                    {
                        reset_player_state(
                            &mut player_transform,
                            &mut movement,
                            arena.0.player_spawn,
                            arena.0.dummy_spawn,
                        );
                        reset_combo_state(&mut combo, &mut telemetry);
                    }
                    if let Ok((mut dummy_transform, mut dummy_state)) = dummy_q.single_mut() {
                        reset_dummy_state(
                            &mut dummy_transform,
                            &mut dummy_state,
                            arena.0.dummy_spawn,
                        );
                    }
                    session.started = true;
                    next_state.set(AppState::Playing);
                }
                MenuButton::Resume => {
                    next_state.set(AppState::Playing);
                }
            },
        }
    }
}

fn return_to_menu_on_esc(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if keyboard.just_pressed(KeyCode::Escape) {
        next_state.set(AppState::Menu);
    }
}

fn spawn_title(parent: &mut ChildSpawnerCommands) {
    parent.spawn((
        Text::new("HACK AND SLASH"),
        TextFont {
            font_size: 54.0,
            ..default()
        },
        TextColor(Color::WHITE),
        Node {
            margin: UiRect::bottom(Val::Px(8.0)),
            ..default()
        },
    ));
    parent.spawn((
        Text::new("Third-person melee prototype with combo timing and a training dummy"),
        TextFont {
            font_size: 18.0,
            ..default()
        },
        TextColor(Color::srgb(0.74, 0.76, 0.82)),
        Node {
            margin: UiRect::bottom(Val::Px(18.0)),
            ..default()
        },
    ));
    parent.spawn((
        Text::new("Soft lock-on movement: W closes in, S pulls back, A/D orbit, Q/E sidestep, LMB chains, RMB finishes, Esc opens menu"),
        TextFont {
            font_size: 16.0,
            ..default()
        },
        TextColor(Color::srgb(0.60, 0.62, 0.70)),
        Node {
            margin: UiRect::bottom(Val::Px(20.0)),
            ..default()
        },
    ));
}

fn spawn_button(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    bg: Color,
    border: Color,
    button: MenuButton,
) {
    parent
        .spawn((
            Button,
            Node {
                width: Val::Px(320.0),
                height: Val::Px(54.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(border),
            button,
        ))
        .with_children(|child| {
            child.spawn((
                Text::new(label),
                TextFont {
                    font_size: 18.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });
}

fn despawn_menu(mut commands: Commands, root_q: Query<Entity, With<MenuRoot>>) {
    for entity in &root_q {
        commands.entity(entity).despawn();
    }
}
