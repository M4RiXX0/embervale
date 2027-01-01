use super::{Session, Spell};
use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*, window::CursorOptions};

#[derive(Resource, Default)]
pub struct Wheel {
    preview: bool,
    open: bool,
    released: bool,
    offset: Vec2,
    selection: Option<Spell>,
}
impl Wheel {
    pub fn new(preview: bool) -> Self {
        Self {
            preview,
            ..default()
        }
    }
    fn hovered(&self) -> Option<Spell> {
        self.selection
    }

    fn update_selection(&mut self) {
        let p = self.offset;
        if p.length_squared() < 72. * 72. {
            self.selection = None;
            return;
        }
        let horizontal = p.x.abs() > p.y.abs();
        let current_horizontal = self
            .selection
            .is_some_and(|spell| matches!(spell, Spell::Lantern | Spell::Heal));
        let switch_axis = self.selection.is_some()
            && horizontal != current_horizontal
            && if horizontal {
                p.x.abs() > p.y.abs() * 1.12
            } else {
                p.y.abs() > p.x.abs() * 1.12
            };
        if self.selection.is_none() || switch_axis {
            self.selection = Some(if horizontal {
                if p.x > 0. {
                    Spell::Lantern
                } else {
                    Spell::Heal
                }
            } else if p.y > 0. {
                Spell::Ward
            } else {
                Spell::Spark
            });
        } else if current_horizontal {
            if p.x > 0. {
                self.selection = Some(Spell::Lantern);
            } else if p.x < 0. {
                self.selection = Some(Spell::Heal);
            }
        } else if p.y > 0. {
            self.selection = Some(Spell::Ward);
        } else if p.y < 0. {
            self.selection = Some(Spell::Spark);
        }
    }
    fn update(
        &mut self,
        pressed: bool,
        held: bool,
        delta: Vec2,
        stats: &crate::game::Stats,
    ) -> Option<Spell> {
        self.released = false;
        if pressed {
            self.open = true;
            self.offset = Vec2::ZERO;
            self.selection = None;
        }
        if !self.open {
            return None;
        }
        self.offset = (self.offset + delta).clamp_length_max(169.);
        self.update_selection();
        if held {
            return None;
        }
        self.open = false;
        self.released = true;
        self.hovered().filter(|spell| spell.unlocked(stats))
    }
}
pub fn free_input(w: &Wheel) -> bool {
    !w.open && !w.released
}
pub fn select(
    mut menu: ResMut<crate::menu::Menu>,
    mut w: ResMut<Wheel>,
    session: Res<Session>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    window: Single<(&Window, &CursorOptions)>,
    scale: Res<UiScale>,
) {
    let (window, cursor) = *window;
    if !session.menu
        && !session.stats.creative
        && !session.stats.spell.unlocked(&session.stats)
        && let Some(spell) = Spell::ALL.into_iter().find(|a| a.unlocked(&session.stats))
    {
        menu.requests
            .push(crate::game::inventory::Order::Prepare(spell));
    }
    if menu.hide_hud {
        w.open = false;
        w.released = false;
        return;
    }
    if w.preview {
        if std::env::args().any(|arg| arg == "--wheel-motion") {
            w.offset = if w.open {
                Vec2::new(-w.offset.y, w.offset.x)
            } else {
                Vec2::new(115., -34.)
            };
            w.open = true;
            w.update_selection();
            return;
        }
        w.open = true;
        w.offset = Vec2::new(115., -34.);
        w.update_selection();
        return;
    }
    if session.menu || session.stats.creative || cursor.visible || !window.focused {
        w.open = false;
        w.released = false;
        return;
    }
    let button = MouseButton::Middle;
    if let Some(spell) = w.update(
        mouse.just_pressed(button),
        mouse.pressed(button),
        motion.delta / scale.0,
        &session.stats,
    ) {
        menu.requests
            .push(crate::game::inventory::Order::Prepare(spell));
    }
}

#[derive(Component)]
pub struct Dial;

// Kept as a system hook; spell highlighting is now driven directly by motion sectors.
pub fn move_pointer() {}
#[derive(Component)]
pub struct Frames([Handle<Image>; 5]);
#[derive(Component, Clone, Copy)]
pub enum Detail {
    Name,
    Info,
    Hint,
}

#[derive(Default, PartialEq, Clone, Copy)]
pub struct Status {
    spell: Spell,
    hover: Option<Spell>,
    open: bool,
    known: [bool; 4],
    ready: bool,
    remaining: u32,
    light: u32,
    ward: u32,
}
const GOLD: Color = crate::theme::GOLD;
const SILVER: Color = Color::srgb_u8(174, 226, 255);
fn rect(x: f32, y: f32, w: f32, h: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(x),
        top: px(y),
        width: px(w),
        height: px(h),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    }
}
fn label(
    p: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    node: Node,
    text: impl Into<String>,
    size: f32,
    color: Color,
) {
    labelled(p, assets, node, text, size, color, ());
}
fn labelled(
    p: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    node: Node,
    text: impl Into<String>,
    size: f32,
    color: Color,
    tag: impl Bundle,
) {
    p.spawn(node).with_child((
        tag,
        Text::new(text),
        TextFont {
            font: assets.load("ui/menu/Lato-Bold.ttf"),
            font_size: size,
            ..default()
        },
        TextColor(color),
        TextShadow {
            offset: Vec2::ONE,
            color: Color::BLACK,
        },
    ));
}
fn icon(
    p: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    spell: Spell,
    node: Node,
    bright: bool,
) {
    let mut image = ImageNode::new(assets.load(format!("ui/hud/sigil{}.png", spell as usize)));
    if !bright {
        image.color = Color::srgba(0.6, 0.65, 0.72, 0.45);
    }
    p.spawn((image, node));
}
#[allow(clippy::too_many_arguments)]
pub fn hud(
    menu: Res<crate::menu::Menu>,
    mut commands: Commands,
    s: Res<Session>,
    cursor: Single<&CursorOptions>,
    w: Res<Wheel>,
    ui: (
        Res<AssetServer>,
        Res<crate::Controls>,
        Res<crate::i18n::Locale>,
    ),
    mut cache: Local<Option<Status>>,
    roots: Query<Entity, With<Dial>>,
    mut frames: Query<(&Frames, &mut ImageNode)>,
    mut details: Query<(&Detail, &mut Text)>,
) {
    let (assets, controls, locale) = ui;
    let m = &s.encounter.magic;
    let spell = s.stats.spell;
    let hover = w.open.then(|| w.hovered()).flatten();
    let shown = hover.unwrap_or(spell);
    let state = (!menu.hide_hud
        && !s.menu
        && !s.stats.creative
        && (w.open || spell.unlocked(&s.stats))
        && (!cursor.visible || w.preview))
        .then_some(Status {
            spell,
            hover,
            open: w.open,
            known: Spell::ALL.map(|a| a.unlocked(&s.stats)),
            ready: s.stats.mana.0 >= shown.cost() as f32,
            remaining: (m.cooldowns[shown as usize] * 10.).ceil() as u32,
            light: m.light.ceil() as u32,
            ward: m.ward.ceil() as u32,
        });
    if *cache == state && !locale.is_changed() && !controls.is_changed() {
        return;
    }
    let frame = hover.map_or(0, |spell| spell as usize + 1);
    let info = |v: Status| {
        if !v.known[shown as usize] {
            shown.requirements()
        } else if v.remaining > 0 {
            format!("{:.1} s", v.remaining as f32 / 10.)
        } else {
            format!("{} MP  ·  {} s", shown.cost(), shown.cooldown())
        }
    };
    if let (Some(old), Some(v)) = (*cache, state)
        && old.open
        && v.open
        && old.known == v.known
        && old.spell == v.spell
        && !locale.is_changed()
        && !controls.is_changed()
        && let Ok((frames, mut image)) = frames.single_mut()
    {
        if old.hover != v.hover {
            image.image = frames.0[frame].clone();
        }
        for (detail, mut text) in &mut details {
            let value = match detail {
                Detail::Name => locale.text(shown.key()).to_string(),
                Detail::Info => info(v),
                Detail::Hint => locale.text(&format!("{}_hint", shown.key())).to_string(),
            };
            if text.0 != value {
                text.0 = value;
            }
        }
        *cache = state;
        return;
    }
    *cache = state;
    for id in &roots {
        commands.entity(id).despawn();
    }
    let Some(v) = state else { return };
    let timer = format!("{:.1} s", v.remaining as f32 / 10.);
    let font = &*assets;
    if v.open {
        commands
            .spawn((
                Dial,
                GlobalZIndex(90),
                Node {
                    width: percent(100),
                    height: percent(100),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(crate::theme::SCRIM),
            ))
            .with_children(|p| {
                let frames = Frames(std::array::from_fn(|i| {
                    assets.load(format!("ui/hud/wheel{i}.png"))
                }));
                p.spawn((
                    ImageNode::new(frames.0[frame].clone()),
                    frames,
                    Node {
                        width: px(380),
                        height: px(380),
                        ..default()
                    },
                ))
                .with_children(|p| {
                    for (i, (x, y)) in [(190., 65.), (315., 190.), (190., 315.), (65., 190.)]
                        .into_iter()
                        .enumerate()
                    {
                        let a = Spell::ALL[i];
                        let known = v.known[i];
                        icon(p, font, a, rect(x - 21., y - 38., 42., 42.), known);
                        label(
                            p,
                            font,
                            rect(x - 57., y + 4., 114., 20.),
                            locale.text(a.key()),
                            16.,
                            if known && a == v.spell {
                                GOLD
                            } else {
                                Color::WHITE
                            },
                        );
                        let cost = if known {
                            format!("{} MP", a.cost())
                        } else {
                            a.requirements()
                        };
                        label(
                            p,
                            font,
                            rect(x - 54., y + 24., 108., 18.),
                            cost,
                            13.,
                            SILVER,
                        );
                    }
                    let info = info(v);
                    labelled(
                        p,
                        font,
                        rect(124., 159., 132., 32.),
                        locale.text(shown.key()),
                        20.,
                        GOLD,
                        Detail::Name,
                    );
                    labelled(
                        p,
                        font,
                        rect(126., 192., 128., 26.),
                        info,
                        14.,
                        SILVER,
                        Detail::Info,
                    );
                    for mut panel in [rect(46., -43., 288., 39.), rect(-90., 384., 560., 60.)] {
                        panel.border = UiRect::all(px(1));
                        p.spawn((panel, crate::hud::plate()));
                    }
                    label(
                        p,
                        font,
                        rect(-75., -38., 530., 32.),
                        locale.text("magic.title"),
                        23.,
                        GOLD,
                    );
                    labelled(
                        p,
                        font,
                        rect(-90., 386., 560., 25.),
                        locale.text(&format!("{}_hint", shown.key())),
                        17.,
                        Color::WHITE,
                        Detail::Hint,
                    );
                    label(
                        p,
                        font,
                        rect(-90., 414., 560., 24.),
                        locale.text("magic.choose"),
                        15.,
                        GOLD,
                    );
                });
            });
        return;
    }
    // Keep the selected-spell badge in the lower-left HUD area, clear of the minimap.
    let mut badge = rect(18., 0., 76., 76.);
    badge.top = Val::Auto;
    badge.bottom = px(76.);
    commands
        .spawn((
            Dial,
            badge,
            ImageNode::new(assets.load("ui/hud/medallion.png")),
        ))
        .with_children(|p| {
            icon(
                p,
                font,
                spell,
                rect(16., 10., 44., 44.),
                v.ready && v.remaining == 0,
            );
            if v.remaining > 0 {
                label(p, font, rect(0., 18., 76., 24.), timer, 19., Color::WHITE);
            }
            let key = controls.label(crate::Key::Heal, &locale);
            let width = (key.len() as f32 * 9. + 16.).max(32.);
            let mut tab = rect(38. - width / 2., 55., width, 22.);
            tab.border = UiRect::all(px(1));
            p.spawn((
                tab,
                BorderRadius::all(px(8)),
                BackgroundColor(crate::theme::PANEL),
                BorderColor::all(GOLD),
            ))
            .with_children(|q| label(q, font, rect(0., 0., width - 2., 20.), key, 15., GOLD));
        });
    let mut bottom = 106.;
    for (spell, seconds) in [(Spell::Lantern, v.light), (Spell::Ward, v.ward)] {
        if seconds == 0 {
            continue;
        }
        commands
            .spawn((
                Dial,
                Node {
                    position_type: PositionType::Absolute,
                    right: px(18),
                    bottom: px(bottom),
                    width: px(158),
                    height: px(44),
                    border: UiRect::all(px(1)),
                    ..default()
                },
                crate::hud::plate(),
            ))
            .with_children(|p| {
                icon(p, font, spell, rect(7., 5., 32., 32.), true);
                label(
                    p,
                    font,
                    rect(40., 2., 108., 19.),
                    locale.text(spell.key()),
                    15.,
                    crate::theme::CREAM,
                );
                label(
                    p,
                    font,
                    rect(40., 21., 108., 18.),
                    format!("{seconds} s"),
                    14.,
                    GOLD,
                );
            });
        bottom += 48.;
    }
}

#[test]
fn release_selects_only_unlocked_sectors() {
    let mut stats = crate::game::Stats {
        xp: 225,
        ..default()
    };
    stats.training.attributes = [0, 0, 0, 0, 2, 2];
    let mut w = Wheel::default();
    assert_eq!(w.update(true, true, Vec2::X * 128., &stats), None);
    assert_eq!(w.hovered(), Some(Spell::Lantern));
    assert_eq!(w.update(false, false, Vec2::NEG_X * 128., &stats), None);
    for (delta, expected) in [
        (Vec2::NEG_Y, Some(Spell::Spark)),
        (Vec2::X, Some(Spell::Lantern)),
        (Vec2::Y, Some(Spell::Ward)),
        (Vec2::NEG_X, Some(Spell::Heal)),
        (Vec2::ZERO, None),
    ] {
        assert_eq!(w.update(true, true, delta * 125., &stats), None);
        assert_eq!(w.update(false, false, Vec2::ZERO, &stats), expected);
    }
    stats.training.attributes[5] = 0;
    assert_eq!(w.update(true, false, Vec2::NEG_X * 145., &stats), None);
}
