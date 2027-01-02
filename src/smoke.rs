#[cfg(debug_assertions)]
pub mod lan;
use crate::player;
use bevy::prelude::*;
mod startup;
pub(crate) use startup::{configure, equip, freeze_look, survival, trained};

// A smoke run can combine multiple switches. Keep the arguments immutable
// and avoid allocating a new copy for every camera predicate on every frame.
fn args() -> impl Iterator<Item = &'static str> {
    static ARGS: std::sync::LazyLock<Vec<String>> =
        std::sync::LazyLock::new(|| std::env::args().skip(1).collect());
    ARGS.iter().map(String::as_str)
}

pub(crate) fn flag(name: &str) -> bool {
    args().any(|arg| arg == name)
}

fn any(names: &[&str]) -> bool {
    args().any(|arg| names.contains(&arg))
}

fn season_view() -> Option<usize> {
    [
        "--spring-view",
        "--summer-view",
        "--autumn-view",
        "--winter-view",
    ]
    .iter()
    .position(|name| flag(name))
}

fn hud_view() -> bool {
    any(&["--hud-view", "--welcome-view"]) || season_view().is_some()
}

// Build with ordinary player edits. This fixture never runs in a real world.
pub(crate) fn cabin(w: &mut crate::World) {
    use crate::Block::*;
    for x in -8i32..=8 {
        for z in 1i32..=11 {
            let dx = x.abs();
            let dz = (z - 6).abs();
            let edge = dx == 8 || dz == 5;
            let floor = IVec3::new(x, 4, z);
            // The new generator does not reserve a foundation for the cabin.
            for y in 4..=18 {
                let p = IVec3::new(x, y, z);
                if w.block(p).is_some() {
                    w.set(p, None);
                }
            }
            w.set(floor - IVec3::Y, Some(Grass));
            w.set(floor, Some(if edge { Slate } else { Planks }));
            let roof = 14 - dz;
            let trim = dx == 8 || dz == 0;
            w.set(
                IVec3::new(x, roof, z),
                Some(if trim { Basalt } else { Bricks }),
            );
            if edge {
                if z == 11 && (3..=5).contains(&dx) {
                    w.set(floor + IVec3::Y, Some(Dirt));
                    let flower = [Poppy, Daisy, Cornflower][(dx - 3) as usize];
                    w.set(floor + 2 * IVec3::Y, Some(flower));
                }
                continue;
            }
            if dx == 7 || dz == 4 {
                for y in 5..roof {
                    let doorway = z == 10 && dx <= 1 && y <= 7;
                    let window = (6..=7).contains(&y)
                        && ((dz == 4 && (3..=5).contains(&dx)) || (dx == 7 && dz <= 1));
                    if doorway || window || (dx == 7 && dz == 0 && y == 11) {
                        continue;
                    }
                    let wall = match (dx, dz, y) {
                        (2 | 7, 4, _) | (7, 2, _) => Spruce,
                        (_, _, 5 | 9) => Planks,
                        _ => Limestone,
                    };
                    w.set(IVec3::new(x, y, z), Some(wall));
                }
            } else {
                w.set(IVec3::new(x, roof - 1, z), Some(Planks));
            }
        }
    }
    for y in 5..=16 {
        w.set(
            IVec3::new(-5, y, 5),
            Some(if y == 16 { Basalt } else { Bricks }),
        );
    }
}

pub fn hour() -> Option<f64> {
    if !flag("--smoke-test") {
        return None;
    }
    args().find_map(|arg| match arg {
        "--shade-view" => Some(11.99999),
        "--sunset-view" => Some(17.65),
        "--night-view" => Some(19.25),
        "--nightcamp-view" | "--midnight-view" | "--wisp-view" => Some(0.),
        "--dawn-view" => Some(5.8),
        _ => None,
    })
}

pub(crate) const HOLLOW_EYE: Vec3 = Vec3::new(-63.5, 13.6, 112.5);
pub(crate) const HEARTH: IVec3 = IVec3::new(0, 4, 0);

/// Render a tooltip at the slot's actual layout position without moving the system cursor.
#[derive(Resource)]
pub struct PreviewSlot(pub usize);

pub fn camp(world: &crate::World, s: &mut crate::game::Session) {
    use crate::Block::*;
    for (block, n) in [
        (GrilledFish, 1),
        (FullWaterskin, 1),
        (Hearth, 1),
        (Venison, 2),
        (Stick, 5),
        (Roast, 1),
        (TrailMeal, 1),
        (Rope, 1),
        (BoarHide, 1),
        (Granite, 7),
        (Raspberry, 2),
        (Blueberry, 4),
        (BirchLeaves, 6),
        (Bark, 3),
        (RawHerring, 2),
        (Campfire, 1),
        (Pebble, 4),
        (Bricks, 6),
    ] {
        s.stats.pack.insert(block, n);
    }
    if any(&["--hearth-view", "--nightcamp-view", "--cooking-view"]) {
        s.stats.selected = 4;
        assert_eq!(s.use_hearth(world, HEARTH), "camp.lit");
        s.stats.selected = 3;
        assert_eq!(s.use_hearth(world, HEARTH), "camp.started");
        s.stats.selected = 4;
        assert_eq!(s.use_hearth(world, HEARTH + IVec3::X), "camp.lit");
        s.stats.selected = 1;
        if !flag("--cooking-view") {
            s.stats.pack.remove(1, 1);
        }
    }
    s.stats.needs.hydration = 37.;
    s.stats.needs.satiety = 64.;
}

// Optional close-up fixture lives only in the unsaved smoke world.
pub fn scene() -> crate::World {
    use crate::Block;
    let mut w = crate::World::generate(0, default());
    if any(&["--hearth-view", "--nightcamp-view", "--cooking-view"]) {
        for x in -2..=2 {
            for z in -2..=2 {
                let p = HEARTH + IVec3::new(x, 0, z);
                w.set(p - IVec3::Y, Some(Block::Grass));
                w.set(p, None);
                w.set(p + IVec3::Y, None);
            }
        }
        w.set(HEARTH, Some(Block::Hearth));
        w.set(HEARTH + IVec3::X, Some(Block::Campfire));
        w.set(HEARTH + IVec3::new(-1, 0, -1), Some(Block::Chest));
        w.set(HEARTH + IVec3::new(2, 0, 0), Some(Block::FallenZ));
    }
    if any(&["--fixtures-view", "--opened-view", "--boxes-view"]) {
        use crate::world::fixtures::{Facing, Fixture};
        for x in -8..=8 {
            for z in -4..=6 {
                w.set(IVec3::new(x, 49, z), Some(Block::Bricks));
                for y in 50..55 {
                    w.set(IVec3::new(x, y, z), None);
                }
            }
        }
        let mut place = |x, z, b, facing, flat| {
            w.place_fixture(
                IVec3::new(x, 50, z),
                b,
                Fixture::new(facing, flat),
                |_, _| false,
            )
            .unwrap();
        };
        use Facing::*;
        if flag("--boxes-view") {
            place(-2, 1, Block::Chest, South, false);
            place(0, 1, Block::LargeChest, South, false);
            place(-2, -1, Block::LargeChest, North, false);
            place(0, -1, Block::LargeChest, East, false);
            place(2, -1, Block::Chest, West, false);
        } else {
            place(-4, 0, Block::OakDoor, South, false);
            place(-2, 0, Block::BirchDoor, South, false);
            place(-1, 0, Block::BirchDoor, South, false);
            place(1, 0, Block::SpruceDoor, South, false);
            place(3, 0, Block::StickWindow, South, false);
            place(3, 2, Block::StickWindow, South, true);
            for (x, b) in [
                (-5, Block::Planks),
                (-3, Block::BirchPlanks),
                (0, Block::SprucePlanks),
                (2, Block::SprucePlanks),
                (4, Block::Wood),
            ] {
                for y in 50..52 {
                    w.set(IVec3::new(x, y, 0), Some(b));
                }
            }
            if flag("--opened-view") {
                for (x, z) in [(-4, 0), (-1, 0), (1, 0), (3, 0), (3, 2)] {
                    assert!(w.toggle_fixture(IVec3::new(x, 50, z), |_| false));
                }
            }
        }
    }
    if flag("--shade-view") {
        // A flat receiver isolated above moving vegetation. The canopy is
        // above the camera and crosses the first two shadow cascades.
        for x in -18..=18 {
            for z in -45..=12 {
                w.set(IVec3::new(x, 84, z), Some(Block::Sandstone));
                if (x + 2 * z).rem_euclid(5) < 3 {
                    w.set(IVec3::new(x, 94, z), Some(Block::Leaves));
                }
            }
        }
        for x in [-5, 5] {
            for z in [-22, -12, -2, 8] {
                for y in 85..=94 {
                    w.set(IVec3::new(x, y, z), Some(Block::Wood));
                }
            }
        }
    }
    if flag("--wall-view") {
        for x in -2..=2 {
            for y in 4..=8 {
                w.set(IVec3::new(x, y, 1), Some(crate::Block::Bricks));
            }
        }
    }
    if flag("--stations-view") {
        w.set(IVec3::new(0, 4, 0), Some(crate::Block::ToolBench));
        w.set(IVec3::new(1, 4, 0), Some(crate::Block::Armorer));
    }
    if flag("--cabin-view") {
        cabin(&mut w);
    }
    if hud_view() {
        w.set(IVec3::new(0, 3, -14), Some(Block::Grass));
        w.set(IVec3::new(0, 4, -14), Some(Block::RaspberryBush));
    }
    if flag("--forage-view") {
        for x in -2..=2 {
            for z in -2..=2 {
                w.set(IVec3::new(x, 6, z), Some(Block::Grass));
                w.set(IVec3::new(x, 7, z), None);
            }
        }
        w.set(IVec3::new(0, 7, -1), Some(Block::Mushroom));
        for (x, b) in [(-1, Block::Pebble), (0, Block::Flint), (1, Block::Stick)] {
            w.set(IVec3::new(x, 7, 0), Some(b));
        }
    }
    let species = flag("--species-view");
    if species || flag("--oak-view") {
        for x in -14..=14 {
            for z in -14..=14 {
                w.set(IVec3::new(x, 49, z), Some(Block::Grass));
            }
        }
        w.plant_tree(IVec3::new(0, 50, 0), Block::OakSapling)
            .unwrap();
        if species {
            w.plant_tree(IVec3::new(-8, 50, 0), Block::BirchSapling)
                .unwrap();
            w.plant_tree(IVec3::new(8, 50, 0), Block::SpruceSapling)
                .unwrap();
        }
        for _ in 0..3 {
            w.advance_forest(20., Vec3::ZERO);
        }
    }
    if flag("--windfall-view") {
        let p = IVec3::new(-4, 50, 0);
        for x in -12..=12 {
            for z in -10..=10 {
                w.set(IVec3::new(x, 49, z), Some(Block::Grass));
            }
        }
        w.plant_tree(p, Block::BirchSapling).unwrap();
        for _ in 0..3 {
            w.advance_forest(20., Vec3::ZERO);
        }
        w.fell(p + IVec3::Y, Vec3::X).unwrap();
        w.forest.down[0].settle();
    }
    if flag("--grove-view") {
        for y in 0..=7 {
            w.set(IVec3::new(-2, y, 0), Some(Block::Wood));
        }
        for x in -2i32..=2 {
            for z in -2i32..=2 {
                for y in 6..=9 {
                    if x.abs() + z.abs() <= 3 - (y - 7i32).max(0) && (x != 0 || z != 0 || y > 7) {
                        w.set(IVec3::new(x - 2, y, z), Some(Block::Leaves));
                    }
                }
            }
        }
        w.set(IVec3::new(1, 6, 2), Some(Block::Leaves));
    }
    w
}
/// Optional bounded graphical run for checking renderer initialization and frames.
#[allow(clippy::too_many_arguments)]
pub fn smoke_test(
    (mut last, mut times): (Local<Option<std::time::Instant>>, Local<Vec<f64>>),
    mut frames: Local<u32>,
    mut loading: Local<Option<std::time::Instant>>,
    chunks: Res<crate::ChunkEntities>,
    mut warm: Local<u32>,
    mut peak_missing: Local<usize>,
    mut exit: MessageWriter<AppExit>,
    mut commands: Commands,
    visible: Single<&bevy::camera::visibility::VisibleEntities, With<crate::view::Lens>>,
    (diagnostics, balance): (
        Res<bevy::diagnostic::DiagnosticsStore>,
        Res<crate::performance::Balance>,
    ),
    mut camera: Single<&mut Transform, With<player::Player>>,
    mut player: Single<&mut player::Player>,
    (mut cursor, mut keys): (
        Single<&mut bevy::window::CursorOptions>,
        ResMut<ButtonInput<KeyCode>>,
    ),
    (mut session, mut sun): (
        ResMut<crate::game::Session>,
        ResMut<crate::lighting::SolarTime>,
    ),
    mut menu: ResMut<crate::menu::Menu>,
) {
    if *frames == 0 {
        *loading = Some(std::time::Instant::now());
    }
    if chunks.ready()
        && let Some(started) = loading.take()
    {
        info!(
            "First complete mesh set: {:.1} ms, {} workers",
            started.elapsed().as_secs_f64() * 1000.,
            bevy::tasks::AsyncComputeTaskPool::get().thread_num()
        );
    }
    if *frames == 1
        && any(&[
            "--wildlife-view",
            "--wolf-view",
            "--bear-view",
            "--predators-view",
            "--charge-view",
            "--flight-view",
            "--cabin-view",
            "--panorama-view",
            "--clouds-view",
            "--mist-view",
            "--above-view",
            "--valley-view",
            "--shade-view",
            "--sunset-view",
            "--night-view",
            "--midnight-view",
            "--dawn-view",
        ])
    {
        menu.hide_hud = true;
    }
    if *frames == 1 && any(&["--workshop-view", "--forage-view"]) {
        for b in [crate::Block::Flint, crate::Block::Branch] {
            session.stats.pack.insert(b, 2);
        }
    }
    if *frames == 1 && flag("--leather-view") {
        for (b, n) in [
            (crate::Block::BearHide, 2),
            (crate::Block::WolfPelt, 1),
            (crate::Block::Rope, 2),
        ] {
            session.stats.pack.insert(b, n);
        }
    }
    if *frames == 1
        && any(&[
            "--weapons-view",
            "--tooltip-view",
            "--inventory-view",
            "--chest-view",
            "--meal-view",
        ])
    {
        for i in 0..crate::game::tool_count() {
            session
                .stats
                .pack
                .set(i, Some(crate::pack::Stack::tool(i, true, 9)));
            session
                .stats
                .pack
                .set(i + 9, Some(crate::pack::Stack::tool(i, false, 80)));
        }
        session.stats.selected = 3;
        for b in [crate::Block::Stick, crate::Block::Flint, crate::Block::Rope] {
            session.stats.pack.insert(b, 4);
        }
        use crate::Block::*;
        if flag("--chest-view") {
            let chest = session.chests.entry(IVec3::ZERO).or_default();
            chest.0[1][2] = Some(crate::pack::Stack::tool(1, true, 3));
            for (i, b) in [Birch, Bricks, Planks, Rope, Raspberry, HarePelt, RawPerch]
                .into_iter()
                .enumerate()
            {
                chest.0[0][i] = Some(crate::pack::Stack {
                    block: b,
                    count: (i + 1) as u8,
                    condition: None,
                });
            }
        }
        for b in [
            TrailMeal,
            GrilledFish,
            FullWaterskin,
            Blueberry,
            Birch,
            Tuft,
            Stick,
            Planks,
            Rope,
            Pebble,
            Grass,
            Campfire,
            Armorer,
            Leaves,
            FoxPelt,
            Mushroom,
            Bricks,
            BoarMeat,
        ] {
            session.stats.pack.insert(b, 3);
        }
        session.stats.gear.clothes = [true; 4];
        session.stats.gear.outer = [None, Some(crate::game::Layer::Wood), None, None];
    }
    if *frames == 1
        && any(&[
            "--backpack-view",
            "--bigchest-view",
            "--catalog-view",
            "--storage-view",
            "--benches-view",
        ])
    {
        use crate::Block::*;
        let stats = &mut session.stats;
        stats.pack.set(
            8,
            Some(crate::pack::Stack {
                block: LargeBackpack,
                count: 1,
                condition: None,
            }),
        );
        stats.equip(8, Some(8)).unwrap();
        for (i, b) in [
            Chest,
            LargeChest,
            SmallBackpack,
            Planks,
            BirchPlanks,
            SprucePlanks,
            OakDoor,
            BirchDoor,
            SpruceDoor,
            StickWindow,
            Stick,
            Rope,
            BearHide,
        ]
        .into_iter()
        .enumerate()
        {
            stats.pack.set(
                36 + i,
                Some(crate::pack::Stack {
                    block: b,
                    count: if b.stackable() { 6 } else { 1 },
                    condition: None,
                }),
            );
        }
        stats.gear.clothes = [true; 4];
        if flag("--bigchest-view") {
            let mut c = crate::pack::Chest::new(LargeChest);
            for (i, b) in crate::Block::ALL
                .into_iter()
                .filter(|b| b.catalog())
                .take(54)
                .enumerate()
            {
                c.0[i / 9][i % 9] = Some(crate::pack::Stack {
                    block: b,
                    count: (i + 1) as u8,
                    condition: None,
                });
            }
            session.chests.insert(IVec3::ZERO, c);
        }
    }
    if *frames == 1 && flag("--map-view") {
        // A winding explored path with black unvisited territory around it.
        let settings = session.settings;
        for i in -28..=29 {
            let at = IVec2::new(i * 8, (58. * (i as f32 * 0.13).sin()) as i32 - i * 4);
            session.exploration.visit(settings, at);
        }
        session.navigation.flag = Some([158, -52]);
        session.navigation.grave = Some([-98, -73, 91]);
    }
    // Change the atlas layout after the original material has reached the GPU.
    if *frames == 30 && any(&["--reskin-view", "--rear-view"]) {
        menu.page = crate::menu::Page::Editor;
        menu.preview = crate::avatar::Look {
            race: crate::avatar::Race::Elf,
            sex: menu.look.sex,
            ..default()
        };
        menu.angle = if flag("--rear-view") {
            std::f32::consts::PI - 0.55
        } else {
            -0.3
        };
        menu.hide_outfit = true;
    }
    for (view, block) in [
        ("--block-view", crate::Block::Planks),
        ("--item-view", crate::Block::Rope),
        ("--tool-view", crate::Block::Axe),
    ] {
        if flag(view) {
            cursor.visible = false;
            session.stats.selected = 0;
            session.stats.pack.set(
                0,
                Some(if block == crate::Block::Axe {
                    crate::pack::Stack::tool(1, false, 96)
                } else {
                    crate::pack::Stack {
                        block,
                        count: 1,
                        condition: None,
                    }
                }),
            );
        }
    }
    if flag("--spellbook-view") {
        cursor.visible = false;
        session.stats.needs.satiety = 80.;
        session.stats.needs.hydration = 64.;
    }
    if flag("--energy-view") {
        cursor.visible = false;
        let empty = flag("--exhausted");
        session.stats.needs.satiety = 17.;
        session.stats.needs.hydration = 43.;
        session.stats.training.stamina = if empty { 0. } else { 6.2 };
        session.stats.training.exhaustion = if empty { 3. } else { 0. };
        if *frames == 170 && flag("--cooldown-view") {
            let _ = session.cast(&camera);
        }
    }
    if *frames == 59 && !chunks.ready() && *warm < 1200 {
        *warm += 1;
        return;
    }
    if *frames == 59 {
        info!("meshes {:?}, extra warmup {}", chunks.progress(), *warm);
        info!(
            "Mesh buffers: {:.2} MiB",
            chunks.geometry_bytes() as f64 / 1048576.
        );
    }
    *frames += 1;
    if (60..=180).contains(&*frames) {
        let now = std::time::Instant::now();
        if let Some(previous) = last.replace(now) {
            times.push(now.duration_since(previous).as_secs_f64() * 1000.);
        }
    }
    let screenshot = std::env::var("BLOCKCRAFT_SCREENSHOT").ok();
    let streaming = flag("--stream-view");
    if any(&[
        "--hurt-view",
        "--death-view",
        "--return-view",
        "--revival-view",
        "--sprint-view",
        "--walk-view",
    ]) {
        let third_person = flag("--revival-view");
        let returning = third_person || flag("--return-view");
        if third_person {
            menu.perspective = crate::view::Perspective::Front;
        }
        let hurt = flag("--hurt-view");
        let run = flag("--sprint-view");
        let walk = flag("--walk-view");
        if *frames == 1 {
            cursor.visible = false;
            **camera = Transform::from_xyz(0.5, 5.65, 0.5);
            session.stats.restore();
            session.stats.gear.clothes = [true; 4];
        }
        if *frames == 120 && !hurt && !run && !walk {
            session.hit(99);
        }
        if *frames == 150 && returning {
            assert!(session.death.is_some());
            menu.respawn = true;
        }
        if *frames == 173 && hurt {
            session.hit(7);
        }
        if run || walk {
            menu.perspective = if walk {
                crate::view::Perspective::Front
            } else {
                crate::view::Perspective::Behind
            };
            if walk {
                menu.hide_hud = true;
            }
            if *frames > 144 {
                keys.press(KeyCode::KeyW);
                if run {
                    keys.press(KeyCode::ControlLeft);
                }
            }
        }
        if *frames == 180 {
            if returning {
                assert!(session.returning > 0. && session.death.is_none())
            } else if hurt {
                assert_eq!(session.stats.hp, 13)
            } else if run || walk {
                assert_eq!(session.stats.sprinting, run)
            } else {
                assert!(session.death.is_some())
            }
        }
    } else if streaming {
        // Diagnostics runs after streaming. Move once for each upcoming interval.
        let step = frames.saturating_sub(59).min(120) as f32;
        **camera = Transform::from_xyz(-18., 48., 28. - step)
            .looking_to(Vec3::new(0., -0.55, -1.), Vec3::Y);
        if (61..=180).contains(&*frames) {
            let (done, total) = chunks.progress();
            *peak_missing = (*peak_missing).max(total - done);
            if *frames == 180 {
                info!(
                    "Stream: 120 blocks, peak missing {}, end missing {}",
                    *peak_missing,
                    total - done
                );
            }
        }
    } else if screenshot.is_some() || flag("--fixed-view") {
        // Stable verification view, independent of focus and desktop mouse events.
        let target = if flag("--sun-view") {
            Vec3::new(23., 83., -63.)
        } else {
            Vec3::new(0., 5., -8.)
        };
        **camera = if any(&["--stance-view", "--level-view"]) {
            cursor.visible = false;
            let down = flag("--stance-view");
            if !any(&["--tool-view", "--block-view"]) {
                session.stats.selected = 8;
                session.stats.pack.set(8, None);
            }
            Transform::from_xyz(0.5, 51.62, 0.5).with_rotation(Quat::from_rotation_x(if down {
                -1.54
            } else {
                0.
            }))
        } else if hud_view() {
            if let Some(season) = season_view() {
                *sun = crate::lighting::SolarTime::mid_season(season);
            }
            // This fixed pose is above the shore. Do not accumulate fall
            // velocity while resetting the camera to the same spot.
            **player = default();
            if cursor.visible {
                cursor.visible = false;
            }
            session.stats.needs.satiety = 76.;
            session.stats.needs.hydration = 57.;
            session.stats.gear.clothes = [true; 4];
            session.stats.gear.outer = [Some(crate::game::Layer::Iron); 4];
            session
                .stats
                .pack
                .set(0, Some(crate::pack::Stack::tool(0, false, 96)));
            session.stats.pack.set(
                1,
                Some(crate::pack::Stack {
                    block: crate::Block::Blueberry,
                    count: 3,
                    condition: None,
                }),
            );
            session.stats.selected = usize::from((82..=123).contains(&*frames));
            Transform::from_xyz(0.5, 6., -10.).looking_at(Vec3::new(0.5, 4.5, -13.5), Vec3::Y)
        } else if flag("--hunt-view") {
            if *frames == 1 {
                use crate::Block::*;
                // Freeze the posed animal while keeping the aiming HUD visible.
                menu.wait_release = true;
                cursor.visible = false;
                session.stats.creative = false;
                session.stats.pack = default();
                session
                    .stats
                    .pack
                    .set(0, Some(crate::pack::Stack::tool(3, false, 96)));
                for item in [
                    BoarMeat, BoarHide, Bone, FoxPelt, Tusk, Antler, RawPerch, Scales,
                ] {
                    session.stats.pack.insert(item, 1);
                }
                session.encounter.preview_wildlife(&[(
                    crate::life::Species::Boar,
                    IVec3::new(0, 4, 0),
                    7,
                )]);
            }
            Transform::from_xyz(0.5, 5.52, 3.64).looking_at(Vec3::new(0.5, 4.52, 0.5), Vec3::Y)
        } else if flag("--charge-view") {
            if *frames == 1 {
                session.encounter.preview_charge();
            }
            Transform::from_xyz(2.7, 5.48, 7.23).looking_at(Vec3::new(0.35, 4.52, 4.6), Vec3::Y)
        } else if flag("--flight-view") {
            if *frames == 1 {
                session.encounter.preview_flight();
            }
            Transform::from_xyz(2.21, 5.52, 7.54).looking_at(Vec3::new(0.35, 4.64, 5.5), Vec3::Y)
        } else if any(&["--wolf-view", "--bear-view", "--predators-view"]) {
            use crate::life::Species::*;
            let bear = flag("--bear-view");
            let both = flag("--predators-view");
            if *frames == 1 {
                if both {
                    session.encounter.preview_predators();
                } else {
                    session.encounter.preview_wildlife(&[(
                        if bear { Bear } else { Wolf },
                        IVec3::new(0, 4, 0),
                        0,
                    )]);
                }
            }
            if both {
                Transform::from_xyz(0.35, 5.24, 4.50)
                    .looking_at(Vec3::new(0.35, 4.68, 0.5), Vec3::Y)
            } else {
                let dist = if bear { 1.38 } else { 1.0 };
                let center = Vec3::new(0.5, 4. + 0.525 * dist, 0.5);
                Transform::from_translation(center + dist * Vec3::new(1.59, 0.54, 1.58))
                    .looking_at(center, Vec3::Y)
            }
        } else if flag("--wildlife-view") {
            if *frames == 1 {
                use crate::life::Species::*;
                session.encounter.preview_wildlife(&[
                    (Pheasant, IVec3::new(2, 4, 1), 6),
                    (Fox, IVec3::new(-1, 4, 1), 1),
                    (Boar, IVec3::new(1, 4, 0), 7),
                    (Hare, IVec3::new(0, 4, 1), 0),
                    (Chamois, IVec3::new(-2, 4, -1), 1),
                    (Deer, IVec3::new(3, 4, -1), 0),
                ]);
            }
            Transform::from_xyz(0.95, 5.25, 4.9).looking_at(Vec3::new(0.95, 4.62, 0.5), Vec3::Y)
        } else if flag("--cave-view") {
            Transform::from_xyz(177.5, 8.2, -382.5)
                .looking_at(Vec3::new(186.5, 4., -383.5), Vec3::Y)
        } else if flag("--bedrock-view") {
            Transform::from_xyz(578.5, -253.35, -400.5)
                .looking_at(Vec3::new(585., -254.7, -400.), Vec3::Y)
        } else if flag("--shade-view") {
            Transform::from_xyz(0.5, 89.8, 9.).looking_to(Vec3::new(0., -0.60, -1.), Vec3::Y)
        } else if flag("--sunset-view") {
            Transform::from_xyz(14., 28., -46.).looking_to(Vec3::new(-0.45, 0.07, 1.), Vec3::Y)
        } else if flag("--night-view") {
            Transform::from_xyz(-17., 25., 35.).looking_to(Vec3::new(0.45, 0.20, -1.), Vec3::Y)
        } else if flag("--dawn-view") {
            Transform::from_xyz(-17., 24., 35.).looking_to(Vec3::new(0.45, 0.015, -1.), Vec3::Y)
        } else if flag("--midnight-view") {
            Transform::from_xyz(-35., 54., 35.).looking_at(Vec3::new(0., 4., -57.), Vec3::Y)
        } else if flag("--clouds-view") {
            Transform::from_xyz(-91., 83., 108.).looking_at(Vec3::new(-260., 185., 132.), Vec3::Y)
        } else if flag("--mist-view") {
            Transform::from_xyz(-186., 165., 132.).looking_at(Vec3::new(-312., 250., 148.), Vec3::Y)
        } else if flag("--above-view") {
            Transform::from_xyz(-528., 452., 273.).looking_at(Vec3::new(-497., 310., 105.), Vec3::Y)
        } else if flag("--valley-view") {
            Transform::from_xyz(-35., 54., 35.).looking_at(Vec3::new(0., 4., -57.), Vec3::Y)
        } else if flag("--ranges-view") {
            Transform::from_xyz(-451., 414., 212.).looking_at(Vec3::new(-555., 378., 129.), Vec3::Y)
        } else if flag("--cliffs-view") {
            Transform::from_xyz(-407., 349., 155.).looking_at(Vec3::new(-488., 335., 135.), Vec3::Y)
        } else if flag("--hollow-view") {
            // Leave wildlife active so this also exercises natural spawning.
            cursor.visible = false;
            Transform::from_translation(HOLLOW_EYE).looking_to(Vec3::new(0., -0.18, -1.), Vec3::Y)
        } else if flag("--cabin-view") {
            Transform::from_xyz(16.7, 18., 26.3).looking_at(Vec3::new(0.5, 8., 5.7), Vec3::Y)
        } else if flag("--panorama-view") {
            Transform::from_xyz(18., 31., 32.).looking_at(Vec3::new(0., 1., -11.), Vec3::Y)
        } else if flag("--drink-view") {
            cursor.visible = false;
            session.stats.needs.hydration = 12.;
            Transform::from_xyz(-6., 1.4, -30.).with_rotation(Quat::from_rotation_x(-0.54))
        } else if flag("--ocean-view") {
            Transform::from_xyz(1660., 18., 28.).looking_to(Vec3::new(-1., -0.22, 0.1), Vec3::Y)
        } else if flag("--lake-view") {
            Transform::from_xyz(0.5, 6., -10.).looking_at(Vec3::new(-6., 0., -30.), Vec3::Y)
        } else if flag("--stations-view") {
            Transform::from_xyz(2.4, 6.35, 3.8).looking_at(Vec3::new(1., 4.6, 0.5), Vec3::Y)
        } else if flag("--impact-view") {
            if cursor.visible {
                cursor.visible = false;
            }
            if *frames == 169 {
                let p = IVec3::new(0, 4, 0);
                commands.write_message(crate::impact::Feedback::Broken(p, crate::Block::Grass));
                commands.write_message(crate::impact::Feedback::picked(p, crate::Block::Dirt, 3));
            }
            Transform::from_xyz(1.65, 5.65, 3.9).looking_at(Vec3::new(0.5, 4.5, 0.5), Vec3::Y)
        } else if any(&[
            "--behind-view",
            "--front-view",
            "--hunter-view",
            "--clean-view",
            "--wall-view",
        ]) {
            cursor.visible = false;
            if *frames == 1 {
                menu.hide_hud = any(&["--clean-view", "--front-view", "--hunter-view"]);
                menu.perspective = if any(&["--front-view", "--hunter-view"]) {
                    crate::view::Perspective::Front
                } else {
                    crate::view::Perspective::Behind
                };
                session.stats.gear.clothes = [false, true, true, true];
                session.stats.gear.outer = [
                    None,
                    Some(crate::game::Layer::Wood),
                    None,
                    Some(crate::game::Layer::Iron),
                ];
                session
                    .stats
                    .pack
                    .set(0, Some(crate::pack::Stack::tool(3, false, 80)));
                session.stats.selected = 0;
                if flag("--hunter-view") {
                    session.stats.gear.outer = [Some(crate::game::Layer::Leather); 4];
                }
            }
            Transform::from_xyz(0.5, 5.62, 0.5).looking_at(Vec3::new(0.5, 4.35, -8.), Vec3::Y)
        } else if flag("--meadow-view") {
            Transform::from_xyz(0.5, 6., 0.5).looking_at(Vec3::new(1., 3., -10.), Vec3::Y)
        } else if flag("--swim-view") {
            cursor.visible = false;
            keys.press(KeyCode::KeyW);
            session.stats.selected = 8;
            Transform::from_xyz(-6., 0.55, -30.).with_rotation(Quat::from_rotation_x(-0.56))
        } else if any(&["--hearth-view", "--nightcamp-view"]) {
            if cursor.visible {
                cursor.visible = false;
            }
            **player = default();
            Transform::from_xyz(1.97, 5.92, 3.46).looking_at(Vec3::new(1.0, 4.55, 0.5), Vec3::Y)
        } else if flag("--forage-view") {
            cursor.visible = false;
            Transform::from_xyz(0.5, 8.6, 2.2).looking_at(Vec3::new(0.5, 7.08, 0.5), Vec3::Y)
        } else if any(&["--shoal-view", "--herring-view"]) {
            use crate::life::Species::{Herring, Perch};
            let (fish, p) = if flag("--herring-view") {
                (Herring, IVec3::new(1670, -3, 28))
            } else {
                (Perch, IVec3::new(-6, -3, -31))
            };
            if *frames == 1 {
                session.encounter.preview_wildlife(&[
                    (fish, p, 2),
                    (fish, p + IVec3::new(-1, 0, -1), 2),
                    (fish, p + IVec3::new(1, 1, -2), 1),
                ]);
            }
            Transform::from_translation(p.as_vec3() + Vec3::new(0.6, 0.84, 2.4))
                .looking_at(p.as_vec3() + Vec3::new(0.5, 0.6, 0.5), Vec3::Y)
        } else if flag("--dive-view") {
            cursor.visible = false;
            Transform::from_xyz(-6., -2., -30.).looking_at(Vec3::new(-12., -1., -40.), Vec3::Y)
        } else if any(&[
            "--sit-view",
            "--recline-view",
            "--lie-view",
            "--wisp-view",
            "--traveler-view",
        ]) {
            use crate::{player::Player, view::Perspective};
            let lying = any(&["--lie-view", "--recline-view"]);
            let sit = flag("--sit-view");
            let wisp = flag("--wisp-view");
            let bag = flag("--traveler-view");
            **player = if lying || sit {
                Player::resting(lying)
            } else {
                default()
            };
            menu.perspective = if flag("--lie-view") {
                Perspective::Eyes
            } else if bag || wisp {
                Perspective::Behind
            } else {
                Perspective::Front
            };
            menu.hide_hud = !flag("--lie-view");
            cursor.visible = false;
            session.stats.gear.clothes = [true; 4];
            session.stats.selected = 8;
            session.stats.pack.set(8, None);
            if bag && session.stats.pack.backpack().is_none() {
                session.stats.pack.set(
                    8,
                    Some(crate::pack::Stack {
                        block: crate::Block::LargeBackpack,
                        count: 1,
                        condition: None,
                    }),
                );
                session.stats.equip(8, Some(8)).unwrap();
            }
            if wisp {
                session.encounter.magic.light = 43.;
            }
            Transform::from_xyz(0.5, 5.62 - player.lowering(), 0.5).with_rotation(player.rotation())
        } else if let Some((_, tool, front)) = [
            ("--slash-view", 3, true),
            ("--chop-view", 1, true),
            ("--thrust-view", 4, true),
            ("--duel-view", 3, false),
            ("--stab-view", 4, false),
            ("--swing-view", 1, false),
        ]
        .into_iter()
        .find(|(name, _, _)| flag(name))
        {
            use crate::{life::Strike, view::Perspective};
            cursor.visible = false;
            **player = default();
            menu.perspective = if front {
                Perspective::Front
            } else {
                Perspective::Eyes
            };
            menu.hide_hud = front;
            session.stats.gear.clothes = [true; 4];
            session.stats.selected = 0;
            session
                .stats
                .pack
                .set(0, Some(crate::pack::Stack::tool(tool, false, 80)));
            let mut action = Strike::new(Some((tool, false)), &session.stats);
            action.phase = (Strike::CONTACT + (*frames as f32 - 180.) * 0.02).clamp(0., 1.);
            session.encounter.strike = Some(action);
            Transform::from_xyz(0.5, 5.62, 0.5)
        } else if any(&["--body-view", "--crouch-view"]) {
            player.crouched = flag("--crouch-view");
            cursor.visible = false;
            session.stats.gear.clothes = [true; 4];
            Transform::from_xyz(0.5, 51.62, 0.5).with_rotation(Quat::from_rotation_x(-1.51))
        } else if any(&["--fixtures-view", "--opened-view", "--boxes-view"]) {
            menu.hide_hud = true;
            if flag("--boxes-view") {
                Transform::from_xyz(1.9, 52.8, 4.6).looking_at(Vec3::new(0., 50.65, 0.65), Vec3::Y)
            } else {
                Transform::from_xyz(0.3, 53.0, 7.5).looking_at(Vec3::new(0., 50.9, 0.5), Vec3::Y)
            }
        } else if flag("--species-view") {
            Transform::from_xyz(0.5, 52., 17.).looking_at(Vec3::new(0.5, 54., 0.5), Vec3::Y)
        } else if flag("--oak-view") {
            Transform::from_xyz(4., 51.6, 11.).looking_at(Vec3::new(0.5, 53., 0.5), Vec3::Y)
        } else if flag("--windfall-view") {
            Transform::from_xyz(-3., 54., 7.).looking_at(Vec3::new(0., 50.6, 0.), Vec3::Y)
        } else if flag("--grove-view") {
            Transform::from_xyz(2.4, 7.4, 4.7).looking_at(Vec3::new(0.4, 6.35, 1.9), Vec3::Y)
        } else {
            Transform::from_xyz(-18., 20., 28.).looking_at(target, Vec3::Y)
        };
    }
    if matches!(*frames, 160 | 169 | 190 | 200)
        && let Some(path) = screenshot.as_deref()
        && any(&[
            "--walk-view",
            "--sprint-view",
            "--slash-view",
            "--duel-view",
            "--stab-view",
            "--swing-view",
            "--chop-view",
            "--thrust-view",
        ])
    {
        commands
            .spawn(bevy::render::view::screenshot::Screenshot::primary_window())
            .observe(bevy::render::view::screenshot::save_to_disk(
                std::path::Path::new(path).with_file_name(format!("phase-{}.png", *frames)),
            ));
    }
    if flag("--shade-view") {
        if *frames == 130 {
            // Cross the vertical with less than 0.0004 degrees of motion.
            *sun = crate::lighting::SolarTime::at(12.00001);
        }
        if *frames == 100
            && let Some(path) = screenshot.as_deref()
        {
            commands
                .spawn(bevy::render::view::screenshot::Screenshot::primary_window())
                .observe(bevy::render::view::screenshot::save_to_disk(
                    std::path::Path::new(path).with_file_name("before-noon.png"),
                ));
        }
    }
    if *frames == 180 {
        info!(
            "Frame balance: CPU {:.2} ms, GPU {:?} ms, detail step {}, busy CPU {}",
            balance.cpu_ms, balance.gpu_ms, balance.detail_step, balance.cpu_busy
        );
        info!("camera chunks {:?}", chunks.in_camera(&visible));
        info!("Terrain cache hits: {}", chunks.cache_hits);
        for entry in diagnostics.iter() {
            if let Some(value) = entry.average() {
                info!("{} {:.3}", entry.path(), value);
            }
        }
        let secs = times.iter().sum::<f64>() / 1000.;
        times.sort_unstable_by(f64::total_cmp);
        info!(
            "Frame ms: median {:.2}, p95 {:.2}, p99 {:.2}, max {:.2}",
            (times[59] + times[60]) / 2.,
            times[113],
            times[118],
            times[119]
        );
        info!(
            "120 frames: {:.2} FPS, {:.2} ms/frame",
            120. / secs,
            secs * 1000. / 120.
        );
        info!(
            "Over 60 FPS budget: {}/{}",
            times.iter().filter(|&&ms| ms > 1000. / 60.).count(),
            times.len()
        );
        info!(
            "Over 90 FPS budget: {}/{}",
            times.iter().filter(|&&ms| ms > 1000. / 90.).count(),
            times.len()
        );
        // Request readback after the last interval, then allow time for PNG encoding.
        if let Some(path) = screenshot.as_ref() {
            commands
                .spawn(bevy::render::view::screenshot::Screenshot::primary_window())
                .observe(bevy::render::view::screenshot::save_to_disk(path.clone()));
        }
    }
    if *frames == if screenshot.is_some() { 240 } else { 180 } {
        info!(
            "Smoke test: zakonczono {} aktualizacji aplikacji.",
            *frames + *warm
        );
        exit.write(AppExit::Success);
    }
}

/// Exercise the regular shortcut and inspect the native window after the
/// compositor has had time to acknowledge both changes. No settings are saved.
pub fn fullscreen(
    _: bevy::ecs::system::NonSendMarker,
    mut frame: Local<u32>,
    mut original: Local<UVec2>,
    window: Single<Entity, With<Window>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
) {
    *frame += 1;
    match *frame {
        15 | 65 | 145 => {
            bevy::winit::WINIT_WINDOWS.with_borrow(|windows| {
                let w = windows.get_window(*window).expect("native window");
                let size = w.inner_size();
                let size = UVec2::new(size.width, size.height);
                let fullscreen = w.fullscreen().is_some();
                info!(
                    "F11 frame {}: native fullscreen {}, {} × {}",
                    *frame, fullscreen, size.x, size.y
                );
                assert_eq!(fullscreen, *frame == 65);
                if *frame == 15 {
                    *original = size;
                }
                if *frame == 145 {
                    assert_eq!(size, *original);
                }
            });
        }
        20 | 80 => {
            keys.press(KeyCode::F11);
        }
        21 | 81 => {
            keys.release(KeyCode::F11);
        }
        _ => {}
    }
}
