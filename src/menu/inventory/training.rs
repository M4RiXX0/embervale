use super::*;
use crate::game::Discipline;

impl Style<'_> {
    pub(super) fn training_panel(&self, p: &mut ChildSpawnerCommands, s: &Stats) {
        let mint = Color::srgb_u8(115, 228, 192);
        let blue = Color::srgb_u8(149, 197, 228);
        let points = s.available();
        let label = |k| self.locale.text(k);
        self.text(
            p,
            format!(
                "{} {}   ·   {} / 100 XP   ·   {}: {}",
                label("hud.level"),
                s.level(),
                s.xp % 100,
                label("rpg.points"),
                points
            ),
            18.,
            GOLD,
        );
        p.spawn(column(4.)).with_children(|grid| {
            for (i, key) in ["str", "dex", "vit", "end", "int", "spi"]
                .iter()
                .enumerate()
            {
                let value = s.attribute(i);
                let enabled = points > 0 && value < 20;
                let mut line = grid.spawn((
                    Node {
                        width: px(380),
                        height: px(32),
                        padding: UiRect::horizontal(px(10)),
                        justify_content: JustifyContent::SpaceBetween,
                        ..row()
                    },
                    BackgroundColor(paint(false, false)),
                    BorderRadius::all(px(5)),
                ));
                if enabled {
                    line.insert((Button, Action::Invest(i), Accent(true), edge(true, false)));
                }
                line.with_children(|r| {
                    self.text(r, self.locale.text(&format!("rpg.{key}")), 16., CREAM);
                    self.text(r, self.locale.text(&format!("rpg.{key}_hint")), 14., blue);
                    self.text(
                        r,
                        format!("{value}  {}", if enabled { "+" } else { "·" }),
                        17.,
                        if enabled { GOLD } else { mint },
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
                        BackgroundColor(Color::srgb_u8(36, 64, 78)),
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
                        .map_or("rpg.choose", |t| hints[t as usize]),
                ),
                15.,
                GOLD,
            );
        } else {
            self.text(p, label("rpg.locked"), 16., GOLD);
        }
    }
}
