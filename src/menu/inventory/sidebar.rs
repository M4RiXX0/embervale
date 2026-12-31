//! The backpack and hotbar stay put when the left pane changes.
use super::*;
use crate::game::{Layer, tool, tool_count};

// Keep the original recipe indices used by the crafting shortcuts.
const RECIPE_PAGES: [[usize; 6]; 2] = [[0, 1, 2, 3, 4, 10], [5, 6, 7, 8, 9, 11]];
impl Style<'_> {
    pub(super) fn sidebar(
        &self,
        p: &mut ChildSpawnerCommands,
        stats: &Stats,
        m: &Menu,
        icons: &Icons,
    ) {
        let page = m
            .workshop
            .map(|i| if stats.creative { i.max(4) } else { i });
        let training = m.training && !stats.creative;
        let width = if stats.creative { 185. } else { 122. };
        p.spawn(Node {
            column_gap: px(7),
            ..row()
        })
        .with_children(|q| {
            self.button(
                q,
                self.locale.text("inventory.armor"),
                Action::Workshop(None),
                page.is_none() && !training,
                width,
            );
            if !stats.creative {
                self.button(
                    q,
                    self.locale.text("rpg.title"),
                    Action::Training,
                    training,
                    width,
                );
            }
            {
                self.button(
                    q,
                    self.locale.text("inventory.workshop"),
                    Action::Workshop(Some(if stats.creative { 4 } else { 0 })),
                    page.is_some(),
                    width,
                );
            }
        });
        if training {
            self.training_panel(p, stats);
        } else if let Some(page) = page {
            self.workshop(p, stats, page, icons);
        } else {
            self.armor(p, stats, m, icons);
        }
    }
    fn list_entry(
        &self,
        p: &mut ChildSpawnerCommands,
        a: Action,
        active: bool,
        content: impl FnOnce(&mut ChildSpawnerCommands),
    ) {
        p.spawn((
            Button,
            a,
            Accent(active),
            Node {
                width: px(380),
                height: px(56),
                border: UiRect {
                    left: px(4),
                    ..UiRect::all(px(1))
                },
                padding: UiRect::horizontal(px(9)),
                justify_content: JustifyContent::SpaceBetween,
                ..row()
            },
            BackgroundColor(paint(active, false)),
            edge(active, false),
            BorderRadius::all(px(6)),
        ))
        .with_children(content);
    }
    fn armor(&self, p: &mut ChildSpawnerCommands, s: &Stats, m: &Menu, icons: &Icons) {
        let pools = s.pools();
        self.text(
            p,
            format!(
                "{}   ·   {} {}",
                self.locale.text(s.race.name_key()),
                self.locale.text("hud.level"),
                s.level()
            ),
            22.,
            GOLD,
        );
        p.spawn(Node{column_gap:px(21),..row()}).with_children(|q|{
            for (offset,title) in [(0,"gear.cloth"),(4,"gear.outer")] {
                if offset==4 {self.figure(q,156.);}
                q.spawn(column(5.)).with_children(|col|{
                    self.text(col,self.locale.text(title),15.,GOLD);
                    for i in offset..offset+4 {
                        let idx=EQUIP+i;
                        let worn=s.gear.equipped(i);
                        let active=matches!(m.picked,Some(Pick::Source(j,_)) if j==idx || (j<SLOTS && s.at(j).and_then(Block::garment).is_some_and(|(l,k)|l.slot(k)==i)));
                        col.spawn((Button,Action::Belt(idx),Accent(active),cell(active,54.,54.))).with_children(|slot|{
                            let b=worn.unwrap_or_else(|| if offset==0 {Layer::Cloth.item(i)}else{Layer::Iron.item(i-4)});
                            let mut icon=ImageNode::new(icons.item(b,false));
                            if worn.is_none(){icon.color=Color::srgba(0.75,0.86,1.,0.32);}
                            slot.spawn((icon,Node{width:px(42),height:px(42),..default()},FocusPolicy::Pass));
                        });
                    }
                });
            }
        });
        p.spawn((
            Node {
                width: px(380),
                padding: UiRect::vertical(px(6)),
                ..column(4.)
            },
            BackgroundColor(crate::theme::INSET),
            BorderRadius::all(px(5)),
        ))
        .with_children(|q| {
            self.text(
                q,
                self.locale.format(
                    "inventory.health",
                    &[
                        ("hp", &s.hp),
                        ("max", &pools.hp),
                        ("defense", &s.gear.protection()),
                    ],
                ),
                16.,
                CREAM,
            );
            self.text(
                q,
                format!(
                    "MP  {}/{}    ·    {}",
                    s.mana.0 as u32,
                    pools.mp,
                    if s.spell.unlocked(s) {
                        format!(
                            "{}  ·  {} MP",
                            self.locale.text(s.spell.key()),
                            s.spell.cost()
                        )
                    } else {
                        self.locale.text("magic.none").to_string()
                    }
                ),
                15.,
                Color::srgb_u8(138, 208, 255),
            );
        });
        self.text(p, self.locale.text("gear.hint"), 15., GOLD);
    }
    fn workshop(&self, p: &mut ChildSpawnerCommands, s: &Stats, page: usize, icons: &Icons) {
        let titles = [
            "inventory.materials",
            "inventory.parts",
            "inventory.basic",
            "inventory.stone",
            Layer::Cloth.key(),
            Layer::Wood.key(),
            Layer::Iron.key(),
        ];
        let first = if s.creative { 4 } else { 0 };
        let count = titles.len() - first;
        p.spawn(row()).with_children(|q| {
            self.button(
                q,
                "<",
                Action::Workshop(Some(first + (page - first + count - 1) % count)),
                false,
                54.,
            );
            q.spawn(Node {
                width: px(246),
                ..column(0.)
            })
            .with_children(|t| {
                self.text(
                    t,
                    format!(
                        "{}   ·   {}/{}",
                        self.locale.text(titles[page]),
                        page - first + 1,
                        count
                    ),
                    17.,
                    GOLD,
                );
                t.spawn(Node {
                    column_gap: px(4),
                    margin: UiRect::top(px(6)),
                    ..row()
                })
                .with_children(|tabs| {
                    for j in first..titles.len() {
                        tabs.spawn((
                            Node {
                                width: px(22),
                                height: px(4),
                                ..default()
                            },
                            BorderRadius::MAX,
                            BackgroundColor(if j == page {
                                GOLD
                            } else {
                                Color::srgb_u8(52, 82, 117)
                            }),
                        ));
                    }
                });
            });
            self.button(
                q,
                ">",
                Action::Workshop(Some(first + (page - first + 1) % count)),
                false,
                54.,
            );
        });
        let amount = |n: u32, need: u32| {
            if n >= need {
                Color::srgb_u8(119, 240, 190)
            } else {
                Color::srgb_u8(255, 154, 124)
            }
        };
        let recipes_on_page = RECIPE_PAGES.get(page);
        let rows = recipes_on_page
            .map_or_else(|| if page < 4 { tool_count() } else { 4 }, |ids| ids.len());
        let gap = if page < 2 { 3. } else { 7. };
        p.spawn(column(gap)).with_children(|list| {
            for id in 0..rows {
                if page >= 4 {
                    let layer = Layer::ALL[page - 4];
                    let (n, rope) = layer.cost(id);
                    let out = layer.item(id);
                    self.list_entry(
                        list,
                        Action::Tailor(layer, id),
                        s.tailor_pack(layer, id).is_ok(),
                        |q| {
                            q.spawn(row()).with_children(|t| {
                                self.sprite(t, icons, out, 38.);
                                self.text(t, self.locale.text(out.name_key()), 15., CREAM);
                            });
                            if s.creative {
                                self.text(q, format!("+{}%", layer.protection()), 15., GOLD);
                            } else {
                                q.spawn(Node {
                                    column_gap: px(4),
                                    ..row()
                                })
                                .with_children(|t| {
                                    let (b, need) = match layer {
                                        Layer::Iron => (Layer::Wood.item(id), 1),
                                        Layer::Cloth => (Block::Leaves, n),
                                        Layer::Wood => (Block::Planks, n),
                                    };
                                    self.sprite(t, icons, b, 24.);
                                    self.text(
                                        t,
                                        format!("{}/{need}", s.pack.material_count(b)),
                                        14.,
                                        amount(s.pack.material_count(b), need as u32),
                                    );
                                    if layer == Layer::Iron {
                                        self.text(
                                            t,
                                            format!("Fe {}/{n}", s.gear.iron),
                                            14.,
                                            amount(s.gear.iron, n as u32),
                                        );
                                    } else {
                                        self.sprite(t, icons, Block::Rope, 24.);
                                        self.text(
                                            t,
                                            format!("{}/{rope}", s.pack.count(Block::Rope)),
                                            14.,
                                            amount(s.pack.count(Block::Rope), rope as u32),
                                        );
                                    }
                                });
                            }
                        },
                    );
                } else if let Some(ids) = recipes_on_page {
                    let id = ids[id];
                    let (input, n, out, qty) = recipes()[id];
                    let mut trial = s.pack;
                    self.list_entry(list, Action::Craft(id), trial.craft(id).is_ok(), |q| {
                        q.spawn(row()).with_children(|t| {
                            self.sprite(t, icons, out, 32.);
                            self.text(
                                t,
                                format!("{} × {qty}", self.locale.text(out.name_key())),
                                16.,
                                CREAM,
                            );
                        });
                        self.text(
                            q,
                            format!(
                                "{}  {}/{n}",
                                self.locale.text(if input == Block::Wood {
                                    "gear.wood"
                                } else {
                                    input.name_key()
                                }),
                                s.pack.material_count(input)
                            ),
                            15.,
                            amount(s.pack.material_count(input), n as u32),
                        );
                    });
                } else {
                    let i = id;
                    let basic = page == 2;
                    let definition = tool(i);
                    let (part, n) = if basic {
                        (Block::Pebble, 2)
                    } else {
                        (definition.head, 1)
                    };
                    self.list_entry(
                        list,
                        Action::Forge(i, basic),
                        s.forge_pack(i, basic).is_ok(),
                        |q| {
                            q.spawn(row()).with_children(|t| {
                                self.item_sprite(t, icons, definition.item, basic, 38.);
                                t.spawn(Node {
                                    align_items: AlignItems::FlexStart,
                                    ..column(2.)
                                })
                                .with_children(|info| {
                                    let attack = s.attack(Some((i, basic)));
                                    self.text(info, self.locale.text(&definition.key), 17., CREAM);
                                    self.text(info, self.locale.attack_summary(attack), 13., GOLD);
                                });
                            });
                            q.spawn(row()).with_children(|t| {
                                for (b, need) in [(Block::Stick, 1), (Block::Rope, 1), (part, n)] {
                                    self.sprite(t, icons, b, 22.);
                                    self.text(
                                        t,
                                        format!("{}/{}", s.pack.material_count(b), need),
                                        13.,
                                        amount(s.pack.material_count(b), need as u32),
                                    );
                                }
                            });
                        },
                    );
                }
            }
        });
        if page >= 4 {
            self.text(
                p,
                self.locale.format(
                    "gear.summary",
                    &[
                        ("bonus", &Layer::ALL[page - 4].protection()),
                        ("iron", &s.gear.iron),
                    ],
                ),
                15.,
                CREAM,
            );
            return;
        }
        self.text(
            p,
            self.locale.text(if page >= 2 {
                "inventory.durability"
            } else {
                "inventory.crafting"
            }),
            15.,
            CREAM,
        );
    }
}
