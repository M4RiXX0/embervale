//! Cooking uses the same pack as quick right-click interactions.
use super::*;
use crate::{
    game::camp::{self, State},
    theme,
};

#[derive(Component, Clone, Copy)]
pub enum Meter {
    Fuel,
    Meal,
}

#[derive(Component)]
pub struct Reading {
    meter: Meter,
    last: Option<(State, u16)>,
}

/// Refresh two bars in-place. Rebuilding the grid every tick would interrupt
/// hover and pointer interactions in the backpack while a meal cooks.
pub fn update_meters(
    menu: Res<Menu>,
    session: Res<Session>,
    locale: Res<Locale>,
    mut bars: Query<(&Meter, &mut Node)>,
    mut labels: Query<(&mut Reading, &mut Text)>,
) {
    let Some((pos, kind)) = menu.fire else { return };
    let h = session.hearths.get(&pos).copied().unwrap_or_default();
    for (meter, mut bar) in &mut bars {
        let amount = match meter {
            Meter::Fuel => h.fuel_fraction(kind),
            Meter::Meal => h.progress(),
        };
        let width = percent(amount * 100.);
        if bar.width != width {
            bar.width = width;
        }
    }
    let snapshot = (h.state(kind), h.seconds());
    for (mut reading, mut label) in &mut labels {
        if reading.last == Some(snapshot) && !locale.is_changed() {
            continue;
        }
        reading.last = Some(snapshot);
        label.0 = match reading.meter {
            Meter::Fuel if h.lit() => format!("{} / {:.0} s", h.seconds(), camp::capacity(kind)),
            Meter::Fuel => locale.text("camp.cold").to_string(),
            Meter::Meal => match snapshot.0 {
                State::Ready(_) => locale.text("camp.ready").to_string(),
                State::Paused => locale.text("camp.waiting").to_string(),
                State::Cooking(n, _) => format!("{n} s"),
                _ => locale.text("camp.empty").to_string(),
            },
        };
    }
}

impl Style<'_> {
    fn fire_meter(
        &self,
        parent: &mut ChildSpawnerCommands,
        title: &str,
        meter: Meter,
        color: Color,
    ) {
        parent
            .spawn(Node {
                width: percent(100),
                ..column(6.)
            })
            .with_children(|q| {
                q.spawn(Node {
                    width: percent(100),
                    justify_content: JustifyContent::SpaceBetween,
                    ..row()
                })
                .with_children(|line| {
                    self.text(line, title, 17., CREAM);
                    line.spawn((
                        Reading { meter, last: None },
                        Text::default(),
                        TextColor(color),
                        TextFont {
                            font: self.font.clone(),
                            font_size: 17.,
                            ..default()
                        },
                    ));
                });
                q.spawn((
                    Node {
                        width: percent(100),
                        height: px(7),
                        ..default()
                    },
                    BackgroundColor(theme::INSET),
                    BorderRadius::MAX,
                ))
                .with_child((
                    meter,
                    Node {
                        width: percent(0.),
                        height: percent(100),
                        ..default()
                    },
                    BackgroundColor(color),
                    BorderRadius::MAX,
                ));
            });
    }

    fn fire_items(&self, p: &mut ChildSpawnerCommands, stats: &Stats, icons: &Icons, fuel: bool) {
        p.spawn(Node {
            width: percent(100),
            align_items: AlignItems::Start,
            ..column(6.)
        })
        .with_children(|group| {
            self.text(
                group,
                self.locale
                    .text(if fuel { "camp.fuel" } else { "camp.meals" }),
                16.,
                theme::MUTED,
            );
            group
                .spawn(Node {
                    width: percent(100),
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: px(5),
                    row_gap: px(4),
                    ..row()
                })
                .with_children(|slots| {
                    let mut found = false;
                    for item in Block::ALL {
                        if !(if fuel {
                            camp::fuel(item).is_some()
                        } else {
                            camp::cookable(item).is_some()
                        }) {
                            continue;
                        }
                        let n = stats.pack.count(item);
                        if n == 0 {
                            continue;
                        }
                        found = true;
                        slots
                            .spawn((
                                cell(false, 49., 48.),
                                Button,
                                Accent(false),
                                Action::Fire(camp::Action::Add(item)),
                            ))
                            .with_children(|slot| {
                                self.sprite(slot, icons, item, 35.);
                                self.badge(slot, n.to_string(), false);
                            });
                    }
                    if !found {
                        self.text(slots, self.locale.text("camp.none"), 16., theme::MUTED);
                    }
                });
        });
    }

    pub(super) fn cooking(
        &self,
        p: &mut ChildSpawnerCommands,
        s: &Session,
        pos: IVec3,
        kind: Block,
        icons: &Icons,
    ) {
        let h = s.hearths.get(&pos).copied().unwrap_or_default();
        let state = h.state(kind);
        let ready = matches!(state, State::Ready(_));
        p.spawn(row()).with_children(|title| {
            self.sprite(title, icons, kind, 48.);
            self.text(title, self.locale.text(kind.name_key()), 24., GOLD);
        });
        self.fire_meter(p, self.locale.text("camp.fuel_left"), Meter::Fuel, GOLD);
        self.fire_meter(
            p,
            self.locale
                .text(h.item().map_or("camp.cooking", Block::name_key)),
            Meter::Meal,
            theme::FOCUS,
        );
        self.fire_items(p, &s.stats, icons, true);
        if h.occupied() {
            self.button(
                p,
                self.locale
                    .text(if ready { "camp.taking" } else { "camp.cancel" }),
                Action::Fire(camp::Action::Take),
                ready,
                430.,
            );
        } else {
            self.fire_items(p, &s.stats, icons, false);
        }
        if kind == Block::Hearth {
            let home = s.navigation.home == Some(pos.to_array());
            self.button(
                p,
                self.locale
                    .text(if home { "camp.clear" } else { "camp.home" }),
                Action::Fire(camp::Action::Home),
                false,
                430.,
            );
        }
    }
}
