use super::*;
use crate::game::Discipline;

impl Style<'_> {
    pub(super) fn training_panel(&self, p: &mut ChildSpawnerCommands, s: &Stats) {
        let mint = Color::srgb_u8(115, 228, 192);
        let blue = Color::srgb_u8(149, 197, 228);
        let points = s.available();
        let (earned, required) = s.xp_progress();
        let label = |k| self.locale.text(k);
        self.text(
            p,
            format!(
                "{} {}   ·   {earned} / {required} XP   ·   {}: {}",
                label("hud.level"),
                s.level(),
                label("rpg.points"),
                points
            ),
            18.,
            GOLD,
        );
        p.spawn((
            Node {
                width: px(380),
                height: px(5),
                ..default()
            },
            BackgroundColor(paint(false, false)),
            BorderRadius::MAX,
        ))
        .with_child((
            Node {
                width: percent(100. * earned as f32 / required as f32),
                height: percent(100),
                ..default()
            },
            BackgroundColor(GOLD),
            BorderRadius::MAX,
        ));
        p.spawn(column(5.)).with_children(|grid| {
            let keys = ["str", "dex", "vit", "end", "int", "spi"];
            for branch in 0..3 {
                let tint = [
                    Color::srgb_u8(255, 168, 122),
                    mint,
                    Color::srgb_u8(177, 163, 255),
                ][branch];
                grid.spawn(row()).with_children(|pair| {
                    for i in [branch * 2, branch * 2 + 1] {
                        let key = keys[i];
                        let value = s.attribute(i);
                        let enabled = points > 0 && value < 20;
                        let mut card = pair.spawn((
                            Node {
                                width: px(185),
                                height: px(51),
                                border: UiRect::left(px(3)),
                                padding: UiRect::horizontal(px(6)),
                                justify_content: JustifyContent::Center,
                                ..column(2.)
                            },
                            BackgroundColor(paint(false, false)),
                            BorderColor::all(tint),
                            BorderRadius::all(px(6)),
                        ));
                        if enabled {
                            card.insert((Button, Action::Invest(i), Accent(false)));
                        }
                        card.with_children(|r| {
                            r.spawn(Node {
                                width: percent(100),
                                justify_content: JustifyContent::SpaceBetween,
                                ..row()
                            })
                            .with_children(|top| {
                                self.text(top, self.locale.text(&format!("rpg.{key}")), 16., tint);
                                top.spawn(Node {
                                    column_gap: px(4),
                                    ..row()
                                })
                                .with_children(|amount| {
                                    self.text(amount, value.to_string(), 17., GOLD);
                                    if enabled {
                                        self.image(amount, "increase", 16., 16.);
                                    }
                                });
                            });
                            self.text(r, self.locale.text(&format!("rpg.{key}_hint")), 12., blue);
                        });
                    }
                });
            }
        });
        p.spawn(Node {
            column_gap: px(4),
            ..row()
        })
        .with_children(|spells| {
            for spell in crate::magic::Spell::ALL {
                let known = spell.unlocked(s);
                spells
                    .spawn((
                        Node {
                            width: px(92),
                            height: px(67),
                            border: UiRect::all(px(1)),
                            justify_content: JustifyContent::Center,
                            ..column(1.)
                        },
                        BackgroundColor(paint(known, false)),
                        edge(known, false),
                        BorderRadius::all(px(7)),
                    ))
                    .with_children(|card| {
                        card.spawn((
                            ImageNode::new(
                                self.assets
                                    .load(format!("ui/hud/sigil{}.png", spell as usize)),
                            ),
                            Node {
                                width: px(25),
                                height: px(25),
                                ..default()
                            },
                        ));
                        self.text(
                            card,
                            label(spell.key()),
                            14.,
                            if known { mint } else { CREAM },
                        );
                        self.text(
                            card,
                            spell.requirements(),
                            12.,
                            if known { mint } else { GOLD },
                        );
                    });
            }
        });
        p.spawn(row()).with_children(|r| {
            for (d, key) in [
                (Discipline::Craft, "rpg.craft"),
                (Discipline::Farm, "rpg.farm"),
                (Discipline::Combat, "rpg.combat"),
            ] {
                r.spawn(column(4.)).with_children(|c| {
                    self.text(c, format!("{}  {}", label(key), s.rank(d)), 15., mint);
                    let n = s.training.practice[d as usize];
                    let fill = if n >= 50 { 100. } else { (n % 5) as f32 * 20. };
                    c.spawn((
                        Node {
                            width: px(118),
                            height: px(4),
                            ..default()
                        },
                        BackgroundColor(crate::theme::INSET),
                    ))
                    .with_child((
                        Node {
                            width: percent(fill),
                            height: percent(100),
                            ..default()
                        },
                        BackgroundColor(mint),
                    ));
                });
            }
        });
        let keys = ["rpg.runner", "rpg.healer", "rpg.fighter"];
        let hints = ["rpg.runner_hint", "rpg.healer_hint", "rpg.fighter_hint"];
        if s.level() >= 3 {
            p.spawn(row()).with_children(|r| {
                for (i, key) in keys.iter().enumerate() {
                    self.button(
                        r,
                        label(key),
                        Action::Talent(i as u8),
                        s.training.talent == Some(i as u8),
                        120.,
                    );
                }
            });
            self.text(
                p,
                label(
                    s.training
                        .talent
                        .map_or("rpg.talents", |t| hints[t as usize]),
                ),
                15.,
                GOLD,
            );
        } else {
            self.text(p, label("rpg.locked"), 16., GOLD);
        }
    }
}
