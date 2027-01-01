//! Save schema, validation and atomic file replacement.
use super::*;
use crate::{
    player,
    world::{MAX_Y, MIN_Y},
};
use std::{fs, io, path::Path};
const MAX_BYTES: usize = 64 * 1024 * 1024;
pub(super) const SAVE_VERSION: u8 = 18;
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Save {
    pub(super) version: u8,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(super) shared: bool,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub(super) guests: std::collections::BTreeMap<u64, server::Profile>,
    #[serde(default)]
    pub(super) scaling_xp: bool,
    #[serde(default)]
    pub(super) biomes: bool,
    #[serde(default)]
    pub(super) ranges: bool,
    #[serde(default)]
    pub(super) highlands: bool,
    #[serde(default)]
    pub(super) wide_biomes: bool,
    #[serde(default)]
    pub(super) lush_meadows: bool,
    #[serde(default)]
    pub(super) wild_spawn: bool,
    pub(super) forest: crate::world::Forest,
    pub(super) depleted: Vec<[i32; 3]>,
    pub(super) chests: Vec<([i32; 3], Chest)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) hearths: Vec<([i32; 3], camp::Hearth)>,
    #[serde(default)]
    pub(super) navigation: navigation::Navigation,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) explored: exploration::Survey,
    pub(super) stats: Stats,
    pub(super) pos: [f32; 3],
    pub(super) player: Player,
    pub(super) sun: SolarTime,
    pub(super) settings: Settings,
    pub(super) edits: Vec<([i32; 3], Option<Block>)>,
}
struct LimitedRon<const LIMIT: usize>(String);
impl<const LIMIT: usize> std::fmt::Write for LimitedRon<LIMIT> {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        if text.len() > LIMIT - self.0.len() {
            return Err(std::fmt::Error);
        }
        self.0.push_str(text);
        Ok(())
    }
}
#[test]
fn serialization_limit_counts_bytes_before_appending() {
    use std::fmt::Write as _;
    let mut out = LimitedRon::<4>(String::new());
    out.write_str("ą").unwrap();
    assert!(out.write_str("abc").is_err());
    out.write_str("bc").unwrap();
    assert_eq!(out.0, "ąbc");
}
impl Save {
    fn encode(&self) -> io::Result<String> {
        let mut out = LimitedRon::<MAX_BYTES>(String::new());
        ron::ser::to_writer(&mut out, self).map_err(io::Error::other)?;
        Ok(out.0)
    }
    #[cfg(test)]
    pub(super) fn write(&self, path: &Path) -> io::Result<()> {
        crate::paths::replace(path, self.encode()?.as_bytes())
    }
    pub(super) fn read(path: &Path) -> io::Result<(Self, World)> {
        let mut save: Self = ron::de::from_bytes(&crate::paths::read_limited(path, MAX_BYTES)?)
            .map_err(io::Error::other)?;
        // Preserve the old level and its fractional progress before validating
        // learned talents, attribute budgets, spells and resource pools.
        if !save.scaling_xp {
            let old = u32::try_from(save.stats.xp).map_err(io::Error::other)?;
            save.stats.xp = Stats::migrate_flat_xp(old);
            save.scaling_xp = true;
        }
        let eye = Vec3::from_array(save.pos);
        let bad = || io::Error::other("Nieprawidlowy zapis");
        if save.version != SAVE_VERSION
            || !save.stats.valid_character()
            || !eye.is_finite()
            || !(MIN_Y as f32..=MAX_Y as f32 + 4.).contains(&eye.y)
            || !save.player.valid()
            || !save.sun.valid()
            || (save.player.flying && !save.stats.creative)
        {
            return Err(bad());
        }
        let settings = save.settings;
        if !settings.valid() {
            return Err(bad());
        }
        if save.stats.drops.len() > crate::loot::MAX_DROPS
            || !save.stats.drops.iter().all(|d| d.valid(settings))
        {
            return Err(bad());
        }
        let mut world = World::generate(save.stats.seed, settings);
        use crate::world::Generator;
        world.generator = match (
            save.biomes,
            save.ranges,
            save.highlands,
            save.wide_biomes,
            save.lush_meadows,
        ) {
            (false, false, false, false, false) => Generator::Legacy,
            (true, false, false, false, false) => Generator::Biomes,
            (true, true, false, false, false) => Generator::Ranges,
            (true, true, true, false, false) => Generator::Highlands,
            (true, true, true, true, false) => Generator::BroadOriginal,
            (true, true, true, true, true) => Generator::Broad,
            _ => return Err(bad()),
        };
        if save.wild_spawn {
            if world.generator != Generator::Broad {
                return Err(bad());
            }
            world.generator = Generator::Wild;
        }
        save.stats.legacy_terrain = world.generator == Generator::Legacy;
        if save.stats.legacy_terrain {
            save.stats.needs = default();
        }
        for &xyz in &save.depleted {
            let p = IVec3::from_array(xyz);
            if !(MIN_Y + 1..=MAX_Y).contains(&p.y)
                || !world.editable(p)
                || settings.canonical(p) != Some(p)
                || !world.has_iron(p)
            {
                return Err(bad());
            }
            world.depleted.insert(p);
        }
        let mut waterweeds = Vec::new();
        for (xyz, b) in save.edits.drain(..) {
            let p = IVec3::from_array(xyz);
            if (b.is_some_and(|b| {
                !b.placeable() && !(b.gather() && (save.stats.creative || b.sapling() || b.flora()))
            }) && !(b == Some(Block::Tuft) && save.stats.remaining(p).is_some()))
                || !(MIN_Y + 1..=MAX_Y).contains(&p.y)
                || !world.editable(p)
                || settings.canonical(p) != Some(p)
                || world
                    .edits
                    .entry(p.xz())
                    .or_default()
                    .insert(p.y, b)
                    .is_some()
            {
                return Err(bad());
            }
            if b == Some(Block::Waterweed) {
                waterweeds.push(p);
            }
        }
        // Support may appear later in the edit list, especially after digging.
        if waterweeds
            .into_iter()
            .any(|p| !world.supports_gatherable(p, Block::Waterweed))
        {
            return Err(bad());
        }
        let r = settings.radius as f32;
        if !(-r..r).contains(&eye.x)
            || !(-r..r).contains(&eye.z)
            || player::collides(&world, eye, save.player.lowering())
        {
            return Err(bad());
        }
        let mut seen = std::collections::HashSet::new();
        for &(xyz, ref chest) in &save.chests {
            let pos = IVec3::from_array(xyz);
            let r = settings.radius;
            if !(-r..r).contains(&pos.x)
                || !(-r..r).contains(&pos.z)
                || !world.editable(pos)
                || world.block(pos) != Some(Block::Chest)
                || !seen.insert(xyz)
                || !chest.valid()
            {
                return Err(bad());
            }
        }
        if !save.navigation.valid(&world)
            || save.hearths.len() > camp::MAX_ACTIVE
            || !exploration::Exploration::valid(settings, &save.explored)
        {
            return Err(bad());
        }
        for &(xyz, hearth) in &save.hearths {
            let pos = IVec3::from_array(xyz);
            if settings.canonical(pos) != Some(pos)
                || !world.editable(pos)
                || !world.block(pos).is_some_and(Block::fire)
                || !seen.insert(xyz)
                || !hearth.valid()
            {
                return Err(bad());
            }
        }
        world.forest = std::mem::take(&mut save.forest);
        for tree in &mut world.forest.down {
            tree.settle();
        }
        if save.guests.len() > server::MAX_PROFILES
            || save
                .guests
                .iter()
                .any(|(id, profile)| *id == 0 || !profile.valid(&world, &save.stats))
            || !world.valid_forest()
            || !save.stats.valid_crops(&world)
        {
            return Err(bad());
        }
        Ok((save, world))
    }
}
// Keep a single writer per session. A foreground save drains the old task
// before capturing the latest state, so an older snapshot cannot win a race.
fn commit(file: &Path, data: Save) -> io::Result<()> {
    let encoded = data.encode()?;
    drop(data);
    fs::create_dir_all(
        file.parent()
            .ok_or_else(|| io::Error::other("Missing save directory"))?,
    )?;
    if file.try_exists()? {
        let old = crate::paths::read_limited(file, MAX_BYTES)?;
        if old == encoded.as_bytes() {
            return Ok(());
        }
        let slots: [_; 3] =
            std::array::from_fn(|i| file.with_extension(format!("prev{}.bak", i + 1)));
        // Do not rotate identical consecutive snapshots. Copy oldest first;
        // the live file is untouched if writing any generation fails.
        if !slots[0].try_exists()? || crate::paths::read_limited(&slots[0], MAX_BYTES)? != old {
            for i in (1..slots.len()).rev() {
                if slots[i - 1].try_exists()? {
                    crate::paths::replace(
                        &slots[i],
                        &crate::paths::read_limited(&slots[i - 1], MAX_BYTES)?,
                    )?;
                }
            }
            crate::paths::replace(&slots[0], &old)?;
        }
    }
    crate::paths::replace(file, encoded.as_bytes())
}
impl Session {
    pub(super) fn snapshot(
        &self,
        world: &World,
        eye: Vec3,
        player: &Player,
        sun: &SolarTime,
    ) -> Save {
        Save {
            version: SAVE_VERSION,
            shared: self.shared,
            guests: self.guests.clone(),
            scaling_xp: true,
            biomes: world.generator != crate::world::Generator::Legacy,
            ranges: world.generator.ranges(),
            highlands: world.generator.highlands(),
            wide_biomes: world.generator.wide_biomes(),
            lush_meadows: world.generator.lush_meadows(),
            wild_spawn: world.generator == crate::world::Generator::Wild,
            forest: world.forest.clone(),
            depleted: world.depleted.iter().map(|p| p.to_array()).collect(),
            hearths: self
                .hearths
                .iter()
                .map(|(p, h)| (p.to_array(), *h))
                .collect(),
            chests: self
                .chests
                .iter()
                .filter(|(_, c)| c.used() > 0)
                .map(|(pos, c)| (pos.to_array(), *c))
                .collect(),
            navigation: self.navigation,
            explored: self.exploration.snapshot(),
            settings: world.settings,
            stats: self.stats.clone(),
            pos: eye.to_array(),
            player: player.clone(),
            sun: sun.clone(),
            edits: world
                .edits
                .iter()
                .flat_map(|(q, col)| col.iter().map(move |(&y, &b)| ([q.x, y, q.y], b)))
                .collect(),
        }
    }
    pub(super) fn poll_save(&mut self) {
        if let Some(task) = self.pending_save.as_mut()
            && let Some(result) = bevy::tasks::futures::check_ready(task)
        {
            self.pending_save = None;
            self.saved(result);
        }
    }
    pub(super) fn autosave(&mut self, world: &World, eye: Vec3, player: &Player, sun: &SolarTime) {
        if self.pending_save.is_some() {
            return;
        }
        self.elapsed = 0.;
        let data = self.snapshot(world, eye, player, sun);
        let file = self.file.clone();
        self.pending_save =
            Some(bevy::tasks::IoTaskPool::get().spawn(async move { commit(&file, data) }));
    }
    pub(super) fn save(
        &mut self,
        world: &World,
        eye: Vec3,
        player: &Player,
        sun: &SolarTime,
    ) -> bool {
        self.elapsed = 0.;
        if let Some(task) = self.pending_save.take() {
            self.saved(bevy::tasks::block_on(task));
        }
        let result = commit(&self.file, self.snapshot(world, eye, player, sun));
        self.saved(result)
    }
    fn saved(&mut self, result: io::Result<()>) -> bool {
        match result {
            Ok(()) => {
                self.notify("save.saved");
                true
            }
            Err(e) => {
                error!("Zapis: {e}");
                self.notify("save.failed");
                false
            }
        }
    }
}
