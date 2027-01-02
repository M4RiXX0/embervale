//! Inventory transactions for both the embedded and remote player.
use super::{
    Session,
    workshop::{Job, Station},
};
use crate::{
    i18n::Locale,
    pack::{CHEST_START, Chest, LIMIT, Stack, WIDTH},
    world::Block,
};
use bevy::prelude::*;
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub(crate) enum Order {
    Item(usize, bool, bool, Option<Pick>, Option<IVec3>),
    Sort,
    Chest(IVec3, Option<bool>),
    Fire(IVec3, super::camp::Action),
    Craft(Job),
    Invest(usize),
    Talent(u8),
    Select(usize),
    Flag(Option<[i32; 2]>),
    Prepare(crate::magic::Spell),
}

/// Use the same reach and canonical cell on the client and the authority.
pub(crate) fn focused(world: &crate::world::World, tf: &Transform) -> Option<(IVec3, Block)> {
    let (pos, _, block) = world.target(tf.translation, *tf.forward(), 6.)?;
    Some((world.fixture_root(pos, block)?, block))
}

impl Order {
    pub(crate) fn apply(
        self,
        s: &mut Session,
        world: &crate::world::World,
        tf: &Transform,
        locale: &Locale,
    ) {
        let target = focused(world, tf);
        let chest = target.filter(|(_, b)| b.chest());
        match self {
            Self::Item(i, right, quick, picked, pos) => {
                let container = chest.filter(|(p, _)| Some(*p) == pos);
                let chest_size = container.map_or(0, |(_, b)| Chest::new(b).capacity());
                let valid = |id: usize| {
                    id < s.stats.pack.capacity()
                        || (CHEST_START..CHEST_START + chest_size).contains(&id)
                        || (EQUIP..EQUIP + 9).contains(&id)
                };
                if !valid(i)
                    || pos.is_some() && container.is_none()
                    || match picked {
                        Some(Pick::Catalog(b)) => !s.stats.creative || !b.catalog(),
                        Some(Pick::Source(from, n)) => !valid(from) || n == 0 || n > LIMIT,
                        None => false,
                    }
                {
                    return;
                }
                if let Some((p, b)) = container {
                    s.chests.entry(p).or_insert_with(|| Chest::new(b));
                }
                let mut menu = Selection { picked, chest: pos };
                menu.item(s, i, right, quick);
            }
            Self::Chest(p, op) => {
                let Some((_, b)) = chest.filter(|(hit, _)| *hit == p) else {
                    return;
                };
                let c = s.chests.entry(p).or_insert_with(|| Chest::new(b));
                if let Some(deposit) = op {
                    c.store(&mut s.stats.pack, deposit)
                } else {
                    c.sort()
                }
            }
            Self::Fire(p, action)
                if !s.stats.creative && target.is_some_and(|(hit, b)| b.fire() && hit == p) =>
            {
                let result = s.manage_fire(world, p, Some(action));
                s.notify(result);
            }
            Self::Sort => s.stats.pack.sort(),
            Self::Craft(job) => match job.make(
                &mut s.stats,
                target.and_then(|(_, b)| Station::from_block(b)),
            ) {
                Ok((b, count)) => {
                    if let Job::Forge(i, basic) = job {
                        let xp = s
                            .stats
                            .practice(crate::game::Discipline::Craft, if basic { 10 } else { 20 });
                        let note = if s.stats.gain(xp) {
                            locale.format("craft.level", &[("level", &s.stats.level())])
                        } else {
                            locale.format("craft.xp", &[("xp", &xp)])
                        };
                        s.notify(locale.format(
                            "craft.tool",
                            &[
                                ("tool", &locale.text(&crate::game::tool(i).key)),
                                ("n", &crate::game::max_tool_durability(basic)),
                                ("note", &note),
                            ],
                        ));
                    } else {
                        s.notify(locale.format(
                            "craft.made",
                            &[("item", &locale.text(b.name_key())), ("count", &count)],
                        ));
                    }
                }
                Err(msg) => s.notify(msg),
            },
            Self::Invest(i) => s.stats.invest(i),
            Self::Talent(t) => s.stats.specialize(t),
            Self::Flag(flag)
                if flag.is_none_or(|[x, z]| {
                    let p = IVec3::new(x, 0, z);
                    world.settings.canonical(p) == Some(p)
                }) =>
            {
                s.navigation.flag = flag
            }
            Self::Prepare(spell) if spell.unlocked(&s.stats) => s.stats.spell = spell,
            Self::Select(i) if i < WIDTH => s.stats.selected = i,
            _ => {}
        }
    }
}

// Equipment occupies virtual cells outside both pack and chest ranges.
pub(crate) const EQUIP: usize = CHEST_START * 2;

#[derive(Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) enum Pick {
    Catalog(Block),
    Source(usize, u8),
}
#[derive(Default)]
pub(crate) struct Selection {
    pub picked: Option<Pick>,
    pub chest: Option<IVec3>,
}
impl Selection {
    pub(crate) fn stack(&self, s: &Session, i: usize) -> Option<Stack> {
        if i < CHEST_START {
            return s.stats.pack.get(i);
        }
        if i >= EQUIP {
            return Some(Stack {
                block: s.stats.equipped(i - EQUIP)?,
                count: 1,
                condition: None,
            });
        }
        s.chests
            .get(&self.chest?)?
            .0
            .as_flattened()
            .get(i - CHEST_START)
            .copied()
            .flatten()
    }

    pub(crate) fn item(&mut self, s: &mut Session, i: usize, right: bool, quick: bool) {
        s.message.clear();
        if i >= EQUIP {
            let slot = i - EQUIP;
            let result = match self.picked.take() {
                Some(Pick::Source(from, _)) if from < CHEST_START => {
                    s.stats.equip(slot, Some(from))
                }
                None if quick || right => s.stats.equip(slot, None),
                None if s.stats.equipped(slot).is_some() => {
                    self.picked = Some(Pick::Source(i, 1));
                    Ok(())
                }
                Some(Pick::Source(from, _)) if from == i => s.stats.equip(slot, None),
                _ => Ok(()),
            };
            if let Err(key) = result {
                s.notify(key);
            }
            return;
        }
        if let Some(Pick::Source(from, _)) = self.picked
            && from >= EQUIP
        {
            self.picked = None;
            if i < CHEST_START
                && let Err(key) = s.stats.equip(from - EQUIP, Some(i))
            {
                s.notify(key);
            }
            return;
        }
        if quick {
            self.picked = None;
            if let Some(pos) = self.chest {
                s.chests.entry(pos).or_default().quick(&mut s.stats.pack, i);
            } else {
                if let Some(slot) = s.stats.at(i).and_then(Block::equipment_slot) {
                    if let Err(key) = s.stats.equip(slot, Some(i)) {
                        s.notify(key);
                    }
                } else {
                    s.stats.pack.quick(i);
                }
            }
            return;
        }
        if i < WIDTH {
            s.stats.selected = i;
        }

        match self.picked.take() {
            None => {
                if let Some(stack) = self.stack(s, i) {
                    self.picked = Some(Pick::Source(
                        i,
                        if right {
                            stack.count.div_ceil(2)
                        } else {
                            stack.count
                        },
                    ));
                }
            }
            Some(Pick::Catalog(block)) if s.stats.creative && i < CHEST_START => s.stats.pack.set(
                i,
                Some(Stack {
                    condition: None,
                    block,
                    count: if right || !block.stackable() {
                        1
                    } else {
                        LIMIT
                    },
                }),
            ),
            Some(Pick::Catalog(_)) => {}
            Some(Pick::Source(from, n)) if from != i => {
                let amount = if right { 1 } else { n };
                let moved = if let Some(pos) = self.chest {
                    s.chests
                        .entry(pos)
                        .or_default()
                        .transfer(&mut s.stats.pack, from, i, amount)
                } else {
                    s.stats.pack.transfer(from, i, amount)
                };
                if moved < n {
                    self.picked = Some(Pick::Source(from, n - moved));
                }
                if moved == 0 {
                    s.notify("inventory.choose_slot");
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clothes_and_armor_have_distinct_drag_targets() {
        let mut menu = Selection::default();
        let mut s = Session::default();
        s.stats.pack.insert(Block::Tunic, 1);
        s.stats.pack.insert(Block::WoodChest, 1);
        menu.item(&mut s, 0, false, false);
        menu.item(&mut s, EQUIP + 5, false, false);
        assert_eq!(s.stats.at(0), Some(Block::Tunic));
        menu.item(&mut s, 0, false, true);
        menu.item(&mut s, 1, false, false);
        menu.item(&mut s, EQUIP + 5, false, false);
        assert_eq!(s.stats.gear.protection(), 13);
        menu.item(&mut s, EQUIP + 1, false, false);
        menu.item(&mut s, 15, false, false);
        assert_eq!(s.stats.gear.protection(), 10);
        assert_eq!(s.stats.at(15), Some(Block::Tunic));
    }
    #[test]
    fn right_click_half_place_one_and_quick_return() {
        let mut m = Selection::default();
        let mut s = Session::default();
        s.stats.pack.insert(Block::Dirt, 11);
        m.item(&mut s, 0, true, false);
        m.item(&mut s, 9, true, false);
        m.item(&mut s, 10, false, false);
        assert_eq!(s.stats.pack.get(9).unwrap().count, 1);
        assert_eq!(s.stats.pack.get(10).unwrap().count, 5);
        m.item(&mut s, 10, false, true);
        assert_eq!(s.stats.pack.get(0).unwrap().count, 10);
        assert_eq!(s.stats.pack.count(Block::Dirt), 11);
    }
    #[test]
    fn creative_catalog_covers_every_world_block() {
        let mut s = Session::default();
        s.stats.creative = true;
        let mut menu = Selection::default();
        let mut count = 0;
        for (i, b) in Block::ALL.into_iter().enumerate() {
            assert_eq!(i, b as usize);
            if !b.catalog() {
                continue;
            }
            count += 1;
            menu.picked = Some(Pick::Catalog(b));
            menu.item(&mut s, 0, false, false);
            assert_eq!(s.stats.at(0), Some(b));
            assert!(s.stats.pack.valid());
        }
        assert_eq!(count, 60);
    }
    #[test]
    fn survival_cannot_spawn_catalog_items() {
        let mut m = Selection {
            picked: Some(Pick::Catalog(Block::Stone)),
            ..default()
        };
        let mut s = Session::default();
        m.item(&mut s, 0, false, false);
        assert_eq!(s.stats.at(0), None);
    }
}
