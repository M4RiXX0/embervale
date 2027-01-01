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

#[derive(Component)]
pub struct Pointer;

const CENTER: f32 = 160.;

fn pointer_pos(offset: Vec2) -> Vec2 {
    // The dot follows the direction of the mouse on the rim of the central disk.
    Vec2::splat(CENTER - 5.) + offset.normalize_or_zero() * 58.
}

pub fn move_pointer(w: Res<Wheel>, mut pointer: Query<&mut Node, With<Pointer>>) {
    if !w.open || !w.is_changed() {
        return;
    }
    let pos = pointer_pos(w.offset);
    for mut node in &mut pointer {
        if node.left != px(pos.x) || node.top != px(pos.y) {
            node.left = px(pos.x);
            node.top = px(pos.y);
        }
    }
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
    legacy: bool,
}

fn sigil(assets: &AssetServer, spell: Spell, bright: bool) -> ImageNode {
    let mut image = ImageNode::new(assets.load(format!("ui/hud/sigil{}.png", spell as usize)));
    if !bright {
        image.color = Color::srgba(0.65, 0.7, 0.78, 0.55);
    }
    image
}

fn disk(center: Vec2, diameter: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(center.x - diameter / 2.),
        top: px(center.y - diameter / 2.),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border: UiRect::all(px(2)),
        ..crate::hud::square(diameter)
    }
}

fn wheel(
    commands: &mut Commands,
    assets: &AssetServer,
    locale: &crate::i18n::Locale,
    v: Status,
    offset: Vec2,
) {
    use crate::{theme, vitals::text};
    let font = assets.load("ui/menu/Lato-Bold.ttf");
    let spell = v.hover.unwrap_or(v.spell);
    let known = v.known[spell as usize];
    let color = if known { spell.color() } else { theme::MUTED };
    let center = Vec2::splat(CENTER);
    commands
        .spawn((
            Dial,
            GlobalZIndex(90),
            Node {
                position_type: PositionType::Absolute,
                left: px(18),
                bottom: px(92),
                ..crate::hud::square(CENTER * 2.)
            },
            BorderRadius::MAX,
            BackgroundColor(theme::GLASS),
            BoxShadow::new(Color::BLACK.with_alpha(0.42), px(0), px(4), px(3), px(16)),
        ))
        .with_children(|p| {
            p.spawn((
                disk(center, 218.),
                BorderRadius::MAX,
                BorderColor::all(theme::LINE),
            ));
            p.spawn((
                disk(center, 120.),
                BorderRadius::MAX,
                BorderColor::all(color.with_alpha(0.65)),
                BackgroundColor(theme::INSET),
                BoxShadow::new(color.with_alpha(0.2), px(0), px(0), px(0), px(16)),
            ))
            .with_children(|core| {
                text(core, &font, locale.text(spell.key()), 20., color);
                if known {
                    text(
                        core,
                        &font,
                        format!("{} MP", spell.cost()),
                        16.,
                        if v.ready { theme::CREAM } else { theme::DANGER },
                    );
                    let seconds = if v.remaining == 0 {
                        spell.cooldown()
                    } else {
                        v.remaining as f32 * 0.1
                    };
                    text(
                        core,
                        &font,
                        format!("{} s", locale.decimal(seconds, 1)),
                        14.,
                        theme::MUTED,
                    );
                } else {
                    text(
                        core,
                        &font,
                        format!("{} {}", locale.text("hud.level"), spell.level()),
                        14.,
                        theme::CREAM,
                    );
                    text(core, &font, spell.requirements(), 13., theme::MUTED);
                }
            });
            for (a, dir) in Spell::ALL
                .into_iter()
                .zip([Vec2::NEG_Y, Vec2::X, Vec2::Y, Vec2::NEG_X])
            {
                let bright = v.known[a as usize];
                let selected = spell == a;
                let tint = if bright { a.color() } else { theme::MUTED };
                p.spawn((
                    disk(center + dir * 110., 92.),
                    BorderRadius::MAX,
                    BackgroundColor(if selected { theme::STEEL } else { theme::PANEL }),
                    BorderColor::all(if selected { tint } else { theme::LINE }),
                    BoxShadow::new(
                        if selected {
                            tint.with_alpha(0.44)
                        } else {
                            Color::NONE
                        },
                        px(0),
                        px(0),
                        px(1),
                        px(12),
                    ),
                ))
                .with_children(|slot| {
                    slot.spawn((sigil(assets, a, bright), crate::hud::square(38.)));
                    text(
                        slot,
                        &font,
                        locale.text(a.key()),
                        15.,
                        if selected || !bright {
                            tint
                        } else {
                            theme::CREAM
                        },
                    );
                });
            }
            if v.hover.is_some() {
                let pos = pointer_pos(offset);
                p.spawn((
                    Pointer,
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(pos.x),
                        top: px(pos.y),
                        ..crate::hud::square(10.)
                    },
                    BackgroundColor(color),
                    BorderRadius::MAX,
                    BoxShadow::new(color.with_alpha(0.65), px(0), px(0), px(1), px(6)),
                ));
            }
            p.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(2. * CENTER + 6.),
                    width: percent(100),
                    padding: UiRect::axes(px(10), px(8)),
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(px(1)),
                    ..default()
                },
                crate::hud::plate(),
            ))
            .with_child((
                Text::new(locale.text(&format!("{}_hint", spell.key()))),
                TextFont {
                    font,
                    font_size: 15.,
                    ..default()
                },
                TextLayout::new_with_justify(Justify::Center),
                TextColor(theme::CREAM),
            ));
        });
}

#[allow(clippy::too_many_arguments)]
pub fn hud(
    menu: Res<crate::menu::Menu>,
    mut commands: Commands,
    s: Res<Session>,
    cursor: Single<&CursorOptions>,
    w: Res<Wheel>,
    assets: Res<AssetServer>,
    locale: Res<crate::i18n::Locale>,
    mut cache: Local<Option<Status>>,
    roots: Query<Entity, With<Dial>>,
) {
    use crate::{theme, vitals};
    let m = &s.encounter.magic;
    let hover = w.open.then(|| w.hovered()).flatten();
    let shown = hover.unwrap_or(s.stats.spell);
    let state = (!menu.hide_hud && !s.menu && !s.stats.creative && (!cursor.visible || w.preview))
        .then(|| Status {
            spell: s.stats.spell,
            hover,
            open: w.open,
            known: Spell::ALL.map(|a| a.unlocked(&s.stats)),
            ready: s.stats.mana.0 >= shown.cost() as f32,
            remaining: (m.cooldowns[shown as usize] * 10.).ceil() as u32,
            light: m.light.ceil() as u32,
            ward: m.ward.ceil() as u32,
            legacy: s.stats.legacy_terrain,
        });
    if *cache == state && !locale.is_changed() {
        return;
    }
    *cache = state;
    for id in &roots {
        commands.entity(id).despawn();
    }
    let Some(v) = state else { return };
    let font = assets.load("ui/menu/Lato-Bold.ttf");
    if v.open {
        wheel(&mut commands, &assets, &locale, v, w.offset);
    }
    let known = v.known[shown as usize];
    let (label, amount, color) = if !known {
        ("—".to_owned(), 0., theme::MUTED)
    } else if v.remaining > 0 {
        let seconds = v.remaining as f32 * 0.1;
        (
            format!("{} s", locale.decimal(seconds, 1)),
            1. - seconds / shown.cooldown(),
            shown.color(),
        )
    } else {
        (
            format!("{} MP", shown.cost()),
            1.,
            if v.ready {
                shown.color()
            } else {
                theme::DANGER
            },
        )
    };
    commands
        .spawn((
            Dial,
            Node {
                position_type: PositionType::Absolute,
                left: px(if v.legacy {
                    18.
                } else {
                    18. + vitals::ORB_STEP * 2.
                }),
                bottom: px(16),
                ..default()
            },
        ))
        .with_children(|slot| {
            vitals::orb(
                slot,
                &font,
                sigil(&assets, shown, known && v.ready && v.remaining == 0),
                &label,
                amount,
                color,
            );
        });
    let mut bottom = 16.;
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
                    height: px(40),
                    column_gap: px(8),
                    align_items: AlignItems::Center,
                    padding: UiRect::horizontal(px(10)),
                    border: UiRect::all(px(1)),
                    ..default()
                },
                crate::hud::plate(),
            ))
            .with_children(|row| {
                row.spawn((sigil(&assets, spell, true), crate::hud::square(27.)));
                vitals::text(row, &font, locale.text(spell.key()), 15., theme::CREAM);
                vitals::text(row, &font, format!("{seconds} s"), 15., spell.color());
            });
        bottom += 45.;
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
