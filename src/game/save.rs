//! Save schema, validation, migrations and atomic file replacement.
use super::*;
use crate::{
    player,
    world::{MAX_Y, MIN_Y},
};
use std::{
    fs,
    io::{self, Write},
    path::Path,
};
const MAX_BYTES: usize = 64 * 1024 * 1024;
pub(super) const SAVE_VERSION: u8 = 15;
#[derive(Serialize, Deserialize)]
pub(super) struct Save {
    pub(super) version: u8,
    #[serde(default)]
    pub(super) depleted: Vec<[i32; 3]>,
    #[serde(default)]
    pub(super) chests: Vec<([i32; 3], Chest)>,
    pub(super) stats: Stats,
    pub(super) pos: [f32; 3],
    pub(super) player: Player,
    pub(super) sun: SolarTime,
    #[serde(default)]
    pub(super) settings: Option<Settings>,
    #[serde(default)]
    pub(super) edits: Vec<([i32; 3], Option<Block>)>,
    #[serde(default)]
    pub(super) blocks: Vec<([i32; 3], Block)>,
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
        if save.version < 14 && save.stats.level() >= 3 {
            save.stats.spell = crate::magic::Spell::Heal;
        }
        let pools = save.stats.pools();
        let (max_hp, max_mp) = if save.version < 8 {
            (20, 100)
        } else {
            (pools.hp, pools.mp)
        };
        let eye = Vec3::from_array(save.pos);
        let (floor, ceiling) = if save.version < 15 {
            (-128, 256)
        } else {
            (MIN_Y, MAX_Y)
        };
        let bad = || io::Error::other("Nieprawidlowy zapis");
        if !matches!(save.version, 1..=SAVE_VERSION)
            || (save.version != 1 && !save.blocks.is_empty())
            || (save.version == 1 && (!save.edits.is_empty() || save.blocks.len() > 64 * 64 * 48))
            || save.stats.spell.level() > save.stats.level()
            || !save.stats.valid_training()
            || (save.version < 13 && save.stats.training != Training::default())
            || !save.stats.pack.valid()
            || save.stats.guard >= 100
            || !save.stats.gear.valid()
            || (save.version < 11 && !save.stats.gear.legacy_valid())
            || (save.version < 9 && (save.stats.gear != Gear::default() || save.stats.guard != 0))
            || (save.version >= 9 && !empty_armor(&save.stats.armor))
            || save.stats.selected >= DIGITS.len()
            || (0..5).any(|i| {
                save.stats.legacy_uses(i)
                    > if save.stats.crude[i] {
                        max_tool_durability(true)
                    } else {
                        max_tool_durability(false)
                    }
            })
            || save.stats.gaps.0[0] >= save.stats.gaps.0[1]
            || save.stats.gaps.0[1] >= DIGITS.len()
            || !Block::LEGACY.iter().all(|b| save.stats.belt.0.contains(b))
            || !(1..=max_hp).contains(&save.stats.hp)
            || !(0.0..=max_mp as f32).contains(&save.stats.mana.0)
            || save.stats.bag.iter().any(|&v| v > 10000000)
            || !eye.is_finite()
            || !(floor as f32..=ceiling as f32 + 4.).contains(&eye.y)
            || !save.player.valid()
            || !save.sun.valid()
            || (save.player.flying && !save.stats.creative)
        {
            return Err(bad());
        }
        if save.version < 9 {
            save.stats
                .gear
                .migrate(std::mem::take(&mut save.stats.armor));
        }
        if save.version < 11 {
            save.stats.gear.convert_wardrobe();
        }
        let legacy = save.version == 1;
        let settings = if legacy {
            Settings {
                radius: 32,
                wrap: false,
            }
        } else {
            save.settings.ok_or_else(bad)?
        };
        if !settings.valid() {
            return Err(bad());
        }
        if save.version < 3 {
            save.stats.migrate();
        }
        if (save.version < 7 && !save.stats.crops.is_empty())
            || save.stats.drops.len() > crate::loot::MAX_DROPS
            || !save.stats.drops.iter().all(|d| d.valid(settings))
        {
            return Err(bad());
        }
        let mut world = World::generate(save.stats.seed, settings);
        for &xyz in &save.depleted {
            let p = IVec3::from_array(xyz);
            if save.version < 9
                || !(floor + 1..=ceiling).contains(&p.y)
                || !world.editable(p)
                || settings.canonical(p) != Some(p)
                || !world.has_iron(p)
            {
                return Err(bad());
            }
            world.depleted.insert(p);
        }
        if legacy {
            let mut old = std::collections::HashMap::new();
            for (xyz, b) in save.blocks.drain(..) {
                let p = IVec3::from_array(xyz);
                if !b.placeable()
                    || !(0..48).contains(&p.y)
                    || settings.canonical(p).is_none()
                    || old.insert(p, b).is_some()
                {
                    return Err(bad());
                }
            }
            world.import_legacy(&old).ok_or_else(bad)?;
            if player::collides(&world, eye, save.player.crouched) {
                save.pos = world.spawn().to_array();
                save.player = Player::default();
            }
        } else {
            if !save.blocks.is_empty() {
                return Err(bad());
            }
            for (xyz, b) in save.edits.drain(..) {
                let p = IVec3::from_array(xyz);
                if (b.is_some_and(|b| !b.placeable())
                    && !(b == Some(Block::Tuft) && save.stats.remaining(p).is_some()))
                    || !(floor + 1..=ceiling).contains(&p.y)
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
            }
            if save.version < 5 {
                world.migrate_surface();
            }
            let r = settings.radius as f32;
            if !(-r..r).contains(&eye.x)
                || !(-r..r).contains(&eye.z)
                || player::collides(&world, eye, save.player.crouched)
            {
                return Err(bad());
            }
        }
        let mut seen = std::collections::HashSet::new();
        for &(xyz, ref chest) in &save.chests {
            let pos = IVec3::from_array(xyz);
            let r = settings.radius;
            if save.version < 4
                || !(-r..r).contains(&pos.x)
                || !(-r..r).contains(&pos.z)
                || !world.editable(pos)
                || world.block(pos) != Some(Block::Chest)
                || !seen.insert(xyz)
                || !chest.valid()
            {
                return Err(bad());
            }
        }
        if !save.stats.valid_crops(&world) {
            return Err(bad());
        }
        save.stats.refill_tools();
        save.stats.refill_gear();
        Ok((save, world))
    }
}
// Keep a single writer per session. A foreground save drains the old task
// before capturing the latest state, so an older snapshot cannot win a race.
fn commit(file: &Path, original_version: Option<u8>, data: Save) -> io::Result<()> {
    let encoded = data.encode()?;
    drop(data);
    fs::create_dir_all(
        file.parent()
            .ok_or_else(|| io::Error::other("Missing save directory"))?,
    )?;
    if let Some(version) = original_version {
        backup(file, version)?;
    }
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
    fn snapshot(&self, world: &World, eye: Vec3, player: &Player, sun: &SolarTime) -> Save {
        Save {
            version: SAVE_VERSION,
            depleted: world.depleted.iter().map(|p| p.to_array()).collect(),
            chests: self
                .chests
                .iter()
                .filter(|(_, c)| c.used() > 0)
                .map(|(pos, c)| (pos.to_array(), *c))
                .collect(),
            settings: Some(world.settings),
            blocks: vec![],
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
        let version = self.original_version;
        self.pending_save =
            Some(bevy::tasks::IoTaskPool::get().spawn(async move { commit(&file, version, data) }));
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
        let result = commit(
            &self.file,
            self.original_version,
            self.snapshot(world, eye, player, sun),
        );
        self.saved(result)
    }
    fn saved(&mut self, result: io::Result<()>) -> bool {
        match result {
            Ok(()) => {
                self.original_version = None;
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
pub(super) fn backup(file: &Path, version: u8) -> io::Result<()> {
    let bytes = crate::paths::read_limited(file, MAX_BYTES)?;
    for i in 0..1000 {
        let name = file.with_extension(format!("v{version}-{i}.bak"));
        match fs::File::create_new(&name) {
            Ok(mut out) => {
                out.write_all(&bytes)?;
                return out.sync_all();
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                if fs::symlink_metadata(&name)
                    .is_ok_and(|m| m.is_file() && m.len() == bytes.len() as u64)
                    && crate::paths::read_limited(&name, MAX_BYTES)? == bytes
                {
                    return Ok(());
                }
            }
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::other("Brak miejsca na kolejną kopię zapisu"))
}
