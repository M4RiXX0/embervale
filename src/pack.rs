use crate::world::Block;
use serde::{Deserialize, Serialize};

pub const LIMIT: u8 = 64;
pub const WIDTH: usize = 9;
pub const SLOTS: usize = WIDTH * 4;
pub type Recipe = (Block, u8, Block, u8);

/// Recipes are loaded once from the shared RON data directory.
pub fn recipes() -> &'static [Recipe] {
    use std::sync::OnceLock;
    static RECIPES: OnceLock<Vec<Recipe>> = OnceLock::new();
    RECIPES.get_or_init(|| {
        let recipes: Vec<Recipe> = crate::data::load_ron("recipes.ron")
            .unwrap_or_else(|error| panic!("Nie można wczytać receptur: {error}"));
        assert!(
            !recipes.is_empty()
                && recipes.iter().all(|(input, count, output, quantity)| {
                    *count > 0 && *quantity > 0 && input.stackable() && output.stackable()
                }),
            "Nieprawidłowe dane receptur"
        );
        recipes
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stack {
    pub block: Block,
    pub count: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition: Option<Condition>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Condition {
    pub basic: bool,
    pub left: u8,
}
impl Condition {
    pub fn max(self) -> u8 {
        crate::game::max_tool_durability(self.basic)
    }
}
impl Stack {
    pub fn tool(i: usize, basic: bool, left: u8) -> Self {
        Self {
            block: crate::game::tool(i).item,
            count: 1,
            condition: Some(Condition { basic, left }),
        }
    }

    pub fn valid(self) -> bool {
        if self.block == Block::Bedrock {
            return false;
        }
        match (self.block.tool_index(), self.condition) {
            (None, None) if !self.block.stackable() => self.count == 1,
            (None, None) => (1..=LIMIT).contains(&self.count),
            (Some(_), Some(c)) => self.count == 1 && (1..=c.max()).contains(&c.left),
            _ => false,
        }
    }
}
pub type Row = [Option<Stack>; WIDTH];
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pack(pub [Row; 4]);

// Merge first, then use empty slots. Return any remainder to the caller.
fn fill(
    slots: &mut [Option<Stack>],
    range: std::ops::Range<usize>,
    block: Block,
    mut n: u32,
) -> u32 {
    if block.tool_index().is_some() || block == Block::Bedrock {
        return n;
    }
    for empty in [false, true] {
        for i in range.clone() {
            if n == 0 {
                return 0;
            }
            let before = match slots[i] {
                Some(s) if !empty && block.stackable() && s.block == block => s.count,
                None if empty => 0,
                _ => continue,
            };
            let add = n.min(if block.stackable() {
                u32::from(LIMIT - before)
            } else {
                1
            });
            slots[i] = Some(Stack {
                condition: None,
                block,
                count: before + add as u8,
            });
            n -= add;
        }
    }
    n
}
fn put(slots: &mut [Option<Stack>], range: std::ops::Range<usize>, stack: Stack) -> u32 {
    if stack.block.stackable() {
        return fill(slots, range, stack.block, stack.count.into());
    }
    if let Some(slot) = slots[range].iter_mut().find(|s| s.is_none()) {
        *slot = Some(stack);
        0
    } else {
        1
    }
}
fn move_stack(source: &mut Option<Stack>, target: &mut Option<Stack>, amount: u8) -> u8 {
    let Some(mut src) = *source else {
        return 0;
    };
    if amount == 0 {
        return 0;
    }
    let dst = *target;
    if let Some(other) = dst
        && (other.block != src.block || !src.block.stackable())
    {
        if amount != src.count {
            return 0;
        }
        *source = dst;
        *target = Some(src);
        return src.count;
    }
    let before = dst.map_or(0, |s| s.count);
    let n = amount.min(src.count).min(LIMIT - before);
    if n > 0 {
        src.count -= n;
        *source = (src.count > 0).then_some(src);
        src.count = before + n;
        *target = Some(src);
    }
    n
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chest(pub [Row; 3]);
impl Chest {
    pub fn store(&mut self, p: &mut Pack, deposit: bool) {
        let range = if deposit {
            WIDTH..SLOTS
        } else {
            SLOTS..SLOTS + 3 * WIDTH
        };
        for i in range {
            self.quick(p, i);
        }
    }
    pub fn used(&self) -> usize {
        self.0.as_flattened().iter().flatten().count()
    }
    pub fn valid(&self) -> bool {
        self.0.as_flattened().iter().flatten().all(|v| v.valid())
    }
    pub fn sort(&mut self) {
        let mut temp = Pack::default();
        temp.0[1..].copy_from_slice(&self.0);
        temp.sort();
        self.0.copy_from_slice(&temp.0[1..]);
    }
    pub fn quick(&mut self, p: &mut Pack, i: usize) {
        let (src, dst) = if i < SLOTS {
            (&mut p.0.as_flattened_mut()[i], self.0.as_flattened_mut())
        } else {
            (
                &mut self.0.as_flattened_mut()[i - SLOTS],
                p.0.as_flattened_mut(),
            )
        };
        if let Some(stack) = *src {
            let left = put(dst, 0..dst.len(), stack);
            *src = (left > 0).then_some(Stack {
                count: left as u8,
                ..stack
            });
        }
    }
    pub fn transfer(&mut self, p: &mut Pack, from: usize, to: usize, n: u8) -> u8 {
        if from == to {
            return 0;
        }
        fn slot<'a>(p: &'a mut Pack, c: &'a mut Chest, i: usize) -> &'a mut Option<Stack> {
            if i < SLOTS {
                &mut p.0.as_flattened_mut()[i]
            } else {
                &mut c.0.as_flattened_mut()[i - SLOTS]
            }
        }
        let mut src = slot(p, self, from).take();
        let moved = move_stack(&mut src, slot(p, self, to), n);
        *slot(p, self, from) = src;
        moved
    }
}
impl Pack {
    pub fn get(&self, i: usize) -> Option<Stack> {
        self.0[i / WIDTH][i % WIDTH]
    }
    pub fn set(&mut self, i: usize, stack: Option<Stack>) {
        self.0[i / WIDTH][i % WIDTH] = stack;
    }
    pub fn valid(&self) -> bool {
        self.0.iter().flatten().flatten().all(|s| s.valid())
    }
    pub fn count(&self, b: Block) -> u32 {
        self.0
            .iter()
            .flatten()
            .flatten()
            .filter(|s| s.block == b)
            .map(|s| u32::from(s.count))
            .sum()
    }
    pub fn remove(&mut self, i: usize, n: u8) -> Option<Stack> {
        let mut s = self.get(i)?;
        if n == 0 || n > s.count {
            return None;
        }
        s.count -= n;
        self.set(i, (s.count > 0).then_some(s));
        Some(Stack { count: n, ..s })
    }
    pub fn store_item(&mut self, s: Stack) -> u32 {
        put(self.0.as_flattened_mut(), 0..SLOTS, s)
    }
    pub fn insert(&mut self, b: Block, n: u32) -> u32 {
        fill(self.0.as_flattened_mut(), 0..SLOTS, b, n)
    }
    pub fn quick(&mut self, i: usize) {
        if let Some(s) = self.get(i) {
            let range = if i < WIDTH { WIDTH..SLOTS } else { 0..WIDTH };
            let left = put(self.0.as_flattened_mut(), range, s);
            self.remove(i, s.count - left as u8);
        }
    }
    // A selected stack stays in its source until the destination accepts it.
    pub fn transfer(&mut self, from: usize, to: usize, amount: u8) -> u8 {
        let mut src = self.get(from);
        if from == to {
            return 0;
        }
        let n = move_stack(&mut src, &mut self.0.as_flattened_mut()[to], amount);
        self.set(from, src);
        n
    }
    fn usable(b: Block, item: Block) -> bool {
        item == b
            || b == Block::Stone && item.rock()
            || b == Block::Wood && item.log()
            || b == Block::Leaves && item.leaf()
            || b == Block::Hide
                && matches!(
                    item,
                    Block::BoarHide
                        | Block::DeerHide
                        | Block::ChamoisHide
                        | Block::BearHide
                        | Block::WolfPelt
                        | Block::FoxPelt
                        | Block::HarePelt
                        | Block::Fur
                )
    }
    pub fn material_count(&self, b: Block) -> u32 {
        self.0
            .iter()
            .flatten()
            .flatten()
            .filter(|s| Self::usable(b, s.block))
            .map(|s| u32::from(s.count))
            .sum()
    }
    pub fn consume(&mut self, b: Block, mut n: u8) -> bool {
        if self.material_count(b) < u32::from(n) {
            return false;
        }
        for i in (0..SLOTS).rev() {
            if let Some(s) = self.get(i)
                && Self::usable(b, s.block)
            {
                let used = n.min(s.count);
                self.remove(i, used);
                n -= used;
                if n == 0 {
                    break;
                }
            }
        }
        true
    }
    pub fn craft(&mut self, recipe: usize) -> Result<Block, &'static str> {
        let (input, n, output, qty) = *recipes().get(recipe).ok_or("error.recipe")?;
        let mut next = *self;
        if !next.consume(input, n) {
            return Err("error.materials");
        }
        if next.insert(output, qty.into()) != 0 {
            return Err("error.result_space");
        }
        *self = next;
        Ok(output)
    }
    pub fn sort(&mut self) {
        let mut sorted = Self::default();
        sorted.0[0] = self.0[0];
        for b in Block::ALL {
            for &item in self.0[1..]
                .iter()
                .flatten()
                .flatten()
                .filter(|s| s.block == b)
            {
                let left = put(sorted.0.as_flattened_mut(), WIDTH..SLOTS, item);
                debug_assert_eq!(left, 0);
            }
        }
        *self = sorted;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Block::*;
    #[test]
    fn recipes_load_from_ron_and_invalid_indices_are_safe() {
        let loaded = recipes();
        assert_eq!(loaded.len(), 12);
        assert!(loaded.iter().all(|(input, count, output, quantity)| {
            *count > 0 && *quantity > 0 && input.stackable() && output.stackable()
        }));

        let mut pack = Pack::default();
        let before = pack;
        assert_eq!(pack.craft(usize::MAX), Err("error.recipe"));
        assert_eq!(pack, before);
    }

    #[test]
    fn branches_and_flint_make_usable_parts() {
        let mut p = Pack::default();
        p.insert(Branch, 1);
        p.insert(Flint, 1);
        assert_eq!(p.craft(10), Ok(Stick));
        assert_eq!(p.count(Stick), 2);
        assert_eq!(p.craft(11), Ok(KnifeBlade));
        assert_eq!(p.count(Flint) + p.count(Branch), 0);
    }

    #[test]
    fn sandstone_uses_four_sand_blocks() {
        let mut p = Pack::default();
        p.insert(Sand, 3);
        assert!(p.craft(4).is_err());
        assert_eq!(p.count(Sand), 3);
        p.insert(Sand, 1);
        assert_eq!(p.craft(4), Ok(Sandstone));
        assert_eq!((p.count(Sand), p.count(Sandstone)), (0, 4));
    }
    #[test]
    fn chest_recipe_and_bulk_transfer() {
        let mut p = Pack::default();
        p.insert(Planks, 8);
        assert_eq!(p.craft(2), Ok(Block::Chest));
        assert_eq!(p.count(Block::Chest), 1);
        let mut c = super::Chest::default();
        p.insert(Dirt, 100);
        p.quick(1);
        let bar = p.0[0];
        c.store(&mut p, true);
        assert_eq!(bar, p.0[0]);
        assert_eq!(c.used(), 1);
        assert_eq!(c.transfer(&mut p, SLOTS, 12, 5), 5);
        assert_eq!(c.transfer(&mut p, SLOTS, 0, 1), 0);
        c.sort();
        c.store(&mut p, false);
        assert_eq!(p.count(Dirt), 100);
        assert_eq!(c.used(), 0);
    }
    #[test]
    fn chest_partial_merge_preserves_excess() {
        let mut c = super::Chest(
            [[Some(Stack {
                condition: None,
                block: Dirt,
                count: 64,
            }); 9]; 3],
        );
        c.0[2][8].as_mut().unwrap().count = 62;
        let mut p = Pack::default();
        p.insert(Dirt, 10);
        c.quick(&mut p, 0);
        assert_eq!(p.count(Dirt), 8);
        assert_eq!(c.0[2][8].unwrap().count, 64);
        c.quick(&mut p, 0);
        assert_eq!(p.count(Dirt), 8);
    }
    #[test]
    fn split_merge_swap_and_partial_quick() {
        let mut p = Pack::default();
        assert_eq!(p.insert(Stone, 127), 0);
        assert_eq!(p.transfer(0, 9, 32), 32);
        assert_eq!(p.transfer(9, 1, 32), 1);
        assert_eq!(p.get(9).unwrap().count, 31);
        p.quick(9);
        assert_eq!(p.get(0).unwrap().count, 63);
        assert_eq!(p.get(9), None);
        p.insert(Dirt, 64);
        assert_eq!(p.transfer(2, 0, 1), 0);
        assert_eq!(p.transfer(2, 0, 64), 64);
        assert_eq!(p.count(Stone), 127);
        assert_eq!(p.count(Dirt), 64);
    }
    #[test]
    fn full_inventory_is_transactional() {
        let mut p = Pack::default();
        assert_eq!(p.insert(Stone, 2400), 96);
        let old = p;
        assert!(p.craft(1).is_err());
        p.quick(1);
        assert_eq!(p, old);
        p.remove(35, 64);
        assert_eq!(p.craft(1), Ok(Bricks));
        assert_eq!(p.count(Bricks), 4);
    }
    #[test]
    fn fragmented_stock_and_sort() {
        let mut p = Pack::default();
        p.insert(Stone, 8);
        p.transfer(0, 9, 3);
        p.transfer(0, 20, 2);
        assert_eq!(p.craft(1), Ok(Bricks));
        assert_eq!(p.count(Stone), 4);
        let bar = p.0[0];
        p.sort();
        assert_eq!(p.0[0], bar);
        assert_eq!(p.get(9).unwrap().count, 1);
    }
    #[test]
    fn mixed_rock_recipes_preserve_distinct_stacks() {
        let mut p = Pack::default();
        for rock in [Granite, Basalt, Limestone, Slate] {
            assert!(rock.placeable() && rock.stackable() && rock.catalog());
            assert_eq!(crate::game::Stats::required(rock), Some(0));
            p.insert(rock, 1);
            assert_eq!(p.count(rock), 1);
        }
        p.insert(Sandstone, 1);
        assert_eq!(p.material_count(Stone), 4);
        assert_eq!(p.craft(1), Ok(Bricks));
        assert_eq!(p.count(Sandstone), 1);
        assert_eq!(p.material_count(Stone), 0);
    }
    #[test]
    fn forest_materials_share_recipes() {
        let mut p = Pack::default();
        p.insert(Spruce, 1);
        p.insert(Birch, 1);
        assert_eq!(p.craft(0), Ok(Planks));
        assert_eq!(p.material_count(Wood), 1);
        p.insert(SpruceLeaves, 2);
        p.insert(BirchLeaves, 2);
        assert!(p.consume(Leaves, 4));
        assert_eq!(p.material_count(Leaves), 0);
    }
    #[test]
    fn moves_preserve_all_items() {
        let materials: Vec<_> = Block::ALL.into_iter().filter(|b| b.stackable()).collect();
        for batch in materials.chunks(SLOTS) {
            let mut p = Pack::default();
            for &b in batch {
                assert_eq!(p.insert(b, 64), 0);
            }
            for i in 0..4000 {
                p.transfer(i % 36, (i * 17 + i / 36) % 36, (i % 64 + 1) as u8);
                if i % 7 == 0 {
                    p.quick(i % 36);
                }
                if i % 53 == 0 {
                    p.sort();
                }
                assert!(p.valid());
            }
            for &b in batch {
                assert_eq!(p.count(b), 64);
            }
        }
    }
}
