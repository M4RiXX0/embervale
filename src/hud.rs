//! Crosshair, temporary notices and F3 diagnostics. Survival bars live in vitals.
use crate::{
    ChunkEntities, Controls, Key, game, i18n, player,
    world::{self, Block, World},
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
    setup_item(&mut commands, &assets);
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
    swimming: bool,
    drinking: bool,
    shortage: Option<&'static str>,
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
    let swimming = player.swimming(&world, tf.translation);
    let drinking =
        !stats.creative && stats.needs.hydration < game::Needs::FULL && world.can_drink(tf);
    let shortage = if stats.creative {
        None
    } else if stats.needs.hydration < f64::from(game::Needs::LOW)
        && stats.needs.hydration <= stats.needs.satiety
    {
        Some("water.low")
    } else if stats.needs.satiety < f64::from(game::Needs::LOW) {
        Some("food.low")
    } else {
        None
    };
    let barrier = !world.settings.wrap
        && world.settings.radius as f32 - tf.translation.xz().abs().max_element() < 4.;
    perf.refresh -= time.delta_secs();
    if perf.visible
        && !toggle
        && !locale.is_changed()
        && !controls.is_changed()
        && perf.message == s.message
        && drinking == perf.drinking
        && shortage == perf.shortage
        && swimming == perf.swimming
        && barrier == perf.barrier
        && (!perf.enabled || perf.refresh > 0.)
    {
        return;
    }
    perf.visible = true;
    perf.drinking = drinking;
    perf.shortage = shortage;
    perf.swimming = swimming;
    perf.barrier = barrier;
    perf.message.clone_from(&s.message);
    perf.refresh = 0.1;
    let mut label = s.message.render(&locale);
    if swimming && label.is_empty() {
        label = locale.format(
            "biome.swim",
            &[
                ("up", &controls.label(Key::Jump, &locale)),
                ("down", &controls.label(Key::Crouch, &locale)),
                ("sprint", &controls.label(Key::Sprint, &locale)),
            ],
        );
    }
    if drinking || shortage.is_some() {
        if !label.is_empty() {
            label.push('\n');
        }
        let key = if drinking {
            "water.hint"
        } else {
            shortage.unwrap()
        };
        label.push_str(&locale.format(key, &[("drink", &controls.label(Key::Drink, &locale))]));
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

#[derive(Component)]
pub struct ItemNotice;
#[derive(Component)]
pub struct ItemPlate;
#[derive(Default)]
pub struct NoticeTime {
    item: Option<(usize, world::Block, bool)>,
    remaining: f32,
    durability: Option<u8>,
}
impl NoticeTime {
    fn tick(&mut self, next: Option<(usize, world::Block, bool)>, dt: f32) -> f32 {
        if self.item != next {
            self.item = next;
            self.remaining = if next.is_some() { 2.2 } else { 0. };
        } else {
            self.remaining = (self.remaining - dt).max(0.);
        }
        (self.remaining / 0.4).min(1.)
    }
}
fn setup_item(commands: &mut Commands, assets: &AssetServer) {
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            bottom: px(96),
            width: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|parent| {
            parent
                .spawn((
                    ItemPlate,
                    Visibility::Hidden,
                    Node {
                        border: UiRect::all(px(1)),
                        padding: UiRect::axes(px(13), px(6)),
                        align_items: AlignItems::Center,
                        column_gap: px(9),
                        ..default()
                    },
                    BorderRadius::all(px(8)),
                    BorderColor::all(EDGE),
                    BackgroundColor(NAVY),
                ))
                .with_children(|p| {
                    p.spawn((ItemNotice, ImageNode::default(), square(26.)));
                    p.spawn((
                        ItemNotice,
                        Text::default(),
                        TextFont {
                            font: assets.load("ui/menu/Lato-Bold.ttf"),
                            font_size: 17.,
                            ..default()
                        },
                        TextColor(GOLD),
                    ));
                });
        });
}
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn held_item(
    session: Res<game::Session>,
    menu: Res<crate::menu::Menu>,
    time: Res<Time<Real>>,
    cursor: Single<&bevy::window::CursorOptions>,
    locale: Res<i18n::Locale>,
    icons: Res<crate::menu::Icons>,
    mut timer: Local<NoticeTime>,
    mut panel: Single<(&mut Visibility, &mut BackgroundColor, &mut BorderColor), With<ItemPlate>>,
    mut icon: Single<&mut ImageNode, With<ItemNotice>>,
    mut label: Single<(&mut Text, &mut TextColor), With<ItemNotice>>,
) {
    let s = &session.stats;
    // Hide the notice with the HUD without treating F1 or a menu as a new selection.
    if !session.menu && (menu.hide_hud || (cursor.visible && (session.slot != 0 || !s.creative))) {
        panel.0.set_if_neq(Visibility::Hidden);
        timer.remaining = (timer.remaining - time.delta_secs()).max(0.);
        return;
    }
    let next = (!session.menu)
        .then(|| s.pack.get(s.selected))
        .flatten()
        .map(|stack| {
            (
                s.selected,
                stack.block,
                stack.condition.is_some_and(|c| c.basic),
            )
        });
    let changed = timer.item != next;
    if !changed && timer.remaining == 0. {
        return;
    }
    let alpha = timer.tick(next, time.delta_secs());
    let (vis, bg, border) = &mut *panel;
    if alpha == 0. {
        vis.set_if_neq(Visibility::Hidden);
        return;
    }
    let Some((_, b, basic)) = next else {
        return;
    };
    let (text, color) = &mut *label;
    let durability = s.held().map(|(_, c)| c.left);
    if changed
        || **vis == Visibility::Hidden
        || locale.is_changed()
        || timer.durability != durability
    {
        timer.durability = durability;
        icon.image = icons.item(b, basic);
        text.0 = if let Some((i, c)) = s.held() {
            let attack = s.attack(Some((i, c.basic)));
            let summary = locale.attack_summary(attack);
            format!(
                "{}   ·   {summary}   ·   {} / {}",
                locale.text(&game::tool(i).key),
                c.left,
                c.max()
            )
        } else {
            let hint = if s.creative {
                None
            } else if b.food() {
                Some("biome.eat")
            } else if b == Block::Waterskin {
                Some("camp.fill")
            } else if b == Block::FullWaterskin {
                Some("camp.sip")
            } else if game::camp::cookable(b).is_some() {
                Some("camp.cook")
            } else {
                None
            };
            let name = locale.text(b.name_key());
            hint.map_or_else(
                || name.to_owned(),
                |key| format!("{name}  ·  {}", locale.text(key)),
            )
        };
    }
    vis.set_if_neq(Visibility::Inherited);
    bg.set_if_neq(BackgroundColor(NAVY.with_alpha(0.94 * alpha)));
    border.set_if_neq(BorderColor::all(EDGE.with_alpha(0.82 * alpha)));
    color.set_if_neq(TextColor(GOLD.with_alpha(alpha)));
    if icon.color.alpha() != alpha {
        icon.color.set_alpha(alpha);
    }
}
#[test]
fn item_notice_fades_and_ignores_stack_updates() {
    let mut timer = NoticeTime::default();
    let item = Some((0, world::Block::Stone, false));
    assert_eq!(timer.tick(item, 0.), 1.);
    assert!((timer.tick(item, 2.) - 0.5).abs() < 0.001);
    assert_eq!(timer.tick(item, 0.3), 0.);
    assert_eq!(timer.tick(item, 1.), 0.);
    assert_eq!(timer.tick(Some((1, world::Block::Stone, false)), 0.), 1.);
    assert_eq!(timer.tick(None, 0.), 0.);
}
