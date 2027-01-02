//! Recipe pages follow the same station rules and item definitions as crafting.
use super::*;
use crate::{
    game::{self, Layer, camp},
    theme,
};

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Ingredient {
    Item(Block, u8),
    Exact(Block, u8),
    Iron(u8),
}
impl Ingredient {
    pub fn amount(self, stats: &Stats) -> (u32, u8) {
        match self {
            Self::Item(block, n) => (stats.pack.material_count(block), n),
            Self::Exact(block, n) => (stats.pack.count(block), n),
            Self::Iron(n) => (stats.gear.iron, n),
        }
    }
    pub fn icon(self, icons: &Icons) -> Handle<Image> {
        match self {
            Self::Item(block, _) | Self::Exact(block, _) => icons.item(block, false),
            Self::Iron(_) => icons.2.clone(),
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Item(Block::Planks, _) => "item.any_planks",
            Self::Item(block, _) | Self::Exact(block, _) => block.name_key(),
            Self::Iron(_) => "gear.iron",
        }
    }
}

pub(super) fn recipe(job: Job) -> (Stack, Vec<Ingredient>) {
    use Ingredient::Item;
    let items = |list: &[(Block, u8)]| list.iter().map(|&(b, n)| Item(b, n)).collect();
    let (block, count, parts) = match job {
        Job::Material(i) => {
            let (item, n, out, count) = recipes()[i];
            (
                out,
                count,
                vec![if out.planks() || out.door() {
                    Ingredient::Exact(item, n)
                } else {
                    Item(item, n)
                }],
            )
        }
        Job::Camp(i) | Job::Station(i) => {
            let source = if matches!(job, Job::Camp(_)) {
                camp::recipes()
            } else {
                camp::stations()
            };
            (source[i].output, 1, items(&source[i].ingredients))
        }
        Job::Forge(i, basic) => {
            let tool = Stack::tool(i, basic, game::max_tool_durability(basic));
            return (tool, items(&game::tool(i).ingredients(basic)));
        }
        Job::Tailor(layer, i) => {
            let (part, n) = layer.material(i);
            let (cost, rope) = layer.cost(i);
            let extra = if layer == Layer::Iron {
                Ingredient::Iron(cost)
            } else {
                Item(Block::Rope, rope)
            };
            (layer.item(i), 1, vec![Item(part, n), extra])
        }
    };
    (
        Stack {
            block,
            count,
            condition: None,
        },
        parts,
    )
}

impl WorkPage {
    fn tabs(self) -> Vec<(Self, &'static str)> {
        use WorkPage::*;
        match self.station() {
            None => vec![
                (Materials, "craft.stock"),
                (Basic, "craft.basic"),
                (Camp, "craft.camp"),
                (Benches, "craft.benches"),
                (Storage, "craft.storage"),
            ],
            Some(Station::Tools) => {
                vec![(Components, "inventory.parts"), (Stone, "inventory.stone")]
            }
            Some(Station::Armor) => vec![
                (Clothing, Layer::Cloth.key()),
                (WoodenArmor, Layer::Wood.key()),
                (LeatherArmor, Layer::Leather.key()),
                (IronArmor, Layer::Iron.key()),
            ],
        }
    }

    fn jobs(self) -> Vec<Job> {
        use WorkPage::*;
        match self {
            Materials | Components => {
                let mut jobs: Vec<_> = (0..recipes().len())
                    .map(Job::Material)
                    .filter(|&j| {
                        let b = recipe(j).0.block;
                        j.station() == self.station() && !b.hinged() && !b.chest()
                    })
                    .collect();
                // Keep recipes in a stable order when stocks change mid-click.
                jobs.sort_by_key(|&j| match recipe(j).0.block {
                    Block::Stick => 0,
                    Block::Rope => 1,
                    Block::Planks => 2,
                    Block::BirchPlanks => 3,
                    Block::SprucePlanks => 4,
                    Block::Bricks => 5,
                    Block::Sandstone => 6,
                    b => 6 + b as usize,
                });
                jobs
            }
            Basic | Stone => (0..game::tool_count())
                .map(|i| Job::Forge(i, self == Basic))
                .collect(),
            Benches => (0..camp::stations().len())
                .map(Job::Station)
                .chain(
                    (0..recipes().len())
                        .filter(|&i| recipes()[i].2.hinged())
                        .map(Job::Material),
                )
                .collect(),
            Storage => (0..recipes().len())
                .filter(|&i| recipes()[i].2.chest())
                .map(Job::Material)
                .chain(
                    (0..camp::recipes().len())
                        .filter(|&i| camp::recipes()[i].output.backpack())
                        .map(Job::Camp),
                )
                .collect(),
            Camp => {
                let mut jobs: Vec<_> = (0..camp::recipes().len())
                    .filter(|&i| !camp::recipes()[i].output.backpack())
                    .map(Job::Camp)
                    .collect();
                jobs.sort_by_key(|&j| match recipe(j).0.block {
                    Block::Campfire => 0,
                    Block::Hearth => 1,
                    Block::Waterskin => 2,
                    _ => 3,
                });
                jobs
            }
            Clothing | WoodenArmor | LeatherArmor | IronArmor => {
                let layer = match self {
                    Clothing => Layer::Cloth,
                    WoodenArmor => Layer::Wood,
                    IronArmor => Layer::Iron,
                    _ => Layer::Leather,
                };
                (0..4).map(|i| Job::Tailor(layer, i)).collect()
            }
        }
    }
}

impl Style<'_> {
    fn cost(
        &self,
        parent: &mut ChildSpawnerCommands,
        stats: &Stats,
        icons: &Icons,
        part: Ingredient,
    ) {
        let (have, need) = part.amount(stats);
        let enough = have >= u32::from(need);
        let color = if enough { Color::WHITE } else { theme::DANGER };
        parent
            .spawn((
                part,
                Interaction::None,
                FocusPolicy::Pass,
                Node {
                    height: px(34),
                    min_width: px(56),
                    padding: UiRect::horizontal(px(4)),
                    column_gap: px(2),
                    border: UiRect::all(px(1)),
                    justify_content: JustifyContent::Center,
                    ..row()
                },
                BorderRadius::all(px(8)),
                BorderColor::all(color.with_alpha(if enough { 0.25 } else { 0.75 })),
                BackgroundColor(if enough {
                    theme::INSET
                } else {
                    Color::srgb_u8(71, 29, 39)
                }),
                BoxShadow::new(
                    color.with_alpha(if enough { 0.1 } else { 0.30 }),
                    px(0),
                    px(0),
                    px(0),
                    px(5),
                ),
            ))
            .with_children(|c| {
                let mut image = ImageNode::new(part.icon(icons));
                if !enough {
                    image.color = Color::srgb(1., 0.67, 0.67);
                }
                c.spawn((image, crate::hud::square(25.), FocusPolicy::Pass));
                self.text(c, format!("×{need}"), 15., color);
            });
    }

    pub(super) fn workshop(
        &self,
        p: &mut ChildSpawnerCommands,
        stats: &Stats,
        page: WorkPage,
        icons: &Icons,
    ) {
        let tabs = page.tabs();
        let count = tabs.len();
        p.spawn(Node {
            column_gap: px(6.),
            ..row()
        })
        .with_children(|q| {
            for (id, key) in tabs {
                let active = page == id;
                q.spawn((
                    Button,
                    Action::Workshop(Some(id)),
                    Accent(active),
                    Node {
                        width: px(442. / count as f32 - 6.),
                        height: px(37),
                        border: UiRect::all(px(1)),
                        justify_content: JustifyContent::Center,
                        ..row()
                    },
                    BackgroundColor(paint(active, false)),
                    edge(active, false),
                    BorderRadius::all(px(9)),
                ))
                .with_children(|n| {
                    self.text(
                        n,
                        self.locale.text(key),
                        15.,
                        if active { CREAM } else { theme::MUTED },
                    )
                });
            }
        });
        let jobs = page.jobs();
        let compact = jobs.len() >= 6;
        let entry_height = match jobs.len() {
            7.. => 42,
            6 => 49,
            _ => 57,
        };
        p.spawn(Node {
            width: percent(100),
            flex_grow: 1.,
            ..column(if compact { 5. } else { 8. })
        })
        .with_children(|list| {
            if !stats.creative {
                list.spawn(Node {
                    width: percent(100),
                    padding: UiRect::horizontal(px(9)),
                    height: px(25),
                    justify_content: JustifyContent::SpaceBetween,
                    ..row()
                })
                .with_children(|labels| {
                    self.text(labels, self.locale.text("craft.item"), 14., theme::MUTED);
                    self.text(labels, self.locale.text("craft.needs"), 14., theme::MUTED);
                });
            }
            for job in jobs {
                let (out, parts) = recipe(job);
                let mut trial = Stats {
                    pack: stats.pack,
                    gear: stats.gear,
                    creative: stats.creative,
                    ..default()
                };
                let ready = job.make(&mut trial, page.station()).is_ok();
                list.spawn((
                    Button,
                    Action::Make(job),
                    Accent(ready),
                    Node {
                        width: percent(100),
                        height: px(entry_height),
                        border: UiRect::all(px(1)),
                        padding: UiRect::horizontal(px(9)),
                        justify_content: JustifyContent::SpaceBetween,
                        ..row()
                    },
                    BackgroundColor(paint(ready, false)),
                    edge(ready, false),
                    BorderRadius::all(px(9)),
                ))
                .with_children(|entry| {
                    entry
                        .spawn(Node {
                            column_gap: px(7),
                            ..row()
                        })
                        .with_children(|label| {
                            self.item_sprite(
                                label,
                                icons,
                                out.block,
                                out.condition.is_some_and(|c| c.basic),
                                36.,
                            );
                            let name = self.locale.text(out.block.name_key());
                            self.text(
                                label,
                                if out.count > 1 {
                                    format!("{name} ×{}", out.count)
                                } else {
                                    name.to_string()
                                },
                                16.,
                                CREAM,
                            );
                        });
                    if !stats.creative {
                        entry
                            .spawn(Node {
                                column_gap: px(6),
                                ..row()
                            })
                            .with_children(|req| {
                                for part in parts {
                                    self.cost(req, stats, icons, part);
                                }
                            });
                    } else if let Some((layer, _)) = out.block.garment() {
                        self.text(entry, format!("+{}%", layer.protection()), 16., GOLD);
                    }
                });
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_the_open_station_exposes_its_jobs_and_costs_match() {
        let mut jobs = vec![];
        for station in [None, Some(Station::Tools), Some(Station::Armor)] {
            for (page, _) in WorkPage::first(station).tabs() {
                assert_eq!(page.station(), station);
                for job in page.jobs() {
                    assert_eq!(job.station(), station);
                    assert!(!jobs.contains(&job));
                    jobs.push(job);
                    let (result, parts) = recipe(job);
                    let mut stats = Stats::default();
                    for part in parts {
                        match part {
                            Ingredient::Item(b, n) | Ingredient::Exact(b, n) => {
                                stats.pack.insert(b, u32::from(n));
                            }
                            Ingredient::Iron(n) => stats.gear.iron = u32::from(n),
                        }
                        let (have, need) = part.amount(&stats);
                        assert_eq!(have, u32::from(need));
                    }
                    assert_eq!(
                        job.make(&mut stats, station),
                        Ok((result.block, result.count))
                    );
                    assert_eq!(stats.pack.get(0), Some(result));
                    assert_eq!(stats.gear.iron, 0);
                }
            }
        }
        assert_eq!(
            jobs.len(),
            recipes().len()
                + camp::recipes().len()
                + camp::stations().len()
                + game::tool_count() * 2
                + Layer::ALL.len() * 4
        );
    }
}
