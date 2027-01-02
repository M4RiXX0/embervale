//! Wire messages are independent of save paths, backup history and other
//! players' private profiles. TCP preserves the order of column replacements.
use super::*;
use crate::{
    impact::Feedback,
    target::Aim,
    world::{Forest, MAX_Y, MIN_Y},
};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hello {
    pub version: u16,
    pub id: u64,
    pub instance: u64,
    pub look: Look,
    pub language: crate::i18n::Language,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Avatar {
    pub id: u64,
    pub look: Look,
    pub eye: Vec3,
    pub player: Player,
    swim: player::Swim,
    pub gear: Gear,
    pub backpack: Option<Block>,
    pub lantern: f32,
    pub fallen: bool,
    pub held: Option<(Block, bool)>,
    pub strike: Option<f32>,
    pub mining: bool,
    pub returning: f32,
}
impl Avatar {
    pub(super) fn new(id: u64, look: Look, tf: &Transform, player: &Player, s: &Session) -> Self {
        Self {
            id,
            look,
            eye: tf.translation,
            player: player.clone(),
            swim: player.swim,
            gear: s.stats.gear,
            backpack: s.stats.pack.backpack(),
            lantern: s.encounter.magic.light,
            fallen: s.death.is_some(),
            held: s.stats.in_hand(),
            strike: s.encounter.strike.map(|a| a.phase),
            mining: s.mining.is_some(),
            returning: s.returning,
        }
    }
}
/// Small presentation payload shared by the local link and decoded LAN states.
pub(crate) struct PlayerView {
    pub avatars: Vec<Avatar>,
    pub aim: Aim,
    pub open: Option<Open>,
    pub feedback: Vec<Feedback>,
}

#[derive(Resource, Default)]
pub(crate) struct LocalLink {
    // Never accepted over the network. Only a local owner can request pause.
    pub pause: bool,
    pub input: Input,
    pub look: Look,
    pub view: Option<PlayerView>,
}
type Column = BTreeMap<i32, Option<Block>>;
#[derive(Serialize, Deserialize)]
pub struct State {
    pub acknowledged: u64,
    baseline: bool,
    settings: Settings,
    columns: Vec<(IVec2, Column)>,
    // Hinges move without sending forest state or rebuilding the terrain.
    fixtures: Vec<(IVec3, Option<crate::world::fixtures::Fixture>)>,
    // Ownership and ore depletion only change on terrain edits. Timers for
    // fruit and saplings are simulated exclusively on the server.
    terrain: Option<(Vec<IVec3>, Forest)>,
    falling: Vec<(crate::world::DownTree, f32)>,
    sun: SolarTime,
    stats: Stats,
    eye: Vec3,
    player: Player,
    // These drive the wake and animation, but do not belong in a save.
    swim: player::Swim,
    sprinting: bool,
    death: Option<Death>,
    returning: f32,
    navigation: navigation::Navigation,
    explored: Option<exploration::Survey>,
    hearths: Vec<(IVec3, camp::Hearth)>,
    chest: Option<(IVec3, Chest)>,
    encounter: crate::life::Encounter,
    message: String,
    mining: Option<(IVec3, f32)>,
    pub aim: Aim,
    pub open: Option<Open>,
    pub feedback: Vec<Feedback>,
    pub avatars: Vec<Avatar>,
}
impl State {
    pub(super) fn capture(frame: &mut Frame<'_>, g: &mut Guest, avatars: &[Avatar]) -> Self {
        let w = &*frame.world;
        g.remember_changes(w);
        let baseline = g.pending_columns.is_none();
        let columns: Vec<_> = if let Some(pending) = &mut g.pending_columns {
            pending
                .drain()
                .map(|p| (p, w.edits.get(&p).cloned().unwrap_or_default()))
                .collect()
        } else {
            g.pending_columns = Some(default());
            w.edits.iter().map(|(p, c)| (*p, c.clone())).collect()
        };
        let s = &mut g.session;
        s.exchange_shared(frame.session);
        let data = Self {
            acknowledged: g.pawn.input.sequence,
            baseline,
            settings: w.settings,
            terrain: (baseline || !columns.is_empty())
                .then(|| (w.depleted.iter().copied().collect(), w.forest.for_mesh())),
            columns,
            fixtures: if baseline {
                w.fixtures.iter().map(|(&p, &f)| (p, Some(f))).collect()
            } else {
                g.pending_fixtures
                    .drain()
                    .map(|p| (p, w.fixtures.get(&p).copied()))
                    .collect()
            },
            falling: w
                .forest
                .down
                .iter()
                .map(|tree| (tree.clone(), tree.age))
                .collect(),
            sun: frame.sun.clone(),
            stats: s.stats.clone(),
            eye: g.tf.translation,
            player: g.player.clone(),
            swim: g.player.swim,
            sprinting: s.stats.sprinting,
            death: s.death,
            returning: s.returning,
            navigation: s.navigation,
            explored: baseline.then(|| s.exploration.snapshot()),
            hearths: s.hearths.iter().map(|(p, h)| (*p, *h)).collect(),
            // Menus and the target hint both require a clear line of sight.
            // Nearby warehouses must not inflate every 20 Hz snapshot.
            chest: if s.chests.is_empty() {
                None
            } else {
                inventory::focused(w, &g.tf)
                    .filter(|(_, b)| b.chest())
                    .and_then(|(p, _)| Some((p, *s.chests.get(&p)?)))
            },
            encounter: s.encounter.clone(),
            message: s.message.render(g.pawn.language()),
            mining: s.mining,
            aim: g.pawn.aim.clone(),
            open: g.pawn.open.take(),
            feedback: std::mem::take(&mut g.pawn.feedback),
            avatars: avatars
                .iter()
                .filter(|a| a.id != g.entity_id)
                .cloned()
                .collect(),
        };
        s.exchange_shared(frame.session);
        data
    }
    pub fn apply(mut self, frame: &mut Frame<'_>) -> io::Result<PlayerView> {
        let bad = || io::Error::from(io::ErrorKind::InvalidData);
        let s = &mut *frame.session;
        let w = &mut *frame.world;
        let visible = |p: IVec3| {
            p.x.abs_diff(0) <= self.settings.radius.unsigned_abs() + 8
                && p.z.abs_diff(0) <= self.settings.radius.unsigned_abs() + 8
                && (MIN_Y - 8..=MAX_Y + 8).contains(&p.y)
        };
        if !self.settings.valid()
            || self.message.len() > 4096
            || self.feedback.len() > 512
            || self.feedback.iter().any(|effect| match effect {
                Feedback::Hurt(n) => !(1..=9999).contains(n),
                Feedback::Broken(pos, _) => !visible(*pos),
                Feedback::Collected(pos, stack) => {
                    !pos.is_finite() || !visible(pos.floor().as_ivec3()) || !stack.valid()
                }
            })
            || self.aim.0.is_some_and(|(p, _)| !visible(p))
            || self.mining.is_some_and(|(p, _)| !visible(p))
            || matches!(self.open,Some(Open::Chest(p)) if !visible(p))
            || matches!(self.open, Some(Open::Fire(p,kind)) if !visible(p) || !kind.fire())
            || !self
                .player
                .valid_at(self.settings, self.eye, self.stats.creative)
            || !self.swim.valid()
            || !(0.0..=RETURN_TIME).contains(&self.returning)
            || !self.sun.valid()
            || !self.stats.valid_character()
            || self.avatars.len() > MAX_GUESTS
            || self.avatars.iter().any(|a| {
                !a.look.valid()
                    || a.strike.is_some_and(|t| !(0.0..=1.).contains(&t))
                    || a.held.is_some_and(|(b, basic)| {
                        b == Block::Bedrock || basic && b.tool_index().is_none()
                    })
                    || !(0.0..=RETURN_TIME).contains(&a.returning)
                    || !a.gear.valid()
                    || a.backpack.is_some_and(|b| !b.backpack())
                    || !(0.0..=45.).contains(&a.lantern)
                    || !a.player.valid_at(self.settings, a.eye, self.stats.creative)
                    || !a.swim.valid()
            })
            || self.stats.drops.len() > crate::loot::MAX_DROPS
            || self.stats.drops.iter().any(|d| !d.valid(self.settings))
            || self.mining.is_some_and(|(_, v)| !(0.0..=1.).contains(&v))
            || self.terrain.is_some() != (self.baseline || !self.columns.is_empty())
            || self
                .falling
                .iter()
                .any(|(tree, age)| !(0.0..=1.05).contains(age) || !tree.valid(self.settings))
            || !self.encounter.valid_replica(self.settings)
            || s.menu && !self.baseline
            || !s.menu && (w.settings != self.settings || s.stats.seed != self.stats.seed)
        {
            return Err(bad());
        }
        if self.baseline {
            let old = std::mem::take(&mut w.edits);
            *w = World::generate(self.stats.seed, self.settings);
            if !s.menu {
                for p in old.keys() {
                    w.invalidate(IVec3::new(p.x, 0, p.y));
                }
            }
        }
        let canonical = |p: IVec3| self.settings.canonical(p) == Some(p);
        let mut check_fixtures = self.baseline || !self.fixtures.is_empty();
        for (p, col) in self.columns {
            let pos = IVec3::new(p.x, 0, p.y);
            if !canonical(pos)
                || col
                    .iter()
                    .any(|(y, b)| !(MIN_Y + 1..=MAX_Y).contains(y) || *b == Some(Block::Bedrock))
            {
                return Err(bad());
            }
            let has_fixture = |c: &Column| c.values().flatten().any(|b| b.chest() || b.hinged());
            check_fixtures |= has_fixture(&col) || w.edits.get(&p).is_some_and(has_fixture);
            if col.is_empty() {
                w.edits.remove(&p);
            } else {
                w.edits.insert(p, col);
            }
            w.invalidate(pos);
        }
        if check_fixtures {
            w.fixture_revision = w.fixture_revision.wrapping_add(1);
            let mut seen = HashSet::new();
            for (p, pose) in self.fixtures {
                if !canonical(p) || !w.editable(p) || !seen.insert(p) {
                    return Err(bad());
                }
                if let Some(f) = pose {
                    w.fixtures.insert(p, f);
                } else {
                    w.fixtures.remove(&p);
                }
            }
            if !w.valid_fixtures() {
                return Err(bad());
            }
        }
        if let Some((depleted, forest)) = self.terrain {
            w.depleted = depleted.into_iter().collect();
            w.forest = forest;
            if w.depleted.iter().any(|p| !canonical(*p) || !w.editable(*p)) || !w.valid_forest() {
                return Err(bad());
            }
        }
        w.forest.down = self
            .falling
            .into_iter()
            .map(|(mut tree, age)| {
                tree.age = age;
                tree
            })
            .collect();
        // Another pawn may have removed the targeted tree later in this tick.
        self.aim.1 = self.aim.1.filter(|(i, _)| *i < w.forest.down.len());
        if !self.stats.valid_crops(w)
            || !self.navigation.valid(w)
            || self.chest.as_ref().is_some_and(|(p, c)| {
                !canonical(*p)
                    || !w.editable(*p)
                    || !c.valid()
                    || !w
                        .block(*p)
                        .is_some_and(|b| c.matches(b) && w.fixture_root(*p, b) == Some(*p))
            })
            || self.hearths.len() > camp::MAX_ACTIVE
            || self.hearths.iter().any(|(p, h)| {
                !canonical(*p)
                    || !w.editable(*p)
                    || !h.valid()
                    || !w.block(*p).is_some_and(Block::fire)
            })
        {
            return Err(bad());
        }
        if let Some(survey) = self.explored {
            if !exploration::Exploration::valid(self.settings, &survey) {
                return Err(bad());
            }
            if s.menu {
                s.exploration = exploration::Exploration::restore(survey);
                s.navigation.flag = self.navigation.flag;
            }
        }
        *frame.sun = self.sun;
        *frame.player = self.player;
        frame.player.swim = self.swim;
        for a in &mut self.avatars {
            a.player.swim = a.swim;
        }
        frame.tf.translation = self.eye;
        frame.tf.rotation = frame.player.rotation();
        s.settings = self.settings;
        s.death = self.death;
        s.returning = self.returning;
        s.paused = false;
        s.stats = self.stats;
        s.stats.sprinting = self.sprinting;
        s.hearths = self.hearths.into_iter().collect();
        s.chests.clear();
        s.chests.extend(self.chest);
        s.encounter = self.encounter;
        s.mining = self.mining;
        s.navigation.home = self.navigation.home;
        s.navigation.grave = self.navigation.grave;
        if !self.message.is_empty() {
            s.notify(self.message);
        }
        Ok(PlayerView {
            avatars: self.avatars,
            aim: self.aim,
            open: self.open,
            feedback: self.feedback,
        })
    }
}
