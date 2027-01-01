//! Window/input adapter and replica presentation. Only an embedded server
//! can run simulation systems. LAN clients send commands and receive views.
use crate::{
    avatar::Look,
    controls::{ACTIONS, Controls},
    game::{
        Session,
        server::{Avatar, Frame, Hello, Input, LocalLink, Open, PlayerView, State},
    },
    i18n::Locale,
    impact::Feedback,
    lighting::SolarTime,
    menu::{Menu, Page},
    network::{self, Link, discovery::Browser},
    player::Player,
    target::Aim,
    world::World,
};
use bevy::{
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    prelude::*,
    window::CursorOptions,
};
use std::{
    io,
    sync::{Mutex, mpsc},
    time::{Duration, Instant},
};

#[derive(Resource, Default)]
pub struct Client {
    freeze_look: bool,
    browser: Browser,
    instance: u64,
    connecting: Option<Mutex<mpsc::Receiver<io::Result<Link>>>>,
    remote: Option<Link>,
    pub(crate) avatars: Vec<Avatar>,
    pub ready: bool,
    pub lost: bool,
    last: Option<Instant>,
    pending: Input,
    // Apply mouse look immediately, then replay only unacknowledged movement.
    sequence: u64,
    rotations: std::collections::VecDeque<(u64, Vec2)>,
}
fn identity() -> io::Result<u64> {
    let file = "lan-id";
    match crate::paths::read_config(crate::paths::data().join(file)) {
        Ok(s) => s
            .trim()
            .parse()
            .ok()
            .filter(|n| *n != 0)
            .ok_or(io::ErrorKind::InvalidData.into()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            use std::hash::BuildHasher;
            let id = std::collections::hash_map::RandomState::new()
                .hash_one(std::time::SystemTime::now())
                .max(1);
            crate::paths::settings(file, id.to_string())?;
            Ok(id)
        }
        Err(e) => Err(e),
    }
}
impl Client {
    pub fn new(freeze_look: bool) -> Self {
        Self {
            freeze_look,
            ..default()
        }
    }
    fn browse(&mut self, menu: &mut Menu, s: &mut Session, locale: &Locale) -> io::Result<()> {
        if menu.page != Page::Multiplayer {
            self.browser = default();
            self.connecting = None;
            self.remote = None;
            menu.connecting = false;
            menu.servers.clear();
            menu.join = None;
            return Ok(());
        }
        if !menu.connecting {
            if let Some(addr) = menu.join.take() {
                if let Some((_, title)) = menu.servers.iter().find(|(a, _)| *a == addr) {
                    self.instance = self.browser.instance(addr).ok_or(io::ErrorKind::NotFound)?;
                    s.title = title.clone();
                    self.connecting = Some(Mutex::new(network::connect(addr)));
                    menu.connecting = true;
                }
            } else {
                match self.browser.poll() {
                    Ok(list) => {
                        menu.servers = list;
                        menu.clamp_servers();
                    }
                    Err(_) => s.notify("lan.error"),
                }
            }
        }
        if let Some(rx) = &mut self.connecting {
            match rx.get_mut().unwrap().try_recv() {
                Ok(result) => {
                    let mut link = result?;
                    link.send(
                        &Hello {
                            version: network::VERSION,
                            id: identity()?,
                            instance: self.instance,
                            look: menu.look,
                            language: locale.language,
                        },
                        network::COMMAND_LIMIT,
                    )?;
                    self.remote = Some(link);
                    self.connecting = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    return Err(io::ErrorKind::ConnectionAborted.into());
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        Ok(())
    }
    fn exchange(
        &mut self,
        frame: &mut Frame<'_>,
        input: Input,
        view: &mut Output<'_, '_>,
    ) -> io::Result<()> {
        let Some(link) = &mut self.remote else {
            return Ok(());
        };
        link.flush()?;
        if input.active && input.free {
            frame.player.turn(input.motion);
            frame.tf.rotation = frame.player.rotation();
        }
        self.pending.merge(input);
        if self
            .last
            .is_none_or(|t| t.elapsed() >= Duration::from_millis(16))
        {
            self.sequence += 1;
            self.pending.sequence = self.sequence;
            if self.pending.motion != Vec2::ZERO {
                if self.rotations.len() >= 1024 {
                    return Err(io::ErrorKind::TimedOut.into());
                }
                self.rotations
                    .push_back((self.sequence, self.pending.motion));
            }
            link.send(&std::mem::take(&mut self.pending), network::COMMAND_LIMIT)?;
            self.last = Some(Instant::now());
        }
        for _ in 0..4 {
            let Some(state) = link.receive::<State>(network::STATE_LIMIT)? else {
                break;
            };
            let ack = state.acknowledged;
            let received = state.apply(frame)?;
            while self
                .rotations
                .front()
                .is_some_and(|(sequence, _)| *sequence <= ack)
            {
                self.rotations.pop_front();
            }
            for (_, motion) in &self.rotations {
                frame.player.turn(*motion);
            }
            frame.player.turn(self.pending.motion);
            frame.tf.rotation = frame.player.rotation();
            view.update(&mut self.avatars, received);
            if frame.session.menu {
                self.ready = true;
                self.browser = default();
                break;
            }
        }
        Ok(())
    }
}
#[derive(bevy::ecs::system::SystemParam)]
pub struct Devices<'w> {
    controls: Res<'w, Controls>,
    keys: Res<'w, ButtonInput<KeyCode>>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    motion: Res<'w, AccumulatedMouseMotion>,
    wheel: Res<'w, AccumulatedMouseScroll>,
    spells: Res<'w, crate::magic::Wheel>,
}
impl Devices<'_> {
    fn capture(&self, s: &Session, m: &mut Menu, cursor: &CursorOptions) -> Input {
        let mut input = Input {
            orders: std::mem::take(&mut m.requests),
            respawn: std::mem::take(&mut m.respawn),
            ..default()
        };
        if s.menu || s.death.is_some() || cursor.visible || m.wait_release {
            return input;
        }
        input.active = true;
        input.free = crate::magic::free_input(&self.spells);
        input.motion = self.motion.delta;
        input.scroll = self.wheel.delta.y;
        input.ctrl = self
            .keys
            .any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);

        for (i, (action, _, _)) in ACTIONS.iter().enumerate() {
            input.held |= u32::from(self.controls.down(&self.keys, *action)) << i;
            input.taps |= u32::from(self.controls.tap(&self.keys, *action)) << i;
        }
        input.belt = self.controls.belt_key(&self.keys);
        for (i, b) in [MouseButton::Left, MouseButton::Right, MouseButton::Middle]
            .into_iter()
            .enumerate()
        {
            input.mouse |= u8::from(self.mouse.pressed(b)) << i;
            input.clicks |= u8::from(self.mouse.just_pressed(b)) << i;
        }
        input
    }
}
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct Output<'w, 's> {
    menu: ResMut<'w, Menu>,
    cursor: Single<'w, 's, &'static mut CursorOptions>,
    aim: ResMut<'w, Aim>,
    effects: MessageWriter<'w, Feedback>,
}
impl Output<'_, '_> {
    fn update(&mut self, avatars: &mut Vec<Avatar>, view: PlayerView) {
        self.menu.players = view.avatars.len() + 1;
        *avatars = view.avatars;
        *self.aim = view.aim;
        if self.menu.page == Page::Play
            && let Some(open) = view.open
        {
            match open {
                Open::Chest(p) => self.menu.open_chest(p, &mut self.cursor),
                Open::Fire(p, kind) => self.menu.open_fire(p, kind, &mut self.cursor),
                Open::Station(k) => self.menu.open_station(k, &mut self.cursor),
            }
        }
        self.effects.write_batch(view.feedback);
    }
}
pub(crate) fn receive_local(
    mut client: ResMut<Client>,
    mut link: ResMut<LocalLink>,
    mut output: Output,
) {
    if let Some(view) = link.view.take() {
        output.update(&mut client.avatars, view);
    }
}
#[allow(clippy::too_many_arguments)]
pub fn update(
    mut client: ResMut<Client>,
    mut s: ResMut<Session>,
    mut world: ResMut<World>,
    mut sun: ResMut<SolarTime>,
    mut player: Single<(&mut Transform, &mut Player)>,
    mut link: ResMut<LocalLink>,
    locale: Res<Locale>,
    time: Res<Time>,
    devices: Devices,
    mut output: Output,
) {
    if s.menu
        && let Err(e) = client.browse(&mut output.menu, &mut s, &locale)
    {
        warn!("LAN: {e}");
        *client = default();
        output.menu.connecting = false;
        s.notify("lan.failed");
        return;
    }
    if s.menu && client.remote.is_none() {
        return;
    }
    let mut input = devices.capture(&s, &mut output.menu, &output.cursor);
    if s.remote {
        input.language = Some(locale.language);
    }
    if client.freeze_look {
        input.motion = Vec2::ZERO;
    }
    if client.remote.is_none() {
        link.pause = if s.slot == 0 {
            (output.cursor.visible || output.menu.wait_release) && s.death.is_none()
        } else {
            output.menu.requests_pause()
        };
        link.input = input;
        link.look = output.menu.look;
        return;
    }
    let (tf, player) = &mut *player;
    let mut frame = Frame {
        session: &mut s,
        tf,
        player,
        world: &mut world,
        sun: &mut sun,
        time: &time,
    };
    if let Err(e) = client.exchange(&mut frame, input, &mut output) {
        warn!("LAN: {e}");
        *client = default();
        if s.menu {
            output.menu.connecting = false;
            s.notify("lan.failed");
            *world = default();
        } else {
            client.lost = true;
            output.menu.leave = true;
        }
    }
}

mod avatars;
pub use avatars::display;
