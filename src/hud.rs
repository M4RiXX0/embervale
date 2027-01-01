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
#[derive(Component)]
pub struct NoticeLabel;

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
    commands
        .spawn((
            Hud,
            Visibility::Hidden,
            plate(),
            Node {
                position_type: PositionType::Absolute,
                left: px(18),
                top: px(128),
                max_width: percent(46),
                padding: UiRect::axes(px(13), px(9)),
                border: UiRect::all(px(1)),
                ..default()
            },
        ))
        .with_child((
            NoticeLabel,
            Text::default(),
            TextFont {
                font: assets.load("ui/menu/Lato-Bold.ttf"),
                font_size: 16.,
                ..default()
            },
            TextColor(Color::srgb_u8(232, 246, 255)),
        ));
}

// Local to the player. Joining another host must not repeat the welcome.
fn first_entry(root: &std::path::Path) -> bool {
    use std::{fs, io};
    match fs::create_dir_all(root).and_then(|_| fs::File::create_new(root.join("welcome-seen"))) {
        Ok(_) => true,
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => false,
        Err(e) => {
            warn!("Could not remember the welcome notice: {e}");
            true
        }
    }
}

#[test]
fn welcome_once_per_data_directory() {
    let dir = std::env::temp_dir().join(format!("ember-welcome-{}", std::process::id()));
    assert!(first_entry(&dir));
    assert!(!first_entry(&dir));
    std::fs::remove_file(dir.join("welcome-seen")).unwrap();
    std::fs::remove_dir(dir).unwrap();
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
    welcome_checked: bool,
    welcome: f32,
    welcoming: bool,
    visible: bool,
}
#[allow(clippy::too_many_arguments)]
pub fn update_hud(
    locale: Res<i18n::Locale>,
    controls: Res<Controls>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time<Real>>,
    (cache, balance): (Res<ChunkEntities>, Res<crate::performance::Balance>),
    mut perf: Local<Performance>,
    world: Res<World>,
    s: Res<game::Session>,
    menu: Res<crate::menu::Menu>,
    cursor: Single<&bevy::window::CursorOptions>,
    camera: Single<(&Transform, &player::Player)>,
    rendered: Query<&bevy::camera::visibility::VisibleEntities, With<crate::view::Lens>>,
    mut hud: Single<(&mut Visibility, &mut Node), With<Hud>>,
    mut text: Single<&mut Text, With<NoticeLabel>>,
    mut cross: Single<&mut Visibility, CrossFilter>,
) {
    let (show, panel) = &mut *hud;
    let top = px(if s.stats.creative { 128. } else { 166. });
    if panel.top != top {
        panel.top = top;
    }
    let hide = menu.hide_hud || s.menu || (cursor.visible && (s.slot != 0 || !s.stats.creative));
    cross.set_if_neq(
        if hide || cursor.visible || menu.perspective == crate::view::Perspective::Front {
            Visibility::Hidden
        } else {
            Visibility::Visible
        },
    );
    if hide {
        show.set_if_neq(Visibility::Hidden);
        perf.visible = false;
        return;
    }
    let stats = &s.stats;
    let (tf, player) = *camera;
    let visible = rendered.single().ok();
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
    if !perf.welcome_checked && !menu.wait_release && s.message.is_empty() {
        perf.welcome_checked = true;
        let first = if s.slot == 0 {
            std::env::args().any(|a| a == "--welcome-view")
        } else {
            first_entry(crate::paths::data())
        };
        if first {
            perf.welcome = 6.;
        }
    }
    let welcoming = perf.welcome > 0. && s.message.is_empty() && !perf.enabled;
    perf.welcome = (perf.welcome - time.delta_secs()).max(0.);
    let barrier = !world.settings.wrap
        && world.settings.radius as f32 - tf.translation.xz().abs().max_element() < 4.;
    perf.refresh -= time.delta_secs();
    if perf.visible
        && !toggle
        && !locale.is_changed()
        && !controls.is_changed()
        && perf.message == s.message
        && welcoming == perf.welcoming
        && barrier == perf.barrier
        && (!perf.enabled || perf.refresh > 0.)
    {
        return;
    }
    perf.visible = true;
    perf.welcoming = welcoming;
    perf.barrier = barrier;
    perf.message.clone_from(&s.message);
    perf.refresh = 0.1;
    let mut label = s.message.render(&locale);
    if welcoming {
        let movement = [Key::Forward, Key::Left, Key::Back, Key::Right]
            .map(|key| controls.label(key, &locale))
            .join(" ");
        label = locale.format(
            "hud.welcome",
            &[
                ("move", &movement),
                ("jump", &controls.label(Key::Jump, &locale)),
                ("run", &controls.label(Key::Sprint, &locale)),
            ],
        );
    }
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
                (
                    "stats",
                    &format_args!(
                        "{}\n{}",
                        cache.stats(&locale, visible),
                        balance.summary(&locale)
                    ),
                ),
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

pub const GOLD: Color = crate::theme::GOLD;
const NAVY: Color = crate::theme::GLASS;
const EDGE: Color = crate::theme::LINE;
pub fn plate() -> impl Bundle {
    (
        BackgroundColor(NAVY),
        BorderRadius::all(px(8)),
        BorderColor::all(EDGE),
        BoxShadow::new(Color::BLACK.with_alpha(0.34), px(0), px(3), px(2), px(6)),
    )
}
pub fn square(size: f32) -> Node {
    Node {
        width: px(size),
        height: px(size),
        flex_shrink: 0.,
        ..default()
    }
}
#[derive(Component)]
pub struct Protection;
#[allow(clippy::too_many_arguments)]
pub fn armor(
    mut commands: Commands,
    session: Res<game::Session>,
    menu: Res<crate::menu::Menu>,
    cursor: Single<&bevy::window::CursorOptions>,
    icons: Res<crate::menu::Icons>,
    assets: Res<AssetServer>,
    panels: Query<Entity, With<Protection>>,
    mut last: Local<Option<game::Gear>>,
) {
    let stats = &session.stats;
    let gear = stats.gear;
    let active = (!session.menu
        && !menu.hide_hud
        && !cursor.visible
        && !stats.creative
        && gear.protection() > 0)
        .then_some(gear);
    if active == *last {
        return;
    }
    *last = active;
    for id in &panels {
        commands.entity(id).despawn();
    }
    if active.is_none() {
        return;
    }
    commands
        .spawn((
            Protection,
            plate(),
            Node {
                position_type: PositionType::Absolute,
                left: px(18),
                top: px(111),
                width: px(154),
                height: px(36),
                border: UiRect::all(px(1)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: px(4),
                ..default()
            },
        ))
        .with_children(|line| {
            line.spawn((
                ImageNode::new(assets.load("ui/hud/shield.png")),
                square(23.),
            ));
            line.spawn((
                Text::new(format!("{}%", gear.protection())),
                TextFont {
                    font: assets.load("ui/menu/Lato-Bold.ttf"),
                    font_size: 16.,
                    ..default()
                },
                TextColor(GOLD),
            ));
            for i in 0..4 {
                if let Some(b) = gear.equipped(i + 4).or_else(|| gear.equipped(i)) {
                    line.spawn((ImageNode::new(icons.0[b as usize].clone()), square(21.)));
                }
            }
        });
}
