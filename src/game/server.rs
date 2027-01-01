//! Shared simulation for local and dedicated servers. The local
//! client lends its view buffers for the frame, avoiding terrain copies.
pub mod dedicated;
mod protocol;
mod simulation;
mod storage;
use super::*;
use crate::{
    avatar::Look,
    i18n::Locale,
    network::{self, Link, discovery::Listener},
    player,
};
pub(crate) use protocol::{Avatar, Hello, LocalLink, PlayerView, State};
use simulation::Pawn;
pub(crate) use simulation::{Frame, Input, Mode, Nearby, Observer, Open, Response};
use std::{
    collections::{BTreeMap, HashSet},
    io,
    time::{Duration, Instant},
};
pub const MAX_PROFILES: usize = 128;
const MAX_GUESTS: usize = 7;
const INTERVAL: Duration = Duration::from_millis(50);

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    stats: Stats,
    eye: Vec3,
    player: Player,
    navigation: navigation::Navigation,
    #[serde(default)]
    explored: exploration::Survey,
}
impl Profile {
    pub(super) fn valid(&self, w: &World, host: &Stats) -> bool {
        let s = &self.stats;
        let r = w.settings.radius as f32;
        self.eye.is_finite()
            && (-r..r).contains(&self.eye.x)
            && (-r..r).contains(&self.eye.z)
            && (crate::world::MIN_Y as f32..=crate::world::MAX_Y as f32 + 4.).contains(&self.eye.y)
            && self.player.valid()
            && (!self.player.flying || s.creative)
            && s.creative == host.creative
            && s.seed == host.seed
            && s.drops.is_empty()
            && s.crops.is_empty()
            && s.valid_character()
            && self.navigation.valid(w)
            && exploration::Exploration::valid(w.settings, &self.explored)
    }
}
struct Guest {
    id: u64,
    entity_id: u64,
    look: Look,
    pawn: Pawn,
    tf: Transform,
    player: Player,
    session: Session,
    // None until the initial world has been queued. Afterwards only remember
    // column coordinates, so a slow reader cannot build a queue of snapshots.
    pending_columns: Option<HashSet<IVec2>>,
}
impl Guest {
    fn join(hello: Hello, frame: &Frame<'_>, occupied: &[Vec3]) -> io::Result<Self> {
        let s = &frame.session;
        if hello.version != network::VERSION
            || !hello.look.valid()
            || hello.id == 0
            || s.guests.len() >= MAX_PROFILES && !s.guests.contains_key(&hello.id)
        {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let mut profile = s.guests.get(&hello.id).cloned().unwrap_or_else(|| {
            let mut stats = Stats {
                seed: s.stats.seed,
                race: hello.look.race,
                creative: s.stats.creative,
                ..default()
            };
            stats.restore();
            stats.init_hotbar();
            Profile {
                stats,
                eye: player::guest_spawn(frame.world, occupied),
                player: default(),
                navigation: default(),
                explored: default(),
            }
        });
        profile.stats.legacy_terrain = s.stats.legacy_terrain;
        profile.stats.adapt(hello.look.race);
        if player::collides(frame.world, profile.eye, profile.player.lowering()) {
            profile.eye = player::guest_spawn(frame.world, occupied);
            profile.player = default();
        }
        Ok(Self {
            id: hello.id,
            entity_id: 0,
            look: hello.look,
            pawn: Pawn::new(false, Locale::cached(hello.language)),
            tf: Transform::from_translation(profile.eye).with_rotation(profile.player.rotation()),
            player: profile.player,
            session: Session {
                stats: profile.stats,
                navigation: profile.navigation,
                exploration: exploration::Exploration::restore(profile.explored),
                settings: frame.world.settings,
                ..default()
            },
            pending_columns: None,
        })
    }
    fn remember_changes(&mut self, world: &World) {
        if let (Some(pending), Some(changed)) = (&mut self.pending_columns, &world.replica_changes)
        {
            pending.extend(changed);
        }
    }
    fn tick(&mut self, host: &mut Frame<'_>, nearby: Nearby) {
        let s = &mut self.session;
        s.notice -= host.time.delta_secs();
        if s.notice <= 0. {
            s.message.clear();
        }
        s.exchange_shared(host.session);
        self.pawn.tick(
            &mut Frame {
                session: s,
                tf: &mut self.tf,
                player: &mut self.player,
                world: host.world,
                sun: host.sun,
                time: host.time,
            },
            nearby,
        );
        s.exchange_shared(host.session);
        let revision = s.exploration.revision;
        s.exploration.visit(
            host.world.settings,
            self.tf.translation.floor().as_ivec3().xz(),
        );
        let explored = if revision == s.exploration.revision
            && let Some(old) = host.session.guests.get_mut(&self.id)
        {
            std::mem::take(&mut old.explored)
        } else {
            s.exploration.snapshot()
        };
        host.session.guests.insert(
            self.id,
            Profile {
                stats: s.stats.clone(),
                player: self.player.clone(),
                eye: self.tf.translation,
                navigation: s.navigation,
                explored,
            },
        );
    }
}
fn clear_missing_homes(frame: &mut Frame<'_>) {
    let s = &mut *frame.session;
    for profile in s.guests.values_mut() {
        if profile
            .navigation
            .home
            .is_some_and(|p| frame.world.block(IVec3::from_array(p)) != Some(Block::Hearth))
        {
            profile.navigation.home = None;
        }
    }
}
impl Session {
    fn exchange_shared(&mut self, other: &mut Self) {
        use std::mem::swap;
        swap(&mut self.stats.crops, &mut other.stats.crops);
        swap(&mut self.stats.drops, &mut other.stats.drops);
        swap(&mut self.chests, &mut other.chests);
        swap(&mut self.hearths, &mut other.hearths);
        self.encounter.exchange_population(&mut other.encounter);
    }
}
struct Connection {
    link: Link,
    guest: Option<Guest>,
    since: Instant,
    last_input: Instant,
    instance: u64,
}
impl Connection {
    fn poll(
        &mut self,
        frame: &Frame<'_>,
        ids: &mut Vec<u64>,
        occupied: &mut Vec<Vec3>,
        next: &mut u64,
    ) -> io::Result<()> {
        self.link.flush()?;
        if self.guest.is_none() {
            if self.since.elapsed() > Duration::from_secs(5) {
                return Err(io::ErrorKind::TimedOut.into());
            }
            let Some(hello) = self.link.receive::<Hello>(network::COMMAND_LIMIT)? else {
                return Ok(());
            };
            if hello.instance != self.instance
                || ids.contains(&hello.id)
                || ids.len() >= MAX_GUESTS
                || !frame.session.guests.contains_key(&hello.id)
                    && frame.session.guests.len()
                        + ids
                            .iter()
                            .filter(|id| !frame.session.guests.contains_key(id))
                            .count()
                        >= MAX_PROFILES
            {
                return Err(io::ErrorKind::PermissionDenied.into());
            }
            let mut guest = Guest::join(hello, frame, occupied)?;
            *next += 1;
            guest.entity_id = *next;
            occupied.push(guest.tf.translation);
            ids.push(guest.id);
            self.guest = Some(guest);
        }
        let guest = self.guest.as_mut().unwrap();
        for _ in 0..16 {
            let Some(input) = self.link.receive::<Input>(network::COMMAND_LIMIT)? else {
                break;
            };
            if !input.valid() {
                return Err(io::ErrorKind::InvalidData.into());
            }
            self.last_input = Instant::now();
            guest.pawn.input.merge(input);
            if !guest.pawn.input.valid() {
                return Err(io::ErrorKind::InvalidData.into());
            }
        }
        // Never keep walking or digging for the full disconnect timeout.
        if self.last_input.elapsed() > Duration::from_millis(400) {
            guest.pawn.input.active = false;
        }
        Ok(())
    }
}
#[derive(Resource)]
pub struct Server {
    lease: Option<std::fs::File>,
    next: u64,
    pub bind_failed: bool,
    local: Pawn,
    listener: Option<Listener>,
    peers: Vec<Connection>,
    last: Instant,
    avatars: Vec<Avatar>,
}
impl Server {
    pub fn new(locale: &Locale) -> Self {
        Self {
            lease: None,
            next: 0,
            bind_failed: false,
            local: Pawn::new(true, locale.clone()),
            listener: None,
            peers: default(),
            last: Instant::now(),
            avatars: default(),
        }
    }
    fn sharing(&mut self, s: &Session) -> io::Result<()> {
        if !s.shared {
            self.listener = None;
            self.peers.clear();
            self.avatars.clear();
        } else if self.listener.is_none() {
            self.listener = Some(Listener::bind()?);
        }
        Ok(())
    }
    pub fn connected(&self) -> bool {
        self.peers.iter().any(|c| c.guest.is_some())
    }
    pub fn tick(
        &mut self,
        frame: &mut Frame<'_>,
        look: Look,
        locale: &Locale,
        input: Input,
        pause: bool,
    ) {
        if let Err(e) = self.sharing(frame.session) {
            warn!("LAN: {e}");
            frame.session.shared = false;
            self.bind_failed = true;
        }
        self.local.locale(locale);
        self.local.input = input;
        if let Some(listener) = &self.listener {
            if self.peers.len() < MAX_GUESTS + 4 {
                listener.advertise(&locale.world_title(frame.session.slot, &frame.session.title));
                for _ in self.peers.len()..MAX_GUESTS + 4 {
                    let Ok((stream, addr)) = listener.tcp.accept() else {
                        break;
                    };
                    if network::discovery::local(addr)
                        && let Ok(link) = Link::new(stream)
                    {
                        self.peers.push(Connection {
                            link,
                            guest: None,
                            since: Instant::now(),
                            last_input: Instant::now(),
                            instance: listener.instance,
                        });
                    }
                }
            }
            let mut ids: Vec<_> = self
                .peers
                .iter()
                .filter_map(|p| Some(p.guest.as_ref()?.id))
                .collect();
            let mut occupied: Vec<_> = frame
                .session
                .present()
                .then_some(frame.tf.translation)
                .into_iter()
                .collect();
            occupied.extend(self.peers.iter().filter_map(|p| {
                p.guest
                    .as_ref()
                    .filter(|g| g.session.present())
                    .map(|g| g.tf.translation)
            }));
            self.peers.retain_mut(|p| {
                p.poll(frame, &mut ids, &mut occupied, &mut self.next)
                    .is_ok()
            });
        }
        let multiplayer = self.connected();
        frame.session.paused = pause && !multiplayer && !frame.session.unattended;
        if !multiplayer {
            frame.world.replica_changes = None;
            self.avatars.clear();
            if !frame.session.paused {
                self.local.tick(frame, Nearby::default());
            }
            clear_missing_homes(frame);
            return;
        }
        frame
            .world
            .replica_changes
            .get_or_insert_with(Default::default);
        let mut bodies: Vec<_> = self
            .peers
            .iter()
            .filter_map(|p| p.guest.as_ref())
            .map(|g| g.session.present().then(|| Observer::new(g.tf, &g.player)))
            .collect();
        self.local
            .tick(frame, Nearby(bodies.iter().flatten().copied().collect()));
        let mut avatars = Vec::with_capacity(bodies.len() + 1);
        if !frame.session.unattended {
            avatars.push(Avatar::new(0, look, frame.tf, frame.player, frame.session));
        }
        for (i, g) in self
            .peers
            .iter_mut()
            .filter_map(|p| p.guest.as_mut())
            .enumerate()
        {
            let others = bodies
                .iter()
                .enumerate()
                .filter_map(|(j, body)| {
                    if i == j {
                        frame
                            .session
                            .present()
                            .then(|| Observer::new(*frame.tf, frame.player))
                    } else {
                        *body
                    }
                })
                .collect();
            g.tick(frame, Nearby(others));
            bodies[i] = g.session.present().then(|| Observer::new(g.tf, &g.player));
            avatars.push(Avatar::new(
                g.entity_id,
                g.look,
                &g.tf,
                &g.player,
                &g.session,
            ));
        }
        self.avatars = avatars.iter().filter(|a| a.id != 0).cloned().collect();
        clear_missing_homes(frame);
        let repair = |nav: &mut navigation::Navigation| {
            if nav
                .home
                .is_some_and(|p| frame.world.block(IVec3::from_array(p)) != Some(Block::Hearth))
            {
                nav.home = None;
            }
        };
        repair(&mut frame.session.navigation);

        for g in self.peers.iter_mut().filter_map(|p| p.guest.as_mut()) {
            repair(&mut g.session.navigation);
        }
        if self.last.elapsed() < INTERVAL {
            return;
        }
        self.last = Instant::now();
        // Capture sequentially while borrowing the shared world. RON encoding
        // and non-blocking writes are independent per guest. Join this batch
        // before the next tick to preserve order without a second send queue.
        let pool = bevy::tasks::ComputeTaskPool::try_get()
            .filter(|pool| self.peers.len() > 1 && pool.thread_num() > 1);
        let snapshots = self.peers.iter_mut().filter_map(|p| {
            let g = p.guest.as_mut()?;
            if !p.link.idle() {
                g.remember_changes(frame.world);
                return None;
            }
            Some((g.id, &mut p.link, State::capture(frame, g, &avatars)))
        });
        let send = |(id, link, state): (u64, &mut Link, State)| {
            link.send(&state, network::STATE_LIMIT)
                .is_err()
                .then_some(id)
        };
        let results = if let Some(pool) = pool {
            pool.scope(|scope| {
                for snapshot in snapshots {
                    scope.spawn(async move { send(snapshot) });
                }
            })
        } else {
            snapshots.map(send).collect()
        };
        if results.iter().any(Option::is_some) {
            self.peers.retain(|p| {
                p.guest
                    .as_ref()
                    .is_none_or(|g| !results.contains(&Some(g.id)))
            });
        }
        if let Some(changes) = &mut frame.world.replica_changes {
            changes.clear();
        }
    }
}

/// Embedded server adapter. The schedule runs even when the host is in a
/// menu, so LAN discovery, connections and other players remain responsive.
#[allow(clippy::too_many_arguments)]
pub(crate) fn drive(
    mut server: ResMut<Server>,
    mut link: ResMut<LocalLink>,
    mut session: ResMut<Session>,
    mut world: ResMut<World>,
    mut sun: ResMut<SolarTime>,
    mut pawn: Single<(&mut Transform, &mut Player)>,
    time: Res<Time>,
    locale: Res<Locale>,
) {
    let (tf, player) = &mut *pawn;
    let mut frame = Frame {
        session: &mut session,
        world: &mut world,
        sun: &mut sun,
        tf,
        player,
        time: &time,
    };
    server.tick(
        &mut frame,
        link.look,
        &locale,
        std::mem::take(&mut link.input),
        link.pause,
    );
    link.view = Some(PlayerView {
        avatars: std::mem::take(&mut server.avatars),
        aim: server.local.aim.clone(),
        open: server.local.open.take(),
        feedback: std::mem::take(&mut server.local.feedback),
    });
}

#[cfg(test)]
mod tests;
