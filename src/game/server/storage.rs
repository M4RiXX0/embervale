//! Only the server opens world files. Guests never supply a path or a save.
use super::*;
impl Server {
    pub fn open(frame: &mut Frame<'_>, create: bool, look: Look, locale: &Locale) -> Option<Self> {
        let s = &mut *frame.session;
        let world = &mut *frame.world;
        let sun = &mut *frame.sun;
        let tf = &mut *frame.tf;
        let player = &mut *frame.player;
        let lease = match crate::library::claim(&s.file) {
            Ok(file) => file,
            Err(error) => {
                s.notify(crate::i18n::Message::FileError(error.to_string()));
                return None;
            }
        };
        if create == s.file.exists() {
            s.notify("save.changed");
            return None;
        }
        let file = s.file.clone();
        match Save::read(&file) {
            Ok((data, map)) => {
                *world = map;
                s.settings = world.settings;
                s.shared = data.shared;
                s.guests = data.guests;
                s.chests = data
                    .chests
                    .into_iter()
                    .map(|(xyz, c)| (IVec3::from_array(xyz), c))
                    .collect();
                s.hearths = data
                    .hearths
                    .into_iter()
                    .map(|(xyz, h)| (IVec3::from_array(xyz), h))
                    .collect();
                s.navigation = data.navigation;
                s.exploration = exploration::Exploration::restore(data.explored);
                s.stats = data.stats;
                if !s.unattended {
                    s.stats.adapt(look.race);
                }
                *player = data.player;
                *sun = data.sun;
                tf.translation = Vec3::from_array(data.pos);
                s.notify("save.loaded");
            }
            Err(e) if create && e.kind() == std::io::ErrorKind::NotFound => {
                s.guests.clear();
                s.chests.clear();
                s.hearths.clear();
                s.navigation = default();
                s.exploration = default();
                let seed = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .subsec_nanos();
                *world = World::generate(seed, s.settings);
                s.stats = Stats {
                    seed,
                    race: look.race,
                    creative: s.stats.creative,
                    ..default()
                };
                s.stats.restore();
                s.stats.init_hotbar();
                *player = Player::default();
                *sun = SolarTime::running();
                tf.translation = world.spawn();
                if !s.save(world, tf.translation, player, sun) {
                    return None;
                }
            }
            Err(e) => {
                error!("{}: {e}", file.display());
                s.notify("save.read_failed");
                return None;
            }
        }
        s.encounter = default();
        s.death = None;
        s.returning = 0.;
        s.damage = 0;
        s.paused = true;

        let mut server = Self::new(locale);
        server.lease = Some(lease);
        Some(server)
    }

    pub fn checkpoint(&self, frame: &mut Frame<'_>, manual: bool) -> bool {
        let s = &mut *frame.session;
        // A guest may build over the saved eye of the absent owner.
        if !s.present()
            && player::collides(frame.world, frame.tf.translation, frame.player.lowering())
        {
            frame.tf.translation = s.navigation.respawn(frame.world);
            *frame.player = default();
        }
        if !s.paused {
            s.elapsed += frame.time.delta_secs();
        }
        s.poll_save();
        if manual {
            return s.save(frame.world, frame.tf.translation, frame.player, frame.sun);
        }
        if s.elapsed >= 30. {
            s.autosave(frame.world, frame.tf.translation, frame.player, frame.sun);
        }
        false
    }
}
