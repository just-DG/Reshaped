use bevy::{camera::{RenderTarget, ScalingMode}, post_process::bloom::Bloom, prelude::*, render::{render_resource::TextureFormat, view::Tonemapping}};

use super::player::Player;
use crate::state::GameState;

const BAR_EMPTY: Color = Color::srgb(0.2, 0.2, 0.2);

#[derive(Component)]
struct HpBar(usize);

#[derive(Component)]
struct PortraitCamera(usize);

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Arena), spawn_hud.after(super::initiate_arena))
            .add_systems(Update, (update_hud, update_cam_position).chain().run_if(in_state(GameState::Arena)));
    }
}

fn spawn_hud(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    players: Query<(&Player, &Transform)>,
) {
    for (player, transform) in players {
        let portrait = images.add(Image::new_target_texture(
            128,
            128,
            TextureFormat::Rgba8UnormSrgb,
            None,
        ));

        commands.spawn((
            PortraitCamera(player.slot),
            Camera2d,
            Camera {
                order: -1 - player.slot as isize,
                ..default()
            },
            RenderTarget::Image(portrait.clone().into()),
            Projection::Orthographic(OrthographicProjection {
                scaling_mode: ScalingMode::Fixed { width: 200., height: 200. },
                ..OrthographicProjection::default_2d()
            }),
            Transform::from_xyz(transform.translation.x, transform.translation.y, 0.),
            Bloom::NATURAL,
            Tonemapping::TonyMcMapface,
            DespawnOnExit(GameState::Arena),
        ));

        commands.spawn((
            player_display(player.slot, player.color, portrait),
            DespawnOnExit(GameState::Arena),
        ));
    }
}

fn player_display(
    idx: usize,
    color: Color,
    portrait: Handle<Image>,
) -> impl Bundle {
    let margin = Val::Rem(3.);
    let left = idx % 2 == 0;
    let top = idx < 2;

    (
        Node {
            position_type: PositionType::Absolute,
            left: if left { margin } else { Val::Auto },
            right: if !left { margin } else { Val::Auto },
            top: if top { margin } else { Val::Auto },
            bottom: if !top { margin } else { Val::Auto },
            width: Val::Rem(20.),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            flex_direction: if left { FlexDirection::RowReverse } else { FlexDirection::Row },
            ..default()
        },
        children![
            (
                Node {
                    width: Val::Percent(100.),
                    height: Val::Rem(1.25),
                    border_radius: BorderRadius::all(Val::Rem(0.625)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                Outline::new(Val::Rem(0.25), Val::ZERO, Color::WHITE),
                BackgroundColor(BAR_EMPTY),
                children![(
                    HpBar(idx),
                    Node {
                        width: Val::Percent(100.),
                        height: Val::Percent(100.),
                        border_radius: BorderRadius::all(Val::Rem(0.625)),
                        ..default()
                    },
                    BackgroundColor(color),
                )],
            ),
            (
                Node {
                    width: Val::Rem(5.),
                    height: Val::Rem(5.),
                    flex_shrink: 0.,
                    margin: if left { UiRect::right(Val::Rem(-0.75)) } else { UiRect::left(Val::Rem(-0.75)) },
                    border: UiRect::all(Val::Rem(0.25)),
                    border_radius: BorderRadius::MAX,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(BAR_EMPTY),
                BorderColor::all(Color::WHITE),
                children![(
                    Node {
                        width: Val::Percent(100.),
                        height: Val::Percent(100.),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    ImageNode::new(portrait),
                )],
            )
        ]
    )
}

fn update_hud(
    players: Query<&Player>,
    bars: Query<(&HpBar, &mut Node)>,
) {
    let get_player_hp = |idx: usize| {
        players.iter().find(|x| x.slot == idx).map_or((0., 100.), |x| (x.hp.max(0.), x.shape.stats().max_hp))
    };
    
    for (bar, mut node) in bars {
        let (curr_hp, max_hp) = get_player_hp(bar.0);

        let width = Val::Percent(curr_hp / max_hp * 100.);
        if width != node.width {
            node.width = width;
        }
    }
}

fn update_cam_position(
    cameras: Query<(&PortraitCamera, &mut Transform)>,
    players: Query<(&Player, &Transform), Without<PortraitCamera>>,
) {
    for (camera, mut transform) in cameras {
        let Some((_, player_transform)) = players.iter().find(|x| x.0.slot == camera.0) else { continue; };

        transform.translation.x = player_transform.translation.x;
        transform.translation.y = player_transform.translation.y;
    }
}
