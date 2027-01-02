//! Authoritative crafting checks shared by the inventory and the two
//! interactable workstations. Stations never own items or persistent state.
use super::{Block, Layer, Stats, camp};
use crate::pack::recipes;

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Station {
    Tools,
    Armor,
}

impl Station {
    pub fn from_block(block: Block) -> Option<Self> {
        match block {
            Block::ToolBench => Some(Self::Tools),
            Block::Armorer => Some(Self::Armor),
            _ => None,
        }
    }
    pub fn missing(self) -> &'static str {
        match self {
            Self::Tools => "craft.need_tools",
            Self::Armor => "craft.need_armor",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Job {
    Material(usize),
    Camp(usize),
    Station(usize),
    Forge(usize, bool),
    Tailor(Layer, usize),
}

impl Job {
    /// Keep crafting the same species after the shortcut selects its output.
    /// With no matching selection prefer the first available recipe in RON.
    pub fn boards(stats: &Stats) -> Result<Self, &'static str> {
        let selected = stats.at(stats.selected);
        recipes()
            .iter()
            .enumerate()
            .filter(|(_, (input, n, out, _))| {
                out.planks() && stats.pack.count(*input) >= u32::from(*n)
            })
            .min_by_key(|(_, (input, _, out, _))| {
                selected != Some(*input) && selected != Some(*out)
            })
            .map(|(i, _)| Self::Material(i))
            .ok_or("error.materials")
    }

    pub fn station(self) -> Option<Station> {
        match self {
            Self::Forge(_, false) => Some(Station::Tools),
            Self::Material(i)
                if recipes().get(i).is_some_and(|r| {
                    matches!(
                        r.2,
                        Block::PickHead
                            | Block::AxeHead
                            | Block::SpadeHead
                            | Block::SwordBlade
                            | Block::KnifeBlade
                    )
                }) =>
            {
                Some(Station::Tools)
            }
            Self::Tailor(..) => Some(Station::Armor),
            _ => None,
        }
    }

    pub fn check(self, creative: bool, station: Option<Station>) -> Result<(), &'static str> {
        if creative && !matches!(self, Self::Tailor(..)) {
            return Err("error.recipe");
        }
        if !creative
            && let Some(required) = self.station()
            && station != Some(required)
        {
            return Err(required.missing());
        }
        Ok(())
    }

    pub fn make(
        self,
        stats: &mut Stats,
        station: Option<Station>,
    ) -> Result<(Block, u8), &'static str> {
        self.check(stats.creative, station)?;
        let item = match self {
            Self::Material(i) => {
                let quantity = recipes().get(i).ok_or("error.recipe")?.3;
                return Ok((stats.pack.craft(i)?, quantity));
            }
            Self::Camp(i) => stats.pack.camp_craft(i)?,
            Self::Station(i) => stats
                .pack
                .assemble(camp::stations().get(i).ok_or("error.recipe")?)?,
            Self::Forge(i, basic) => {
                stats.forge(i, basic)?;
                super::tool(i).item
            }
            Self::Tailor(layer, i) if i < 4 => {
                stats.tailor(layer, i)?;
                layer.item(i)
            }
            Self::Tailor(..) => return Err("error.recipe"),
        };
        Ok((item, 1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Block::*;
    #[test]
    fn boards_shortcut_matches_the_selected_species_then_uses_remaining_logs() {
        let mut stats = Stats::default();
        for b in [Wood, Birch, Spruce, Spruce] {
            stats.pack.insert(b, 1);
        }
        stats.pick(Spruce);
        for expected in [SprucePlanks, SprucePlanks, Planks, BirchPlanks] {
            let job = Job::boards(&stats).unwrap();
            assert_eq!(job.make(&mut stats, None), Ok((expected, 4)));
            stats.pick(expected);
        }
        assert_eq!(Job::boards(&stats), Err("error.materials"));
    }

    #[test]
    fn stations_are_buildable_by_hand_and_unlock_only_their_own_recipes() {
        let mut stats = Stats::default();
        for (b, n) in [
            (Planks, 16),
            (Pebble, 4),
            (Flint, 1),
            (Stone, 9),
            (Stick, 2),
            (Rope, 10),
            (Leaves, 12),
        ] {
            stats.pack.insert(b, n);
        }
        assert_eq!(Job::Forge(1, true).make(&mut stats, None), Ok((Axe, 1)));
        for (i, key) in [ToolBench, Armorer].into_iter().enumerate() {
            assert_eq!(Job::Station(i).make(&mut stats, None), Ok((key, 1)));
            assert_eq!(stats.pack.count(key), 1);
        }
        let tools = Some(Station::Tools);
        let armor = Some(Station::Armor);
        let before = stats.pack;
        for job in [Job::Material(5), Job::Material(11), Job::Forge(0, false)] {
            for at in [None, armor] {
                assert_eq!(job.make(&mut stats, at), Err("craft.need_tools"));
                assert_eq!(stats.pack, before);
            }
        }
        assert_eq!(Job::Material(5).make(&mut stats, tools), Ok((PickHead, 1)));
        assert_eq!(
            Job::Forge(0, false).make(&mut stats, tools),
            Ok((Pickaxe, 1))
        );
        for at in [None, tools] {
            for layer in Layer::ALL {
                let before = stats.pack;
                assert_eq!(
                    Job::Tailor(layer, 0).make(&mut stats, at),
                    Err("craft.need_armor")
                );
                assert_eq!(stats.pack, before);
            }
        }
        assert_eq!(
            Job::Tailor(Layer::Cloth, 0).make(&mut stats, armor),
            Ok((Cap, 1))
        );
        assert_eq!(
            Job::Tailor(Layer::Iron, 7).make(&mut stats, armor),
            Err("error.recipe")
        );
    }

    #[test]
    fn creative_armor_and_hand_shortcuts_are_independent_of_stations() {
        let mut s = Stats {
            creative: true,
            ..Default::default()
        };
        assert_eq!(
            Job::Tailor(Layer::Iron, 0).make(&mut s, None),
            Ok((IronHelm, 1))
        );
        assert_eq!(Job::Station(0).make(&mut s, None), Err("error.recipe"));
        for i in [0, 1, 2, 3, 4, 10] {
            assert_eq!(Job::Material(i).station(), None);
        }
        for i in [5, 6, 7, 8, 9, 11] {
            assert_eq!(Job::Material(i).station(), Some(Station::Tools));
        }
    }
}
