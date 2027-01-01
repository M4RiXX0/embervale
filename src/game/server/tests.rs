use super::*;
use crate::{game::inventory::Order, i18n::Language, network::discovery::Browser};
use std::net::{Ipv4Addr, TcpStream};
struct Scene {
    session: Session,
    world: World,
    sun: SolarTime,
    tf: Transform,
    player: Player,
    time: Time,
}
impl Scene {
    fn new() -> Self {
        let world = World::generate(
            123,
            Settings {
                radius: 64,
                wrap: true,
            },
        );
        let mut time = Time::default();
        time.advance_by(Duration::from_secs_f32(0.025));
        let mut stats = Stats {
            seed: 123,
            creative: true,
            ..default()
        };
        stats.restore();
        stats.init_hotbar();
        Self {
            tf: Transform::from_translation(world.spawn()),
            world,
            sun: SolarTime::running(),
            player: default(),
            time,
            session: Session {
                slot: 1,
                title: "Górska dolina".to_owned(),
                stats,
                ..default()
            },
        }
    }
    fn frame(&mut self) -> Frame<'_> {
        Frame {
            session: &mut self.session,
            world: &mut self.world,
            sun: &mut self.sun,
            tf: &mut self.tf,
            player: &mut self.player,
            time: &self.time,
        }
    }
}
fn hello(id: u64) -> Hello {
    Hello {
        version: network::VERSION,
        id,
        instance: 0,
        look: default(),
        language: Language::En,
    }
}
fn receive(link: &mut Link) -> State {
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        if let Some(state) = link.receive(network::STATE_LIMIT).unwrap() {
            return state;
        }
        assert!(Instant::now() < deadline, "no state received");
        std::thread::yield_now()
    }
}
#[test]
fn private_server_pauses_and_consumes_local_commands_once() {
    let locale = Locale::read(default());
    let mut server = Server::new(&locale);
    let mut host = Scene::new();
    server.sharing(&host.session).unwrap();
    assert!(server.listener.is_none());
    let sun = host.sun.clone();
    server.tick(&mut host.frame(), default(), &locale, default());
    assert_eq!(host.sun, sun);
    let input = Input {
        active: true,
        free: true,
        belt: Some(2),
        ..default()
    };
    server.tick(&mut host.frame(), default(), &locale, input);
    assert_ne!(host.sun, sun);
    assert_eq!(host.session.stats.selected, 2);
    assert!(server.local.input.belt.is_none());
}
#[test]
#[ignore = "uses the LAN interface and broadcast discovery"]
fn lan_discovery_join_edit_rejoin_and_revoke() {
    let locale = Locale::read(default());
    let mut server = Server::new(&locale);
    let mut host = Scene::new();
    host.session.shared = true;
    server.sharing(&host.session).unwrap();
    let port = server
        .listener
        .as_ref()
        .unwrap()
        .tcp
        .local_addr()
        .unwrap()
        .port();
    let mut browser = Browser::default();
    browser.poll().unwrap();
    let tick = |server: &mut Server, host: &mut Scene| {
        server.last = Instant::now() - INTERVAL;
        server.tick(&mut host.frame(), default(), &locale, default());
    };
    let deadline = Instant::now() + Duration::from_secs(3);
    let addr = loop {
        tick(&mut server, &mut host);
        if let Some((addr, _)) = browser
            .poll()
            .unwrap()
            .into_iter()
            .find(|(a, title)| a.port() == port && *title == host.session.title)
        {
            break addr;
        }
        assert!(Instant::now() < deadline, "UDP discovery failed");
        std::thread::yield_now();
    };
    let hello = |id| Hello {
        instance: browser.instance(addr).unwrap(),
        ..hello(id)
    };
    let connect =
        || Link::new(TcpStream::connect_timeout(&addr, Duration::from_secs(2)).unwrap()).unwrap();
    let mut stale = connect();
    let mut old = hello(8);
    old.instance = old.instance.wrapping_add(1);
    stale.send(&old, network::COMMAND_LIMIT).unwrap();
    tick(&mut server, &mut host);
    assert!(!server.connected());
    assert!(host.session.guests.is_empty());
    let mut link = connect();
    link.send(&hello(42), network::COMMAND_LIMIT).unwrap();
    link.send(
        &Input {
            active: true,
            free: true,
            belt: Some(3),
            ..default()
        },
        network::COMMAND_LIMIT,
    )
    .unwrap();
    let p = IVec3::new(1, 111, 1);
    host.world.set(p, Some(Block::Bricks));
    tick(&mut server, &mut host);
    let mut guest = Scene::new();
    guest.session.menu = true;
    let avatars = receive(&mut link)
        .apply(&mut guest.frame())
        .unwrap()
        .avatars;
    guest.session.menu = false;
    assert_eq!(avatars.len(), 1);
    assert_eq!(guest.world.block(p), Some(Block::Bricks));
    assert_eq!(guest.session.stats.selected, 3);
    assert_eq!(host.session.stats.selected, 0);
    assert_eq!(guest.sun, host.sun);
    assert!(server.connected());
    host.world.set(p, None);
    guest.world.dirty.clear();
    tick(&mut server, &mut host);
    receive(&mut link).apply(&mut guest.frame()).unwrap();
    assert_eq!(guest.world.block(p), None);
    assert!(guest.world.dirty.contains(&crate::world::chunk_of(p)));
    let mut second = connect();
    second.send(&hello(53), network::COMMAND_LIMIT).unwrap();
    tick(&mut server, &mut host);
    let mut replica = Scene::new();
    replica.session.menu = true;
    let others = receive(&mut second)
        .apply(&mut replica.frame())
        .unwrap()
        .avatars;
    assert_eq!(others.len(), 2);
    assert_eq!(replica.session.stats.selected, 0);
    assert!(!others.iter().any(|a| a.id == 42 || a.id == 53));
    drop(second);
    tick(&mut server, &mut host);
    let mut duplicate = connect();
    duplicate.send(&hello(42), network::COMMAND_LIMIT).unwrap();
    tick(&mut server, &mut host);
    assert_eq!(server.peers.len(), 1);
    drop(link);
    tick(&mut server, &mut host);
    assert!(!server.connected());
    let mut again = connect();
    again.send(&hello(42), network::COMMAND_LIMIT).unwrap();
    tick(&mut server, &mut host);
    receive(&mut again).apply(&mut guest.frame()).unwrap();
    assert_eq!(guest.session.stats.selected, 3);
    let file = std::env::temp_dir().join(format!("ember-lan-{}.ron", std::process::id()));
    host.session
        .snapshot(&host.world, host.tf.translation, &host.player, &host.sun)
        .write(&file)
        .unwrap();
    let (saved, _) = Save::read(&file).unwrap();
    assert!(saved.shared);
    assert_eq!(saved.guests[&42].stats.selected, 3);
    std::fs::remove_file(file).unwrap();
    host.session.shared = false;
    server.sharing(&host.session).unwrap();
    assert!(!server.connected() && server.listener.is_none());
    assert!(again.receive::<State>(network::STATE_LIMIT).is_err());
    assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_err());
}
#[test]
fn reject_invalid_join_and_commands() {
    let mut host = Scene::new();
    let mut h = hello(42);
    h.version += 1;
    assert!(Guest::join(h, &host.frame(), &[]).is_err());
    let mut h = hello(42);
    h.look.colors[0] = usize::MAX;
    assert!(Guest::join(h, &host.frame(), &[]).is_err());
    assert!(
        !Input {
            motion: Vec2::NAN,
            ..default()
        }
        .valid()
    );
    assert!(
        !Input {
            belt: Some(9),
            ..default()
        }
        .valid()
    );
    let p = IVec3::new(5, 80, 5);
    for order in [
        Order::Item(usize::MAX, false, true, None, None),
        Order::Chest(p, Some(true)),
        Order::Select(99),
    ] {
        order.apply(
            &mut host.session,
            &host.world,
            &host.tf,
            &Locale::read(default()),
        );
    }
    assert!(host.session.chests.is_empty());
    assert_eq!(host.session.stats.selected, 0);
}

#[test]
fn simultaneous_chest_withdrawals_never_duplicate_items() {
    let mut host = Scene::new();
    host.session.stats.creative = false;
    host.session.stats.pack = default();
    let chest = IVec3::new(0, 200, -3);
    host.world.set(chest, Some(Block::Chest));
    let mut contents = Chest::default();
    contents.0[0][0] = Some(Stack {
        block: Block::Dirt,
        count: 7,
        condition: None,
    });
    host.session.chests.insert(chest, contents);
    let mut a = Guest::join(hello(1), &host.frame(), &[]).unwrap();
    let mut b = Guest::join(hello(2), &host.frame(), &[]).unwrap();
    let sun = host.sun.clone();
    for g in [&mut a, &mut b] {
        g.tf.translation = Vec3::new(0.5, 200.5, 0.5);
        g.pawn.input.orders.push(Order::Chest(chest, Some(false)));
        g.tick(&mut host.frame(), default());
    }
    assert_eq!(a.session.stats.pack.count(Block::Dirt), 7);
    assert_eq!(b.session.stats.pack.count(Block::Dirt), 0);
    assert_eq!(host.session.stats.pack.count(Block::Dirt), 0);
    assert_eq!(host.session.chests[&chest].used(), 0);
    assert_eq!(host.sun, sun);
    let rejoined = Guest::join(hello(1), &host.frame(), &[]).unwrap();
    assert_eq!(rejoined.session.stats.pack.count(Block::Dirt), 7);
    assert!(
        rejoined
            .session
            .exploration
            .known(host.world.settings, IVec2::ZERO)
    );
}

#[test]
fn guest_edits_are_authoritative_and_replicate_to_other_players() {
    let mut host = Scene::new();
    let mut a = Guest::join(hello(1), &host.frame(), &[]).unwrap();
    let mut b = Guest::join(hello(2), &host.frame(), &[]).unwrap();
    a.entity_id = 1;
    b.entity_id = 2;
    let pos = IVec3::new(0, 200, -3);
    host.world.set(pos, Some(Block::Bricks));
    host.world.replica_changes = Some(default());
    let mut replica = Scene::new();
    replica.session.menu = true;
    let sync = |host: &mut Scene, b: &mut Guest, replica: &mut Scene| {
        let state = State::capture(&mut host.frame(), b, &[]);
        let bytes = ron::to_string(&state).unwrap();
        let data: State = ron::from_str(&bytes).unwrap();
        data.apply(&mut replica.frame()).unwrap();
        replica.session.menu = false;
    };
    sync(&mut host, &mut b, &mut replica);
    assert_eq!(replica.world.block(pos), Some(Block::Bricks));
    a.tf.translation = Vec3::new(0.5, 200.5, 0.5);
    a.pawn.input = Input {
        active: true,
        free: true,
        clicks: 1,
        ..default()
    };
    a.tick(&mut host.frame(), default());
    assert_eq!(host.world.block(pos), None);
    sync(&mut host, &mut b, &mut replica);
    assert_eq!(replica.world.block(pos), None);
    assert_eq!(host.session.stats.selected, 0);
}

#[test]
fn slow_reader_catches_up_without_repeating_the_world() {
    let mut host = Scene::new();
    let mut guest = Guest::join(hello(1), &host.frame(), &[]).unwrap();
    let mut replica = Scene::new();
    replica.session.menu = true;
    let p = IVec3::new(1, 200, 1);
    host.world.set(p, Some(Block::Bricks));
    host.world.replica_changes = Some(default());
    State::capture(&mut host.frame(), &mut guest, &[])
        .apply(&mut replica.frame())
        .unwrap();
    replica.session.menu = false;
    for (pos, block) in [
        (p, None),
        (p + IVec3::X, Some(Block::Stone)),
        (p + IVec3::X, Some(Block::Dirt)),
    ] {
        host.world.set(pos, block);
        guest.remember_changes(&host.world);
        host.world.replica_changes.as_mut().unwrap().clear();
    }
    assert_eq!(guest.pending_columns.as_ref().unwrap().len(), 2);
    host.world.set(p + IVec3::Z, Some(Block::Planks));
    let delta = State::capture(&mut host.frame(), &mut guest, &[]);
    let wire = ron::to_string(&delta).unwrap();
    assert!(wire.contains("baseline:false"));
    let delta: State = ron::from_str(&wire).unwrap();
    delta.apply(&mut replica.frame()).unwrap();
    assert!(guest.pending_columns.unwrap().is_empty());
    assert_eq!(replica.world.edits, host.world.edits);
}

#[test]
fn corrupt_guest_does_not_replace_a_valid_world() {
    let mut host = Scene::new();
    let mut g = Guest::join(hello(4), &host.frame(), &[]).unwrap();
    g.tick(&mut host.frame(), default());
    let file = std::env::temp_dir().join(format!("ember-profile-{}.ron", std::process::id()));
    let mut save = host
        .session
        .snapshot(&host.world, host.tf.translation, &host.player, &host.sun);
    save.write(&file).unwrap();
    let (loaded, _) = Save::read(&file).unwrap();
    assert!(!loaded.shared);
    assert!(loaded.guests.contains_key(&4));
    save.guests.get_mut(&4).unwrap().stats.selected = 99;
    save.write(&file).unwrap();
    let bytes = std::fs::read(&file).unwrap();
    assert!(Save::read(&file).is_err());
    assert_eq!(std::fs::read(&file).unwrap(), bytes);
    std::fs::remove_file(file).unwrap();
}

#[test]
fn survival_world_advances_once_and_replicas_accept_live_wildlife() {
    let mut scene = Scene::new();
    scene.session.stats.creative = false;
    scene.session.stats.pack = default();
    let mut guest = Guest::join(hello(49), &scene.frame(), &[]).unwrap();
    let mut replica = Scene::new();
    replica.session.menu = true;
    let locale = Locale::read(Language::Pl);
    let mut host = Pawn::new(true, locale);
    let mut reference = Scene::new();
    let mut solo = Pawn::new(true, Locale::read(Language::En));
    for frame in 0..240 {
        solo.tick(&mut reference.frame(), default());
        host.tick(
            &mut scene.frame(),
            Nearby(vec![Observer::new(guest.tf, &guest.player)]),
        );
        guest.tick(&mut scene.frame(), Nearby::default());
        assert_eq!(scene.sun, reference.sun);
        if frame % 4 == 0 {
            let state = State::capture(&mut scene.frame(), &mut guest, &[]);
            let state: State = ron::from_str(&ron::to_string(&state).unwrap()).unwrap();
            state.apply(&mut replica.frame()).unwrap();
            replica.session.menu = false;
            assert_eq!(replica.tf.translation, guest.tf.translation);
            assert_eq!(replica.session.stats.hp, guest.session.stats.hp);
        }
    }
}

#[test]
fn host_and_guest_use_the_same_movement_and_inventory_rules() {
    let mut a = Scene::new();
    let mut b = Scene::new();
    let mut guest = Guest::join(hello(9), &b.frame(), &[]).unwrap();
    let mut local = Pawn::new(true, Locale::read(Language::Pl));
    guest.tf = a.tf;
    for n in 0..30 {
        let input = || Input {
            active: true,
            free: true,
            held: 1 << crate::controls::CommandKey::Forward as u32,
            taps: if n == 0 {
                1 << crate::controls::CommandKey::Fly as u32
            } else {
                0
            },
            motion: Vec2::new(3., 1.),
            orders: vec![Order::Select(2)],
            ..default()
        };
        local.input = input();
        guest.pawn.input = input();
        local.tick(&mut a.frame(), default());
        guest.tick(&mut b.frame(), default());
        assert_eq!(a.tf, guest.tf);
        assert_eq!(a.session.stats.pack, guest.session.stats.pack);
        assert_eq!(a.session.stats.selected, guest.session.stats.selected);
    }
    assert!(a.player.flying);
    assert!(a.tf.translation.distance(a.world.spawn()) > 2.);
    assert_eq!(b.session.stats.selected, 0);
}

#[test]
fn legacy_and_shared_world_settings_do_not_leak_between_sessions() {
    let mut scene = Scene::new();
    let file = std::env::temp_dir().join(format!("ember-shared-{}.ron", std::process::id()));
    let mut save = scene.session.snapshot(
        &scene.world,
        scene.tf.translation,
        &scene.player,
        &scene.sun,
    );
    let original = ron::to_string(&save).unwrap();
    assert!(!original.contains("shared:") && !original.contains("guests:"));
    scene.session.file = file.clone();
    let locale = Locale::read(default());
    for shared in [true, false, true] {
        save.shared = shared;
        save.write(&file).unwrap();
        let server = Server::open(&mut scene.frame(), false, default(), &locale).unwrap();
        assert_eq!(scene.session.shared, shared);
        assert!(!server.connected());
        assert!(server.listener.is_none());
    }
    std::fs::remove_file(file).unwrap();
}
