use crate::player;
use bevy::prelude::*;
// Optional close-up fixture lives only in the unsaved smoke world.
pub fn scene() -> crate::World {
    use crate::Block;
    let mut w = crate::World::generate(0, default());
    if std::env::args().any(|s| s == "--hud-view") {
        w.set(IVec3::new(0, 3, -14), Some(Block::Grass));
        w.set(IVec3::new(0, 4, -14), Some(Block::RaspberryBush));
    }
    if std::env::args().any(|s| s == "--forage-view") {
        for x in -2..=2 {
            for z in -2..=2 {
                w.set(IVec3::new(x, 6, z), Some(Block::Grass));
                w.set(IVec3::new(x, 7, z), None);
            }
        }
        for (x, b) in [(-1, Block::Pebble), (0, Block::Flint), (1, Block::Stick)] {
            w.set(IVec3::new(x, 7, 0), Some(b));
        }
    }
    let species = std::env::args().any(|s| s == "--species-view");
    if species || std::env::args().any(|s| s == "--oak-view") {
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
    if std::env::args().any(|s| s == "--windfall-view") {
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
    if std::env::args().any(|s| s == "--grove-view") {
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
    chunks: Res<crate::ChunkEntities>,
    mut warm: Local<u32>,
    mut peak_missing: Local<usize>,
    mut exit: MessageWriter<AppExit>,
    mut commands: Commands,
    visible: Single<&bevy::camera::visibility::VisibleEntities, With<player::Player>>,
    diagnostics: Res<bevy::diagnostic::DiagnosticsStore>,
    mut camera: Single<&mut Transform, With<player::Player>>,
    mut player: Single<&mut player::Player>,
    (mut cursor, mut keys): (
        Single<&mut bevy::window::CursorOptions>,
        ResMut<ButtonInput<KeyCode>>,
    ),
    mut session: ResMut<crate::game::Session>,
    mut menu: ResMut<crate::menu::Menu>,
) {
    if *frames == 1 && std::env::args().any(|a| a == "--workshop-view" || a == "--forage-view") {
        for b in [crate::Block::Flint, crate::Block::Branch] {
            session.stats.pack.insert(b, 2);
        }
    }
    // Change the atlas layout after the original material has reached the GPU.
    if *frames == 30 && std::env::args().any(|a| a == "--reskin-view" || a == "--rear-view") {
        menu.page = crate::menu::Page::Editor;
        menu.preview = crate::avatar::Look {
            race: crate::avatar::Race::Elf,
            sex: menu.look.sex,
            ..default()
        };
        menu.angle = if std::env::args().any(|a| a == "--rear-view") {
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
        if std::env::args().any(|a| a == view) {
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
    if std::env::args().any(|a| a == "--energy-view") {
        cursor.visible = false;
        let empty = std::env::args().any(|a| a == "--exhausted");
        session.stats.training.stamina = if empty { 0. } else { 6.2 };
        session.stats.training.exhaustion = if empty { 3. } else { 0. };
        if *frames == 170 && std::env::args().any(|a| a == "--cooldown-view") {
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
    let streaming = std::env::args().any(|a| a == "--stream-view");
    if streaming {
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
    } else if screenshot.is_some() || std::env::args().any(|a| a == "--fixed-view") {
        // Stable verification view, independent of focus and desktop mouse events.
        let target = if std::env::args().any(|arg| arg == "--sun-view") {
            Vec3::new(23., 83., -63.)
        } else {
            Vec3::new(0., 5., -8.)
        };
        **camera = if std::env::args().any(|a| a == "--stance-view" || a == "--level-view") {
            cursor.visible = false;
            let down = std::env::args().any(|a| a == "--stance-view");
            if !std::env::args().any(|a| a == "--tool-view" || a == "--block-view") {
                session.stats.selected = 8;
                session.stats.pack.set(8, None);
            }
            Transform::from_xyz(0.5, 51.62, 0.5).with_rotation(Quat::from_rotation_x(if down {
                -1.54
            } else {
                0.
            }))
        } else if std::env::args().any(|a| a == "--hud-view") {
            if cursor.visible {
                cursor.visible = false;
            }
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
        } else if std::env::args().any(|a| a == "--hunt-view") {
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
                for item in [RawMeat, Hide, Bone, Fur, Tusk, Horn, RawFish, Scales] {
                    session.stats.pack.insert(item, 1);
                }
                session.encounter.preview_wildlife(&[(
                    crate::life::Species::Boar,
                    IVec3::new(0, 4, 0),
                    7,
                )]);
            }
            Transform::from_xyz(0.5, 5.52, 3.64).looking_at(Vec3::new(0.5, 4.52, 0.5), Vec3::Y)
        } else if std::env::args().any(|a| a == "--wildlife-view") {
            if *frames == 1 {
                use crate::life::Species::*;
                session.encounter.preview_wildlife(&[
                    (Fox, IVec3::new(-1, 4, 1), 1),
                    (Boar, IVec3::new(1, 4, 0), 7),
                    (Hare, IVec3::new(0, 4, 1), 0),
                    (Chamois, IVec3::new(-2, 4, -1), 1),
                    (Deer, IVec3::new(3, 4, -1), 7),
                ]);
            }
            Transform::from_xyz(0.5, 5.25, 4.6).looking_at(Vec3::new(0.5, 4.55, 0.5), Vec3::Y)
        } else if std::env::args().any(|a| a == "--ranges-view") {
            Transform::from_xyz(-778., 415., 205.).looking_at(Vec3::new(-825., 355., 156.), Vec3::Y)
        } else if std::env::args().any(|a| a == "--cliffs-view") {
            Transform::from_xyz(-374., 54., -566.).looking_at(Vec3::new(-392., 53., -602.), Vec3::Y)
        } else if std::env::args().any(|a| a == "--hollow-view") {
            // Leave wildlife active so this also exercises natural spawning.
            cursor.visible = false;
            Transform::from_xyz(313.5, 4.6, 109.5).looking_at(Vec3::new(313.5, 3.75, 105.), Vec3::Y)
        } else if std::env::args().any(|a| a == "--panorama-view") {
            Transform::from_xyz(13., 35., 21.).looking_at(Vec3::new(0., 2., -30.), Vec3::Y)
        } else if std::env::args().any(|a| a == "--lake-view") {
            Transform::from_xyz(0.5, 6., -10.).looking_at(Vec3::new(-6., 0., -30.), Vec3::Y)
        } else if std::env::args().any(|a| a == "--meadow-view") {
            Transform::from_xyz(0.5, 6., 0.5).looking_at(Vec3::new(1., 3., -10.), Vec3::Y)
        } else if std::env::args().any(|a| a == "--swim-view") {
            cursor.visible = false;
            keys.press(KeyCode::KeyW);
            session.stats.selected = 8;
            Transform::from_xyz(-6., 0.55, -30.).with_rotation(Quat::from_rotation_x(-0.56))
        } else if std::env::args().any(|a| a == "--forage-view") {
            cursor.visible = false;
            Transform::from_xyz(0.5, 8.6, 2.2).looking_at(Vec3::new(0.5, 7.08, 0.5), Vec3::Y)
        } else if std::env::args().any(|a| a == "--shoal-view") {
            if *frames == 1 {
                use crate::life::Species::Perch;
                session.encounter.preview_wildlife(&[
                    (Perch, IVec3::new(-6, -3, -31), 2),
                    (Perch, IVec3::new(-7, -3, -32), 2),
                    (Perch, IVec3::new(-5, -2, -33), 1),
                ]);
            }
            Transform::from_xyz(-5.4, -2.16, -28.6)
                .looking_at(Vec3::new(-5.5, -2.4, -30.5), Vec3::Y)
        } else if std::env::args().any(|a| a == "--dive-view") {
            cursor.visible = false;
            Transform::from_xyz(-6., -2., -30.).looking_at(Vec3::new(-12., -1., -40.), Vec3::Y)
        } else if std::env::args().any(|a| a == "--wisp-view") {
            cursor.visible = false;
            session.encounter.hp = crate::life::WISP_HP;
            session.encounter.pos = Vec3::new(-279.5, 5.55, -97.5);
            Transform::from_xyz(-279.5, 5.55, -95.5).looking_at(session.encounter.pos, Vec3::Y)
        } else if std::env::args().any(|a| a == "--body-view" || a == "--crouch-view") {
            player.crouched = std::env::args().any(|a| a == "--crouch-view");
            cursor.visible = false;
            session.stats.gear.clothes = [true; 4];
            Transform::from_xyz(0.5, 51.62, 0.5).with_rotation(Quat::from_rotation_x(-1.51))
        } else if std::env::args().any(|a| a == "--species-view") {
            Transform::from_xyz(0.5, 52., 17.).looking_at(Vec3::new(0.5, 54., 0.5), Vec3::Y)
        } else if std::env::args().any(|a| a == "--oak-view") {
            Transform::from_xyz(4., 51.6, 11.).looking_at(Vec3::new(0.5, 53., 0.5), Vec3::Y)
        } else if std::env::args().any(|a| a == "--windfall-view") {
            Transform::from_xyz(-3., 54., 7.).looking_at(Vec3::new(0., 50.6, 0.), Vec3::Y)
        } else if std::env::args().any(|a| a == "--grove-view") {
            Transform::from_xyz(2.4, 7.4, 4.7).looking_at(Vec3::new(0.4, 6.35, 1.9), Vec3::Y)
        } else {
            Transform::from_xyz(-18., 20., 28.).looking_at(target, Vec3::Y)
        };
    }
    if *frames == 180 {
        info!("camera chunks {:?}", chunks.in_camera(&visible));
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
