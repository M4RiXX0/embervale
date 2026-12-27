//! Equipped layers are separate from physical items in the pack.
use super::{Block, Stats};
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Layer {
    #[default]
    Cloth,
    Wood,
    Iron,
}
#[derive(Deserialize)]
struct LayerDefinition {
    layer: Layer,
    key: String,
    cost: [u8; 4],
    rope: u8,
    protection: u16,
}

fn layer_definitions() -> &'static [LayerDefinition] {
    use std::sync::OnceLock;
    static DEFINITIONS: OnceLock<Vec<LayerDefinition>> = OnceLock::new();
    DEFINITIONS.get_or_init(|| {
        let definitions: Vec<LayerDefinition> = crate::data::load_ron("gear_layers.ron")
            .unwrap_or_else(|error| panic!("Nie można wczytać definicji pancerza: {error}"));
        assert!(
            definitions.len() == Layer::ALL.len()
                && Layer::ALL.iter().all(|layer| {
                    definitions
                        .iter()
                        .filter(|definition| definition.layer == *layer)
                        .count()
                        == 1
                })
                && definitions.iter().all(|definition| {
                    !definition.key.is_empty()
                        && definition.cost.iter().all(|&amount| amount > 0)
                        && definition.protection > 0
                }),
            "Nieprawidłowe definicje warstw pancerza"
        );
        definitions
    })
}

impl Layer {
    pub const ALL: [Self; 3] = [Self::Cloth, Self::Wood, Self::Iron];

    fn definition(self) -> &'static LayerDefinition {
        layer_definitions()
            .iter()
            .find(|definition| definition.layer == self)
            .expect("Brak definicji warstwy pancerza")
    }

    pub fn item(self, i: usize) -> Block {
        Block::ALL[Block::Cap as usize + 4 * self as usize + i]
    }

    pub fn slot(self, i: usize) -> usize {
        i + 4 * usize::from(self != Self::Cloth)
    }

    pub fn key(self) -> &'static str {
        &self.definition().key
    }

    pub fn cost(self, i: usize) -> (u8, u8) {
        assert!(i < 4, "Nieprawidłowy indeks części pancerza");
        let definition = self.definition();
        (definition.cost[i], definition.rope)
    }

    pub fn protection(self) -> u16 {
        self.definition().protection
    }
}
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gear {
    // v1–10 ownership flags become a bounded overflow queue after conversion.
    pub owned: [[bool; 4]; 3],
    pub clothes: [bool; 4],
    pub outer: [Option<Layer>; 4],
    pub iron: u32,
}
impl Gear {
    pub fn valid(self) -> bool {
        !self.outer.contains(&Some(Layer::Cloth))
    }
    pub fn equipped(self, slot: usize) -> Option<Block> {
        let i = slot % 4;
        if slot < 4 {
            self.clothes[i].then(|| Layer::Cloth.item(i))
        } else {
            self.outer[i].map(|l| l.item(i))
        }
    }
    pub fn convert_wardrobe(&mut self) {
        for l in Layer::ALL {
            for i in 0..4 {
                if self.worn(l, i) {
                    self.owned[l as usize][i] = false;
                }
            }
        }
    }
    pub fn legacy_valid(self) -> bool {
        (0..4).all(|i| {
            (!self.clothes[i] || self.has(Layer::Cloth, i))
                && self.outer[i].is_none_or(|l| l != Layer::Cloth && self.has(l, i))
        })
    }
    pub fn has(self, l: Layer, i: usize) -> bool {
        self.owned[l as usize][i]
    }
    pub fn worn(self, l: Layer, i: usize) -> bool {
        if l == Layer::Cloth {
            self.clothes[i]
        } else {
            self.outer[i] == Some(l)
        }
    }
    pub fn protection(self) -> u16 {
        Layer::ALL
            .into_iter()
            .map(|l| l.protection() * (0..4).filter(|&i| self.worn(l, i)).count() as u16)
            .sum()
    }
    pub fn migrate(&mut self, old: [bool; 4]) {
        for (i, worn) in old.into_iter().enumerate() {
            if worn {
                self.owned[Layer::Wood as usize][i] = true;
                self.outer[i] = Some(Layer::Wood);
            }
        }
    }
}
impl Stats {
    pub fn refill_gear(&mut self) {
        for l in Layer::ALL {
            for i in 0..4 {
                let pending = &mut self.gear.owned[l as usize][i];
                if *pending && self.pack.insert(l.item(i), 1) == 0 {
                    *pending = false;
                }
            }
        }
    }
    pub fn tailor(&mut self, l: Layer, i: usize) -> Result<(), &'static str> {
        (self.pack, self.gear.iron) = self.tailor_pack(l, i)?;
        Ok(())
    }
    pub fn tailor_pack(&self, l: Layer, i: usize) -> Result<(super::Pack, u32), &'static str> {
        let (n, rope) = l.cost(i);
        let mut next = self.pack;
        let mut iron = self.gear.iron;
        if !self.creative {
            if l == Layer::Iron {
                if !next.consume(Layer::Wood.item(i), 1) {
                    return Err("gear.need_wood");
                }
                iron = iron.checked_sub(n.into()).ok_or("gear.need_iron")?;
            } else if !next.consume(
                if l == Layer::Cloth {
                    Block::Leaves
                } else {
                    Block::Planks
                },
                n,
            ) || !next.consume(Block::Rope, rope)
            {
                return Err("gear.missing");
            }
        }
        if next.insert(l.item(i), 1) != 0 {
            return Err("error.result_space");
        }
        Ok((next, iron))
    }
    // Exchange one pack cell with a matching body slot, including at full capacity.
    pub fn equip(&mut self, slot: usize, cell: Option<usize>) -> Result<(), &'static str> {
        let old = self.gear.equipped(slot);
        let next = cell.and_then(|j| self.at(j));
        let layer = if let Some(b) = next {
            let (l, i) = b.garment().ok_or("gear.wrong")?;
            if l.slot(i) != slot {
                return Err("gear.wrong");
            }
            Some(l)
        } else {
            None
        };
        if let Some(j) = cell {
            self.pack.set(
                j,
                old.map(|block| super::Stack {
                    block,
                    count: 1,
                    condition: None,
                }),
            );
        } else if let Some(b) = old
            && self.pack.insert(b, 1) != 0
        {
            return Err("error.result_space");
        }
        if slot < 4 {
            self.gear.clothes[slot] = layer.is_some();
        } else {
            self.gear.outer[slot - 4] = layer;
        }
        Ok(())
    }
    pub fn take_damage(&mut self, damage: u8) {
        // Carry fractional protection between small hits instead of rounding it away.
        let blocked = self.guard + u16::from(damage) * self.gear.protection();
        self.guard = blocked % 100;
        self.hp = self
            .hp
            .saturating_sub(u32::from(damage) - u32::from(blocked / 100));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wardrobe_is_atomic_and_layers_stack() {
        let mut s = Stats {
            hp: 100,
            ..Default::default()
        };
        s.pack.insert(Block::Leaves, 5);
        assert!(s.tailor(Layer::Cloth, 1).is_err());
        assert_eq!(s.pack.count(Block::Leaves), 5);
        s.pack.insert(Block::Rope, 3);
        s.pack.insert(Block::Planks, 6);
        s.gear.iron = 7;
        assert!(s.tailor(Layer::Iron, 1).is_err());
        assert_eq!(s.gear.iron, 7);
        for l in Layer::ALL {
            s.tailor(l, 1).unwrap();
        }
        assert_eq!(s.gear.protection(), 0);
        assert_eq!(s.pack.count(Layer::Wood.item(1)), 0);
        for l in [Layer::Cloth, Layer::Iron] {
            let j = (0..crate::pack::SLOTS)
                .find(|&j| s.at(j) == Some(l.item(1)))
                .unwrap();
            s.equip(l.slot(1), Some(j)).unwrap();
        }
        assert!(s.gear.valid());
        assert_eq!(s.gear.protection(), 17);
        assert_eq!(s.gear.iron, 0);
        for _ in 0..50 {
            s.take_damage(2);
        }
        assert_eq!(s.hp, 17);
        s.equip(5, None).unwrap();
        assert_eq!(s.gear.protection(), 3);
        let j = (0..crate::pack::SLOTS)
            .find(|&j| s.at(j) == Some(Layer::Iron.item(1)))
            .unwrap();
        assert!(s.equip(1, Some(j)).is_err());
        s.equip(5, Some(j)).unwrap();
        assert_eq!(s.gear.protection(), 17);
        let saved: Stats = ron::from_str(&ron::to_string(&s).unwrap()).unwrap();
        assert_eq!(saved.gear, s.gear);
    }
}
