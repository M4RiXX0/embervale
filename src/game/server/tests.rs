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
    server.tick(&mut host.frame(), default(), &locale, default(), true);
    assert_eq!(host.sun, sun);
    let input = Input {
        active: true,
        free: true,
        belt: Some(2),
        ..default()
    };
    server.tick(&mut host.frame(), default(), &locale, input, false);
    assert_ne!(host.sun, sun);
    assert_eq!(host.session.stats.selected, 2);
    assert!(server.local.input.belt.is_none());
}

#[test]
fn inventory_does_not_freeze_gravity_or_metabolism_but_blocks_movement_keys() {
    let locale = Locale::read(default());
    let mut scene = Scene::new();
    scene.session.stats.creative = false;
    let mut server = Server::new(&locale);
    scene.tf.translation.y += 3.;
    let eye = scene.tf.translation;
    let sun = scene.sun.clone();
    let hydration = scene.session.stats.needs.hydration;
    let input = Input {
        active: false,
        held: 1 << crate::controls::CommandKey::Forward as u32,
        orders: vec![Order::Select(2)],
        ..default()
    };
    server.tick(&mut scene.frame(), default(), &locale, input, false);
    assert_eq!(scene.session.stats.selected, 2);
    assert_eq!(eye.xz(), scene.tf.translation.xz());
    assert!(scene.tf.translation.y < eye.y);
    assert!(scene.session.stats.needs.hydration < hydration);
    assert_ne!(scene.sun, sun);
    let before = scene.tf;
    let fuel = scene.session.stats.needs.hydration;
    server.tick(&mut scene.frame(), default(), &locale, default(), true);
    assert_eq!(scene.tf, before);
    assert_eq!(scene.session.stats.needs.hydration, fuel);
}

#[test]
fn dedicated_tick_has_no_owner_and_can_checkpoint_a_blocked_owner_position() {
    let mut scene = Scene::new();
    let locale = Locale::read(default());
    let mut server = Server::new(&locale);
    scene.session.unattended = true;
    scene.session.stats.creative = false;
    scene.session.stats.pack = default();
    let sun = scene.sun.clone();
    let hydration = scene.session.stats.needs.hydration;
    let eye = scene.tf.translation;
    server.tick(&mut scene.frame(), default(), &locale, default(), true);
    assert!(!scene.session.paused && !scene.session.present());
    assert_ne!(scene.sun, sun);
    assert_eq!(scene.session.stats.needs.hydration, hydration);
    assert_eq!(scene.tf.translation, eye);
    assert!(server.avatars.is_empty());
    scene.world.set(eye.floor().as_ivec3(), Some(Block::Bricks));
    let path = std::env::temp_dir().join(format!("ember-owner-{}.ron", std::process::id()));
    scene.session.file = path.clone();
    assert!(server.checkpoint(&mut scene.frame(), true));
    let (save, _) = Save::read(&path).unwrap();
    assert_ne!(save.pos, eye.to_array());
    assert_eq!(save.stats.needs.hydration, hydration);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn fatal_damage_and_return_are_authoritative_and_replicated_once() {
    use crate::impact::Feedback;
    let mut host = Scene::new();
    host.session.stats.creative = false;
    let mut guest = Guest::join(hello(15), &host.frame(), &[]).unwrap();
    let mut replica = Scene::new();
    replica.session.menu = true;
    let sync = |host: &mut Scene, g: &mut Guest, client: &mut Scene| {
        let state = State::capture(&mut host.frame(), g, &[]);
        let wire = ron::to_string(&state).unwrap();
        let state: State = ron::from_str(&wire).unwrap();
        let view = state.apply(&mut client.frame()).unwrap();
        client.session.menu = false;
        view.feedback
    };
    guest.tf.translation = Vec3::new(8.5, 85., 8.5);
    let max = guest.session.stats.hp;
    guest.session.encounter.magic.ward = 1.;
    guest.session.charge_hit(4);
    guest.tick(&mut host.frame(), default());
    assert!(sync(&mut host, &mut guest, &mut replica).is_empty());
    guest.session.charge_hit(4);
    guest.tick(&mut host.frame(), default());
    assert!(matches!(
        sync(&mut host, &mut guest, &mut replica).as_slice(),
        [Feedback::Hurt(4)]
    ));
    assert_eq!(replica.session.stats.hp, max - 4);
    guest.session.charge_hit(99);
    guest.tick(&mut host.frame(), default());
    assert!(
        matches!(sync(&mut host, &mut guest, &mut replica).as_slice(), [Feedback::Hurt(n)] if *n == max-4)
    );
    assert_eq!(replica.session.death, Some(Death::Attack));
    assert!(replica.session.navigation.grave.is_some());
    assert!(host.session.death.is_none());
    assert!(host.session.guests[&15].valid(&host.world, &host.session.stats));
    let eye = guest.tf.translation;
    for _ in 0..32 {
        guest.pawn.input.active = true;
        guest.pawn.input.orders.push(Order::Select(5));
        guest.tick(&mut host.frame(), default());
        assert_eq!(guest.tf.translation, eye);
    }
    assert!(sync(&mut host, &mut guest, &mut replica).is_empty());
    assert_eq!(replica.session.stats.selected, 0);
    assert!(!replica.session.present());
    host.world.set(eye.floor().as_ivec3(), Some(Block::Bricks));
    guest.pawn.input.respawn = true;
    guest.pawn.input.orders.push(Order::Select(3));
    guest.tick(&mut host.frame(), default());
    sync(&mut host, &mut guest, &mut replica);
    assert!(replica.session.present());
    assert_eq!(replica.session.stats.selected, 0);
    assert_eq!(replica.session.stats.hp, max);
    assert_eq!(replica.session.returning, RETURN_TIME);
    assert_ne!(replica.tf.translation, eye);
    assert!(!player::collides(
        &host.world,
        replica.tf.translation,
        replica.player.lowering()
    ));
    guest.pawn.input.respawn = true;
    guest.tick(&mut host.frame(), default());
    assert!(guest.session.returning < RETURN_TIME);
    for _ in 0..70 {
        guest.tick(&mut host.frame(), default());
    }
    assert_eq!(guest.session.returning, 0.);
}
#[test]
#[ignore = "uses the LAN interface and broadcast discovery"]
fn lan_discovery_join_edit_rejoin_and_revoke() {
    bevy::tasks::ComputeTaskPool::get_or_init(|| {
        bevy::tasks::TaskPoolBuilder::new().num_threads(2).build()
    });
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
        server.tick(&mut host.frame(), default(), &locale, default(), true);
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
    let initial_time = host.sun.clone();
    let mut stale = connect();
    let mut old = hello(8);
    old.instance = old.instance.wrapping_add(1);
    stale.send(&old, network::COMMAND_LIMIT).unwrap();
    tick(&mut server, &mut host);
    assert!(!server.connected());
    assert!(host.session.guests.is_empty());
    assert!(host.session.paused);
    assert_eq!(host.sun, initial_time);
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
    assert!(!host.session.paused);
    assert_ne!(host.sun, initial_time);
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
    // Both connections received their own update from the parallel batch.
    receive(&mut link).apply(&mut guest.frame()).unwrap();
    assert_eq!(guest.session.stats.selected, 3);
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
    assert!(host.session.paused);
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

fn gather_scene(item: Block) -> (Scene, Pawn, IVec3) {
    let mut scene = Scene::new();
    scene.session.stats.creative = false;
    scene.session.stats.pack = default();
    let pos = IVec3::new(0, 200, -3);
    scene.world.set(IVec3::new(0, 199, 0), Some(Block::Grass));
    scene.world.set(pos - IVec3::Y, Some(Block::Grass));
    scene.world.set(pos, Some(item));
    scene.tf.translation = Vec3::new(0.5, 201.62, 0.5);
    scene.player.turn(Vec2::Y * 170.);
    let pawn = Pawn::new(false, Locale::read(Language::En));
    (scene, pawn, pos)
}

fn hold_mouse(pawn: &mut Pawn, scene: &mut Scene, button: u8, frames: usize) {
    pawn.input = Input {
        active: true,
        free: true,
        clicks: button,
        mouse: button,
        ..default()
    };
    for _ in 0..frames {
        pawn.tick(&mut scene.frame(), default());
    }
}

#[test]
fn gathering_requires_sustained_input_and_cannot_use_a_weapon() {
    use Block::*;
    for (target, item, button, quantity) in [(Tuft, Tuft, 1, 1), (BlueberryBush, Blueberry, 2, 3)] {
        let (mut scene, mut pawn, pos) = gather_scene(target);
        scene
            .session
            .stats
            .pack
            .set(0, Some(crate::pack::Stack::tool(3, false, 12)));
        hold_mouse(&mut pawn, &mut scene, button, 42);
        assert_eq!(scene.world.block(pos), Some(target));
        assert!(scene.session.mining.is_none());
        assert_eq!(scene.session.stats.pack.count(item), 0);
        scene.session.stats.selected = 1;
        hold_mouse(&mut pawn, &mut scene, button, 10);
        assert!(
            scene
                .session
                .mining
                .is_some_and(|(p, v)| p == pos && (0.1..0.8).contains(&v))
        );
        hold_mouse(&mut pawn, &mut scene, 0, 1);
        assert!(scene.session.mining.is_none());
        hold_mouse(&mut pawn, &mut scene, button, 10);
        assert_eq!(scene.session.stats.pack.count(item), 0);
        hold_mouse(&mut pawn, &mut scene, button, 34);
        assert_eq!(scene.session.stats.pack.count(item), quantity);
        assert_eq!(scene.world.block(pos), (button == 2).then_some(Bush));
        assert_eq!(
            scene
                .session
                .stats
                .pack
                .get(0)
                .unwrap()
                .condition
                .unwrap()
                .left,
            12
        );
    }
}

#[test]
fn building_replaces_tufts_atomically_and_removes_crop_tracking() {
    let (mut scene, mut pawn, pos) = gather_scene(Block::Tuft);
    scene.world.set(pos, None);
    let stats = &mut scene.session.stats;
    stats.pack.insert(Block::Tuft, 1);
    stats.plant(&mut scene.world, pos).unwrap();
    stats.pack.insert(Block::Bricks, 2);
    pawn.input = Input {
        active: true,
        free: true,
        clicks: 2,
        ..default()
    };
    let body = Observer::new(Transform::from_translation(pos.as_vec3() + 0.5), &default());
    pawn.tick(&mut scene.frame(), Nearby(vec![body]));
    assert_eq!(scene.world.block(pos), Some(Block::Tuft));
    assert!(scene.session.stats.crop(pos).is_some());
    assert_eq!(scene.session.stats.pack.count(Block::Bricks), 2);
    hold_mouse(&mut pawn, &mut scene, 2, 1);
    assert_eq!(scene.world.block(pos), Some(Block::Bricks));
    assert_eq!(scene.world.block(pos + IVec3::Z), None);
    assert_eq!(scene.session.stats.pack.count(Block::Bricks), 1);
    assert!(scene.session.stats.crop(pos).is_none());
    assert!(scene.session.stats.valid_crops(&scene.world));
}

#[test]
fn right_click_opens_only_the_aimed_station_or_fire() {
    use crate::game::workshop::Station;
    for block in [
        Block::ToolBench,
        Block::Armorer,
        Block::Hearth,
        Block::Campfire,
    ] {
        let (mut scene, mut pawn, pos) = gather_scene(block);
        hold_mouse(&mut pawn, &mut scene, 2, 1);
        match pawn.open {
            Some(Open::Station(station)) => assert_eq!(Station::from_block(block), Some(station)),
            Some(Open::Fire(p, kind)) => {
                assert!(block.fire());
                assert_eq!((p, kind), (pos, block));
            }
            _ => panic!("missing panel for {block:?}"),
        }
    }
}

#[test]
fn cooking_orders_check_reach_and_preserve_the_meal_when_the_pack_is_full() {
    use crate::game::camp::{Action::*, State};
    for kind in [Block::Hearth, Block::Campfire] {
        let (mut scene, _, pos) = gather_scene(kind);
        let mut pawn = Pawn::new(true, Locale::read(Language::Pl));
        scene
            .tf
            .look_at(pos.as_vec3() + Vec3::new(0.5, 0.25, 0.5), Vec3::Y);
        scene.session.stats.selected = 8;
        scene.session.stats.pack.insert(Block::Stick, 1);
        scene.session.stats.pack.insert(Block::Venison, 1);
        let order = |scene: &mut Scene, pawn: &mut Pawn, p, a| {
            pawn.input.orders.push(Order::Fire(p, a));
            pawn.orders(&mut scene.frame());
        };
        order(&mut scene, &mut pawn, pos + IVec3::X, Add(Block::Stick));
        order(&mut scene, &mut pawn, pos, Add(Block::Venison));
        assert!(scene.session.hearths.is_empty());
        assert_eq!(scene.session.stats.pack.count(Block::Stick), 1);
        assert_eq!(scene.session.stats.pack.count(Block::Venison), 1);
        order(&mut scene, &mut pawn, pos, Add(Block::Stick));
        order(&mut scene, &mut pawn, pos, Add(Block::Venison));
        assert_eq!(scene.session.stats.pack.count(Block::Venison), 0);
        assert_eq!(scene.session.stats.pack.count(Block::Stick), 0);
        assert!(matches!(
            scene.session.hearths[&pos].state(kind),
            State::Cooking(..)
        ));
        scene.session.stats.pack.insert(
            Block::Dirt,
            u32::from(crate::pack::LIMIT) * crate::pack::SLOTS as u32,
        );
        order(&mut scene, &mut pawn, pos, Take);
        assert_eq!(scene.session.hearths[&pos].item(), Some(Block::Venison));
        scene.session.stats.pack.set(9, None);
        let eye = scene.tf.translation;
        scene.tf.translation += Vec3::Z * 10.;
        order(&mut scene, &mut pawn, pos, Take);
        assert_eq!(scene.session.hearths[&pos].item(), Some(Block::Venison));
        scene.tf.translation = eye;
        order(&mut scene, &mut pawn, pos, Take);
        order(&mut scene, &mut pawn, pos, Take);
        assert_eq!(scene.session.stats.pack.count(Block::Venison), 1);
        assert!(!scene.session.hearths[&pos].occupied());
        order(&mut scene, &mut pawn, pos, Add(Block::Venison));
        for _ in 0..490 {
            pawn.tick(&mut scene.frame(), default());
        }
        assert_eq!(scene.session.hearths[&pos].item(), Some(Block::Roast));
        order(&mut scene, &mut pawn, pos, Take);
        order(&mut scene, &mut pawn, pos, Take);
        assert_eq!(scene.session.stats.pack.count(Block::Roast), 1);
        assert_eq!(scene.session.stats.pack.count(Block::Venison), 0);
    }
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
fn solo_and_shared_world_settings_do_not_leak_between_sessions() {
    let mut scene = Scene::new();
    let root = std::env::temp_dir().join(format!("ember-shared-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let file = root.join("world-1-41.ron");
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
        let entry = crate::library::scan(&root).unwrap().pop().unwrap();
        assert_eq!(entry.change(None).unwrap_err().to_string(), "save.in_use");
        assert!(Server::open(&mut scene.frame(), false, default(), &locale).is_none());
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn fixtures_replicate_after_partial_updates_and_bag_capacity_follows_the_guest() {
    use crate::{game::inventory::Pick, pack::CHEST_START};
    let mut host = Scene::new();
    host.session.stats.creative = false;
    host.session.stats.pack = default();
    let p = IVec3::new(0, 200, -3);
    let door = p + IVec3::X * 4;
    for (at, b) in [
        (p, Block::LargeChest),
        (door, Block::OakDoor),
        (door + IVec3::X, Block::OakDoor),
    ] {
        host.world
            .place_fixture(at, b, default(), |_, _| false)
            .unwrap();
    }
    host.world.replica_changes = Some(default());
    let mut chest = Chest::new(Block::LargeChest);
    chest.0[5][8] = Some(Stack::tool(3, false, 19));
    host.session.chests.insert(p, chest);
    let mut g = Guest::join(hello(83), &host.frame(), &[]).unwrap();
    let mut replica = Scene::new();
    replica.session.menu = true;
    let sync = |host: &mut Scene, g: &mut Guest, replica: &mut Scene| {
        let state = State::capture(&mut host.frame(), g, &[]);
        let wire = ron::to_string(&state).unwrap();
        let copy: State = ron::from_str(&wire).unwrap();
        copy.apply(&mut replica.frame()).unwrap();
        replica.session.menu = false;
        host.world.fixture_changes.clear();
        host.world.replica_changes.as_mut().unwrap().clear();
        wire
    };
    g.tf.translation = Vec3::new(1.5, 200.5, 0.5);
    sync(&mut host, &mut g, &mut replica);
    assert_eq!(replica.world.fixtures, host.world.fixtures);
    assert_eq!(replica.session.chests[&p], chest);
    g.session.stats.pack.insert(Block::LargeBackpack, 1);
    let withdraw = Order::Item(
        53,
        false,
        false,
        Some(Pick::Source(CHEST_START + 53, 1)),
        Some(p),
    );
    g.pawn.input.orders = vec![withdraw, Order::Item(0, false, true, None, None), withdraw];
    g.tick(&mut host.frame(), default());
    assert_eq!(g.session.stats.pack.backpack(), Some(Block::LargeBackpack));
    assert_eq!(g.session.stats.pack.get(53), chest.0[5][8]);
    assert_eq!(host.session.chests[&p].used(), 0);
    assert!(host.world.toggle_fixture(door, |_| false));
    g.remember_changes(&host.world);
    host.world.fixture_changes.clear();
    let wire = sync(&mut host, &mut g, &mut replica);
    assert!(wire.contains("columns:[]") && wire.contains("terrain:None"));
    assert_eq!(replica.world.fixtures, host.world.fixtures);
    assert_eq!(replica.session.stats.pack, g.session.stats.pack);
    assert_eq!(replica.session.chests[&p].capacity(), 54);
    assert!(replica.world.fixtures[&door].open);
    host.world.set(door + IVec3::Y, None);
    sync(&mut host, &mut g, &mut replica);
    assert_eq!(replica.world.fixtures, host.world.fixtures);
    assert!(!replica.world.fixtures[&(door + IVec3::X)].paired);
    let rejoined = Guest::join(hello(83), &host.frame(), &[]).unwrap();
    assert_eq!(rejoined.session.stats.pack, g.session.stats.pack);
}

#[test]
fn building_opening_and_breaking_the_other_half_is_one_transaction() {
    let (mut scene, mut pawn, pos) = gather_scene(Block::Tuft);
    scene.world.set(pos + IVec3::X, Some(Block::Tuft));
    scene.session.stats.pack.insert(Block::LargeChest, 1);
    hold_mouse(&mut pawn, &mut scene, 2, 1);
    assert_eq!(scene.world.block(pos), Some(Block::LargeChest));
    assert_eq!(scene.world.block(pos + IVec3::X), Some(Block::LargeChest));
    assert_eq!(scene.session.stats.pack.count(Block::LargeChest), 0);
    scene.tf.translation.x += 1.;
    scene.world.set(IVec3::new(1, 199, 0), Some(Block::Grass));
    hold_mouse(&mut pawn, &mut scene, 2, 1);
    assert!(matches!(pawn.open,Some(Open::Chest(p)) if p==pos));
    assert_eq!(scene.session.chests[&pos].capacity(), 54);
    scene.session.chests.get_mut(&pos).unwrap().0[5][8] = Some(Stack::tool(0, true, 1));
    scene
        .session
        .stats
        .pack
        .set(0, Some(Stack::tool(1, false, 10)));
    hold_mouse(&mut pawn, &mut scene, 1, 25);
    assert_eq!(scene.world.block(pos), Some(Block::LargeChest));
    scene.session.chests.get_mut(&pos).unwrap().0[5][8] = None;
    hold_mouse(&mut pawn, &mut scene, 1, 25);
    assert!(scene.world.block(pos).is_none());
    assert!(scene.world.block(pos + IVec3::X).is_none());
    assert_eq!(scene.session.stats.pack.count(Block::LargeChest), 1);
    assert!(scene.session.chests.is_empty() && scene.world.fixtures.is_empty());
}

#[test]
fn predator_warning_then_one_authoritative_bite_on_a_stationary_player() {
    for (species, damage) in [
        (crate::life::Species::Wolf, 3),
        (crate::life::Species::Bear, 5),
    ] {
        let mut scene = Scene::new();
        scene.session.stats.creative = false;
        scene.session.stats.pack = default();
        scene.tf.translation = Vec3::new(0.5, 5.62, 0.5);
        scene
            .session
            .encounter
            .preview_wildlife(&[(species, IVec3::new(0, 4, -2), 0)]);
        let mut host = Pawn::new(true, Locale::read(Language::Pl));
        let hp = scene.session.stats.hp;
        for _ in 0..16 {
            host.tick(&mut scene.frame(), default());
        }
        assert_eq!(scene.session.stats.hp, hp);
        for _ in 0..44 {
            host.tick(&mut scene.frame(), default());
        }
        assert_eq!(scene.session.stats.hp, hp - damage, "{species:?}");
    }
}

#[test]
fn the_closest_visible_guest_gets_the_predator_warning_and_hit() {
    let mut scene = Scene::new();
    scene.session.stats.creative = false;
    scene.session.stats.pack = default();
    scene.tf.translation = Vec3::new(0.5, 5.62, 2.5);
    let mut guest = Guest::join(hello(42), &scene.frame(), &[]).unwrap();
    guest.tf.translation = Vec3::new(0.5, 5.62, 0.5);
    scene.session.encounter.preview_wildlife(&[(
        crate::life::Species::Wolf,
        IVec3::new(0, 4, -2),
        0,
    )]);
    let mut host = Pawn::new(true, Locale::read(Language::Pl));
    let hp = scene.session.stats.hp;
    let guest_hp = guest.session.stats.hp;
    let mut warned = false;
    for _ in 0..60 {
        host.tick(
            &mut scene.frame(),
            Nearby(vec![Observer::new(guest.tf, &guest.player)]),
        );
        guest.tick(&mut scene.frame(), Nearby::default());
        if matches!(
            guest.session.message,
            crate::i18n::Message::Key("reward.wolf_warning")
        ) {
            warned = true;
            assert_eq!(guest.session.stats.hp, guest_hp);
        }
        assert!(!matches!(
            scene.session.message,
            crate::i18n::Message::Key("reward.wolf_warning")
        ));
    }
    assert!(warned);
    assert_eq!(scene.session.stats.hp, hp);
    assert_eq!(guest.session.stats.hp, guest_hp - 3);
}
