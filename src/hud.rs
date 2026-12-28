//! Crosshair, temporary notices and F3 diagnostics. Survival bars live in vitals.
use crate::{
    ChunkEntities, Controls, Key, game, i18n, player,
    world::{self, World},
};
use bevy::prelude::*;
#[derive(Component)]
pub struct Crosshair;

#[derive(Component)]
pub struct Hud;

pub fn setup(mut commands: Commands, assets: Res<AssetServer>) {
    commands.spawn((
        Crosshair,
        ImageNode::new(assets.load("ui/hud/crosshair.png")),
        Node {
            width: px(16),
            height: px(16),
            position_type: PositionType::Absolute,
            left: percent(50),
            top: percent(50),
            margin: UiRect {
                left: px(-8),
                top: px(-8),
                ..default()
            },
            ..default()
        },
    ));
    commands.spawn((
        Text::new(""),
        TextFont {
            font: assets.load("ui/menu/Lato-Bold.ttf"),
            font_size: 16.,
            ..default()
        },
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            left: px(16),
            top: px(128),
            max_width: percent(46),
            border: UiRect::left(px(3)),
            padding: UiRect::axes(px(14), px(9)),
            ..default()
        },
        BorderColor::all(Color::srgb_u8(225, 175, 96)),
        BorderRadius::all(px(7)),
        BackgroundColor(Color::srgba(0.02, 0.04, 0.08, 0.86)),
        Hud,
    ));
}

type CrossFilter = (With<Crosshair>, Without<Hud>);
#[derive(Default)]
pub struct Performance {
    enabled: bool,
    frames: u32,
    elapsed: f32,
    fps: f32,
    peak: f32,
    worst_ms: f32,
    refresh: f32,
    message: i18n::Message,
    barrier: bool,
    visible: bool,
}
#[allow(clippy::too_many_arguments)]
pub fn update_hud(
    locale: Res<i18n::Locale>,
    controls: Res<Controls>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time<Real>>,
    cache: Res<ChunkEntities>,
    mut perf: Local<Performance>,
    world: Res<World>,
    s: Res<game::Session>,
    cursor: Single<&bevy::window::CursorOptions>,
    camera: Single<(
        &Transform,
        &player::Player,
        Option<&bevy::camera::visibility::VisibleEntities>,
    )>,
    window: Single<&Window>,
    mut hud: Single<(&mut Text, &mut Visibility, &mut Node), With<Hud>>,
    mut cross: Single<&mut Visibility, CrossFilter>,
) {
    let (text, show, panel) = &mut *hud;
    let top = px(if !s.stats.creative && window.width() < 1260. {
        206.
    } else {
        128.
    });
    if panel.top != top {
        panel.top = top;
    }
    let hide = s.menu || (cursor.visible && (s.slot != 0 || !s.stats.creative));
    cross.set_if_neq(if hide || cursor.visible {
        Visibility::Hidden
    } else {
        Visibility::Visible
    });
    if hide {
        show.set_if_neq(Visibility::Hidden);
        perf.visible = false;
        return;
    }
    let stats = &s.stats;
    let (tf, player, visible) = *camera;
    let toggle = controls.tap(&keys, Key::Debug);
    if toggle {
        perf.enabled = !perf.enabled;
    }
    perf.frames += 1;
    perf.elapsed += time.delta_secs();
    perf.peak = perf.peak.max(time.delta_secs() * 1000.);
    if perf.elapsed >= 0.5 {
        perf.worst_ms = perf.peak;
        perf.peak = 0.;
        perf.fps = perf.frames as f32 / perf.elapsed;
        perf.frames = 0;
        perf.elapsed = 0.;
    }
    let barrier = !world.settings.wrap
        && world.settings.radius as f32 - tf.translation.xz().abs().max_element() < 4.;
    perf.refresh -= time.delta_secs();
    if perf.visible
        && !toggle
        && !locale.is_changed()
        && !controls.is_changed()
        && perf.message == s.message
        && barrier == perf.barrier
        && (!perf.enabled || perf.refresh > 0.)
    {
        return;
    }
    perf.visible = true;
    perf.barrier = barrier;
    perf.message.clone_from(&s.message);
    perf.refresh = 0.1;
    let mut label = s.message.render(&locale);
    if barrier {
        if !label.is_empty() {
            label.push_str("  •  ");
        }
        label.push_str(locale.text("world.barrier"));
    }
    if perf.enabled {
        let key = |a| controls.label(a, &locale);
        let status = if player.flying {
            locale.format(
                "debug.flight",
                &[
                    ("up", &(key(Key::Jump))),
                    ("down", &(key(Key::Crouch))),
                    ("sprint", &(key(Key::Sprint))),
                    ("fly", &(key(Key::Fly))),
                ],
            )
        } else if stats.creative {
            locale.format(
                "debug.creative",
                &[
                    ("fly", &(key(Key::Fly))),
                    ("sprint", &(key(Key::Sprint))),
                    ("crouch", &(key(Key::Crouch))),
                ],
            )
        } else {
            locale.format(
                "debug.survival",
                &[
                    ("heal", &(key(Key::Heal))),
                    ("boards", &(key(Key::Boards))),
                    ("bricks", &(key(Key::Bricks))),
                ],
            )
        };
        let help = locale.format(
            "debug.shortcuts",
            &[
                ("save", &(key(Key::Save))),
                ("bag", &(key(Key::Bag))),
                ("drop", &(key(Key::Throw))),
            ],
        );
        label = format!(
            "{}  /  {}  {}\n{}\n{}\n{}",
            locale.world_title(s.slot, &s.title),
            locale.text(stats.mode_key()),
            if !world.settings.wrap
                && world.settings.radius as f32 - tf.translation.xz().abs().max_element() < 4.
            {
                locale.text("world.barrier")
            } else {
                ""
            },
            status,
            help,
            s.message.render(&locale)
        );

        let chunk = world::chunk_of(tf.translation.floor().as_ivec3());
        label.push_str(&locale.format(
            "debug.position",
            &[
                ("key", &key(Key::Debug)),
                ("fps", &format_args!("{:.0}", perf.fps)),
                (
                    "ms",
                    &format_args!("{:.1}", if perf.fps > 0. { 1000. / perf.fps } else { 0. }),
                ),
                ("peak", &format_args!("{:.1}", perf.worst_ms)),
                ("x", &format_args!("{:.1}", tf.translation.x)),
                ("y", &format_args!("{:.1}", tf.translation.y)),
                ("z", &format_args!("{:.1}", tf.translation.z)),
                ("cx", &chunk.x),
                ("cz", &chunk.y),
                ("stats", &cache.stats(&locale, visible)),
            ],
        ));
    }
    show.set_if_neq(if label.is_empty() {
        Visibility::Hidden
    } else {
        Visibility::Visible
    });
    if text.0 != label {
        text.0 = label;
    }
}
