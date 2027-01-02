mod rows;
use crate::world::Block;
use rows::{MAX_ROWS, Rows};
use serde::{Deserialize, Serialize};

pub const LIMIT: u8 = 64;
pub const WIDTH: usize = 9;
pub const BASE_ROWS: usize = 4;
pub const SLOTS: usize = WIDTH * BASE_ROWS;
/// Fixed address ranges keep pending clicks unambiguous during bag changes.
pub const CHEST_START: usize = WIDTH * MAX_ROWS;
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
#[serde(deny_unknown_fields)]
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
pub struct Pack(pub Rows<BASE_ROWS>);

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
pub struct Chest(pub Rows<3>);
fn sort_slots(slots: &mut [Option<Stack>]) {
    let mut sorted = [None; CHEST_START];
    let mut next = 0usize;
    for b in Block::ALL {
        for &item in slots.iter().flatten().filter(|s| s.block == b) {
            let left = put(&mut sorted, next.saturating_sub(1)..next + 1, item);
            debug_assert_eq!(left, 0);
            if sorted[next].is_some() {
                next += 1;
            }
        }
    }
    slots.copy_from_slice(&sorted[..slots.len()]);
}

impl Chest {
    pub fn new(block: Block) -> Self {
        debug_assert!(block.chest());
        let mut chest = Self::default();
        if block == Block::LargeChest {
            chest.0.resize(MAX_ROWS);
        }
        chest
    }
    pub fn capacity(&self) -> usize {
        self.0.len() * WIDTH
    }
    pub fn matches(&self, block: Block) -> bool {
        block.chest() && (block == Block::LargeChest) == (self.0.len() == MAX_ROWS)
    }
    pub fn store(&mut self, p: &mut Pack, deposit: bool) {
        let range = if deposit {
            WIDTH..p.capacity()
        } else {
            CHEST_START..CHEST_START + self.capacity()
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
        sort_slots(self.0.as_flattened_mut());
    }
    pub fn quick(&mut self, p: &mut Pack, i: usize) {
        let (src, dst) = if i < CHEST_START {
            (p.0.as_flattened_mut().get_mut(i), self.0.as_flattened_mut())
        } else {
            (
                self.0.as_flattened_mut().get_mut(i - CHEST_START),
                p.0.as_flattened_mut(),
            )
        };
        if let Some(src) = src
            && let Some(stack) = *src
        {
            let left = put(dst, 0..dst.len(), stack);
            *src = (left > 0).then_some(Stack {
                count: left as u8,
                ..stack
            });
        }
    }
    pub fn transfer(&mut self, p: &mut Pack, from: usize, to: usize, n: u8) -> u8 {
        let valid =
            |i| i < p.capacity() || (CHEST_START..CHEST_START + self.capacity()).contains(&i);
        if from == to || !valid(from) || !valid(to) {
            return 0;
        }
        fn slot<'a>(p: &'a mut Pack, c: &'a mut Chest, i: usize) -> &'a mut Option<Stack> {
            if i < CHEST_START {
                &mut p.0.as_flattened_mut()[i]
            } else {
                &mut c.0.as_flattened_mut()[i - CHEST_START]
            }
        }
        let mut src = slot(p, self, from).take();
        let moved = move_stack(&mut src, slot(p, self, to), n);
        *slot(p, self, from) = src;
        moved
    }
}
impl Pack {
    pub fn capacity(&self) -> usize {
        self.0.len() * WIDTH
    }
    pub fn backpack(&self) -> Option<Block> {
        match self.0.len() - BASE_ROWS {
            1 => Some(Block::SmallBackpack),
            2 => Some(Block::LargeBackpack),
            _ => None,
        }
    }
    /// Resize on a copy. Items in disappearing rows must fit before we commit.
    pub fn equip_backpack(&mut self, cell: Option<usize>) -> Result<(), &'static str> {
        let mut next = *self;
        let bag = if let Some(i) = cell {
            if i >= self.capacity() {
                return Err("gear.wrong");
            }
            next.remove(i, 1).map(|s| s.block)
        } else {
            None
        };
        let rows = BASE_ROWS
            + match bag {
                None => 0,
                Some(Block::SmallBackpack) => 1,
                Some(Block::LargeBackpack) => 2,
                _ => return Err("gear.wrong"),
            };
        let before = next.0;
        next.0.resize(rows);
        if let Some(old) = self.backpack() {
            if let Some(i) = cell.filter(|&i| i < next.capacity()) {
                next.set(
                    i,
                    Some(Stack {
                        block: old,
                        condition: None,
                        count: 1,
                    }),
                );
            } else if next.insert(old, 1) != 0 {
                return Err("error.result_space");
            }
        }
        for item in before.iter().skip(rows).flatten().flatten() {
            if next.store_item(*item) != 0 {
                return Err("gear.bag_full");
            }
        }
        *self = next;
        Ok(())
    }
    pub fn get(&self, i: usize) -> Option<Stack> {
        self.0.as_flattened().get(i).copied().flatten()
    }
    pub fn set(&mut self, i: usize, stack: Option<Stack>) {
        if let Some(slot) = self.0.as_flattened_mut().get_mut(i) {
            *slot = stack;
        }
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
        let size = self.capacity();
        put(self.0.as_flattened_mut(), 0..size, s)
    }
    pub fn insert(&mut self, b: Block, n: u32) -> u32 {
        let size = self.capacity();
        fill(self.0.as_flattened_mut(), 0..size, b, n)
    }
    pub fn quick(&mut self, i: usize) {
        if let Some(s) = self.get(i) {
            let range = if i < WIDTH {
                WIDTH..self.capacity()
            } else {
                0..WIDTH
            };
            let left = put(self.0.as_flattened_mut(), range, s);
            self.remove(i, s.count - left as u8);
        }
    }
    // A selected stack stays in its source until the destination accepts it.
    pub fn transfer(&mut self, from: usize, to: usize, amount: u8) -> u8 {
        let mut src = self.get(from);
        if from == to || to >= self.capacity() || from >= self.capacity() {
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
            || b == Block::Planks && item.planks()
            || b == Block::Leaves && item.leaf()
            || b == Block::Hide && item.leather()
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
    pub fn consume(&mut self, b: Block, n: u8) -> bool {
        self.consume_material(b, n, false)
    }
    fn consume_material(&mut self, b: Block, mut n: u8, exact: bool) -> bool {
        let have = if exact {
            self.count(b)
        } else {
            self.material_count(b)
        };
        if have < u32::from(n) {
            return false;
        }
        for i in (0..self.capacity()).rev() {
            if let Some(s) = self.get(i)
                && (s.block == b || (!exact && Self::usable(b, s.block)))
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
        if !next.consume_material(input, n, output.planks() || output.door()) {
            return Err("error.materials");
        }
        if next.insert(output, qty.into()) != 0 {
            return Err("error.result_space");
        }
        *self = next;
        Ok(output)
    }
    pub fn sort(&mut self) {
        sort_slots(self.0[1..].as_flattened_mut());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Block::*;
    #[test]
    fn recipes_load_from_ron_and_invalid_indices_are_safe() {
        let loaded = recipes();
        assert_eq!(loaded.len(), 19);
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
        assert_eq!(c.transfer(&mut p, CHEST_START, 12, 5), 5);
        assert_eq!(c.transfer(&mut p, CHEST_START, 0, 1), 0);
        c.sort();
        c.store(&mut p, false);
        assert_eq!(p.count(Dirt), 100);
        assert_eq!(c.used(), 0);
    }
    #[test]
    fn chest_partial_merge_preserves_excess() {
        let mut c = super::Chest::default();
        c.0.fill(
            [Some(Stack {
                condition: None,
                block: Dirt,
                count: 64,
            }); 9],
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
    fn swapping_and_removing_a_bag_never_discards_contents() {
        let mut p = Pack::default();
        p.insert(LargeBackpack, 1);
        p.equip_backpack(Some(0)).unwrap();
        assert_eq!(p.capacity(), 54);
        p.insert(SmallBackpack, 1);
        p.insert(Stone, 52 * 64);
        p.set(53, Some(Stack::tool(1, true, 3)));
        assert_eq!(p.insert(Stick, 1), 1);
        let full = p;
        p.sort();
        assert_eq!(p, full);
        for slot in [None, Some(0), Some(1), Some(1000)] {
            assert!(p.equip_backpack(slot).is_err());
            assert_eq!(p, full);
        }
        for i in 1..=9 {
            p.remove(i, 64);
        }
        p.equip_backpack(Some(0)).unwrap();
        assert_eq!(p.capacity(), 45);
        assert_eq!(p.backpack(), Some(SmallBackpack));
        assert_eq!(p.count(LargeBackpack), 1);
        assert_eq!(p.count(Stone), 43 * 64);
        assert_eq!(p.get(9), Some(Stack::tool(1, true, 3)));
        assert_eq!(p.get(53), None);
        for i in 10..20 {
            p.remove(i, 64);
        }
        p.equip_backpack(None).unwrap();
        assert_eq!(p.capacity(), 36);
        assert_eq!(p.count(SmallBackpack), 1);
        assert_eq!(p.count(LargeBackpack), 1);
        assert_eq!(p.count(Stone), 33 * 64);
        assert_eq!(p.get(9), Some(Stack::tool(1, true, 3)));
        assert!(p.valid());
    }
    #[test]
    fn double_chest_sort_and_bulk_transfer_respect_active_rows() {
        let mut p = Pack::default();
        let mut c = super::Chest::new(LargeChest);
        assert_eq!(c.capacity(), 54);
        p.insert(LargeBackpack, 1);
        p.equip_backpack(Some(0)).unwrap();
        p.insert(Dirt, 54 * 64);
        c.store(&mut p, true);
        assert_eq!(c.used(), 45);
        assert_eq!(p.count(Dirt), 9 * 64);
        c.0[5][8] = Some(Stack::tool(0, true, 12));
        c.sort();
        assert_eq!(c.0[5][0], Some(Stack::tool(0, true, 12)));
        let old = (p, c);
        assert_eq!(c.transfer(&mut p, CHEST_START, 2 * CHEST_START, 1), 0);
        assert_eq!((p, c), old);
        c.store(&mut p, false);
        assert_eq!(p.count(Dirt), 54 * 64);
        assert_eq!(c.used(), 1);
        assert_eq!(
            ron::from_str::<super::Chest>(&ron::to_string(&c).unwrap()).unwrap(),
            c
        );
        assert_eq!(
            ron::from_str::<Pack>(&ron::to_string(&p).unwrap()).unwrap(),
            p
        );
        assert_eq!(p.transfer(0, usize::MAX, 64), 0);
    }
    #[test]
    fn all_species_only_make_their_own_boards_and_doors() {
        for (i, (log, boards, door)) in [
            (Wood, Planks, OakDoor),
            (Birch, BirchPlanks, BirchDoor),
            (Spruce, SprucePlanks, SpruceDoor),
        ]
        .into_iter()
        .enumerate()
        {
            let mut p = Pack::default();
            p.insert(log, 2);
            let stock = [0, 12, 13][i];
            assert_eq!(p.craft(stock), Ok(boards));
            assert_eq!(p.craft(stock), Ok(boards));
            assert_eq!(p.craft(14 + (i + 1) % 3), Err("error.materials"));
            assert_eq!(p.craft(14 + i), Ok(door));
            assert_eq!(p.count(boards), 2);
            assert_eq!(p.count(door), 1);
            assert_eq!(
                crate::game::camp::fuel(boards),
                crate::game::camp::fuel(Planks)
            );
        }
        let mut p = Pack::default();
        p.insert(Stick, 5);
        assert_eq!(p.craft(17), Err("error.materials"));
        p.insert(Stick, 1);
        assert_eq!(p.craft(17), Ok(StickWindow));
        assert_eq!(p.count(Stick), 0);
        p.insert(Block::Chest, 2);
        assert_eq!(p.craft(18), Ok(LargeChest));
        assert_eq!(p.count(Block::Chest), 0);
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
        assert_eq!(p.craft(0), Err("error.materials"));
        assert_eq!(p.craft(12), Ok(BirchPlanks));
        assert_eq!(p.craft(13), Ok(SprucePlanks));
        assert_eq!(p.craft(14), Err("error.materials"));
        assert_eq!(p.material_count(Planks), 8);
        assert_eq!(p.craft(2), Ok(Block::Chest));
        assert_eq!(p.material_count(Wood), 0);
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
