#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod avatar;
mod client;
mod clouds;
mod controls;
mod data;
mod fx;
mod game;
mod graphics;
mod hand;
mod hearth;
mod hud;
mod i18n;
mod impact;
mod interaction;
mod library;
mod life;
mod lighting;
mod loot;
mod magic;
mod menu;
mod minimap;
mod music;
mod nameplates;
mod network;
mod pack;
mod paths;
mod performance;
mod platform_log;
mod player;
mod smoke;
mod streaming;
mod target;
mod textures;
mod theme;
mod view;
mod vitals;
mod world;

use bevy::{
    prelude::*,
    render::{
        RenderPlugin,
        settings::{Backends, RenderCreation, WgpuSettings},
    },
    window::PresentMode,
};
use controls::{CommandKey as Key, Controls};

use world::{Block, World};

use streaming::{ChunkEntities, rebuild_chunks};

#[derive(Resource)]
struct TerrainMaterial(
    Handle<StandardMaterial>,
    Handle<ChunkMaterial>,
    Handle<world::water::Surface>,
);

type ChunkMaterial = bevy::pbr::ExtendedMaterial<StandardMaterial, TerrainLighting>;

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum FramePhase {
    Input,
    Gameplay,
    State,
    Presentation,
    Diagnostics,
}

#[derive(Asset, bevy::render::render_resource::AsBindGroup, Reflect, Debug, Clone)]
struct TerrainLighting {
    #[uniform(107)]
    orbit: Vec2,
    #[uniform(108)]
    foliage: Vec4,
    #[uniform(100)]
    lantern: f32,
    #[uniform(101)]
    visuals: Vec4,
    #[uniform(102)]
    cloud_settings: Vec4,
    #[texture(103, dimension = "3d")]
    #[sampler(104)]
    volume: Handle<Image>,
    #[uniform(105)]
    sky_style: Vec4,
    #[uniform(106)]
    hearths: [Vec4; 4],
}

const VOXEL_SHADER: Handle<Shader> =
    bevy::asset::uuid_handle!("62c42c6c-6184-4c40-8c48-03532c1afe91");

const FIELD_SHADER: Handle<Shader> =
    bevy::asset::uuid_handle!("57ce17d4-8e44-4c8f-a51b-c1a4a8f4bd21");

impl bevy::pbr::MaterialExtension for TerrainLighting {
    fn specialize(
        _: &bevy::pbr::MaterialExtensionPipeline,
        descriptor: &mut bevy::render::render_resource::RenderPipelineDescriptor,
        layout: &bevy::mesh::MeshVertexBufferLayoutRef,
        key: bevy::pbr::MaterialExtensionKey<Self>,
    ) -> Result<(), bevy::render::render_resource::SpecializedMeshPipelineError> {
        if key
            .mesh_key
            .contains(bevy::pbr::MeshPipelineKey::UNCLIPPED_DEPTH_ORTHO)
            && let Some(fragment) = descriptor.fragment.as_mut()
        {
            fragment.shader_defs.push("SUN_DEPTH".into());
            descriptor.vertex.shader_defs.push("SUN_DEPTH".into());
        }
        // Positions are always the first terrain attribute. Both compact
        // layouts omit normals, so distinguish the packed voxel path first.
        if layout
            .0
            .layout()
            .attributes
            .first()
            .is_some_and(|attr| attr.format == bevy::render::render_resource::VertexFormat::Uint32)
        {
            descriptor.vertex.shader = VOXEL_SHADER;
        } else if !layout.0.contains(Mesh::ATTRIBUTE_NORMAL) {
            descriptor.vertex.shader = FIELD_SHADER;
            descriptor.primitive.cull_mode = None;
        }
        Ok(())
    }

    fn fragment_shader() -> bevy::shader::ShaderRef {
        "shaders/terrain.wgsl".into()
    }

    fn prepass_fragment_shader() -> bevy::shader::ShaderRef {
        "shaders/terrain_depth.wgsl".into()
    }
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--dedicated") {
        if let Err(error) = game::server::dedicated::run(std::env::args().nth(2)) {
            eprintln!("Embervale: {error}");
            std::process::exit(1);
        }
        return;
    }
    let smoke = std::env::args().any(|a| a == "--smoke-test");
    let hud_preview = smoke
        && std::env::args().any(|a| {
            matches!(
                a.as_str(),
                "--hud-view"
                    | "--welcome-view"
                    | "--spellbook-view"
                    | "--drink-view"
                    | "--hearth-view"
                    | "--nightcamp-view"
            )
        });
    let preview = smoke && std::env::args().any(|a| a == "--training-view");
    let book = smoke && std::env::args().any(|a| a == "--spellbook-view");
    let mut ui = menu::Menu::start();
    let mut graphics = graphics::Graphics::load();
    let test_fullscreen = smoke && std::env::args().any(|a| a == "--fullscreen-view");
    if test_fullscreen {
        graphics.screen = graphics::Screen::Window;
    }
    if smoke {
        for (flag, tab) in [
            ("--display-view", menu::GraphicsTab::Display),
            ("--world-view", menu::GraphicsTab::World),
            ("--shadows-view", menu::GraphicsTab::Shadows),
            ("--sky-view", menu::GraphicsTab::Sky),
            ("--nature-view", menu::GraphicsTab::Nature),
        ] {
            if std::env::args().any(|a| a == flag) {
                ui.page = menu::Page::Graphics;
                ui.pending = graphics;
                ui.set_preview_sizes();
                ui.graphics_tab = tab;
            }
        }
    }
    if smoke && std::env::args().any(|a| a == "--dropdown-view") {
        ui.page = menu::Page::Graphics;
        ui.pending = graphics;
        ui.set_preview_sizes();
        ui.select = Some(menu::Select {
            id: "graphics.fps_limit",
            focus: 4,
        });
    }
    if smoke && std::env::args().any(|a| a == "--settings-view") {
        ui.page = menu::Page::Settings;
    }
    if smoke && std::env::args().any(|a| a == "--female-view") {
        ui.look.sex = avatar::Sex::Female;
    }
    if smoke
        && std::env::args().any(|a| {
            matches!(
                a.as_str(),
                "--portrait-view" | "--outfit-view" | "--armor-view"
            )
        })
    {
        ui.page = menu::Page::Inventory;
    }
    if smoke && std::env::args().any(|a| a == "--editor-view") {
        ui.page = menu::Page::Editor;
        ui.preview = ui.look;
        ui.angle = -0.3;
    }
    if smoke && std::env::args().any(|a| a == "--features-view") {
        ui.page = menu::Page::Editor;
        ui.preview = avatar::Look {
            race: avatar::Race::Elf,
            sex: avatar::Sex::Female,
            styles: [2, 1, 2, 1],
            colors: [2, 3, 2, 3],
        };
        ui.angle = 0.35;
    }
    if smoke && std::env::args().any(|a| a == "--styles-view") {
        ui.page = menu::Page::Editor;
        ui.preview = ui.look;
        ui.select = Some(menu::Select {
            id: "style.hair",
            focus: 2,
        });
    }
    if smoke && std::env::args().any(|a| a == "--bindings-view") {
        ui.page = menu::Page::Help;
    }
    if smoke
        && std::env::args().any(|a| {
            matches!(
                a.as_str(),
                "--impact-view"
                    | "--hunter-view"
                    | "--behind-view"
                    | "--front-view"
                    | "--clean-view"
                    | "--wall-view"
            )
        })
    {
        ui.page = menu::Page::Play;
    }
    if smoke && std::env::args().any(|a| a == "--map-view") {
        ui.page = menu::Page::Map;
    }
    if smoke && std::env::args().any(|a| a == "--campcraft-view") {
        ui.page = menu::Page::Inventory;
        ui.workshop = Some(menu::WorkPage::Camp);
    }
    if smoke && std::env::args().any(|a| a == "--weapons-view") {
        ui.page = menu::Page::Inventory;
        ui.workshop = Some(menu::WorkPage::Basic);
    }
    if smoke && std::env::args().any(|a| a == "--workshop-view") {
        ui.page = menu::Page::Inventory;
        ui.workshop = Some(menu::WorkPage::Materials);
    }
    if smoke {
        use game::workshop::Station;
        for (flag, page, station) in [
            ("--benches-view", menu::WorkPage::Benches, None),
            (
                "--workbench-view",
                menu::WorkPage::Stone,
                Some(Station::Tools),
            ),
            (
                "--armorer-view",
                menu::WorkPage::IronArmor,
                Some(Station::Armor),
            ),
            (
                "--leather-view",
                menu::WorkPage::LeatherArmor,
                Some(Station::Armor),
            ),
            (
                "--parts-view",
                menu::WorkPage::Components,
                Some(Station::Tools),
            ),
        ] {
            if std::env::args().any(|a| a == flag) {
                ui.station = station;
                ui.page = menu::Page::Inventory;
                ui.workshop = Some(page);
            }
        }
    }
    if preview {
        ui.page = menu::Page::Inventory;
        ui.training = true;
    }
    let mut app = App::new();
    if smoke {
        for (flag, slot) in [
            ("--inventory-view", None),
            ("--tooltip-view", Some(12)),
            ("--meal-view", Some(8)),
            ("--chest-view", Some(pack::SLOTS + 11)),
            ("--cooking-view", None),
        ] {
            if std::env::args().any(|a| a == flag) {
                ui.page = menu::Page::Inventory;
                if flag == "--chest-view" {
                    ui.chest = Some(IVec3::ZERO);
                }
                if flag == "--cooking-view" {
                    ui.fire = Some((smoke::HEARTH, Block::Hearth));
                }
                if let Some(slot) = slot {
                    app.insert_resource(smoke::PreviewSlot(slot));
                }
            }
        }
    }
    #[cfg(debug_assertions)]
    smoke::lan::install(&mut app);
    if smoke
        && std::env::args().any(|a| {
            matches!(
                a.as_str(),
                "--hurt-view"
                    | "--death-view"
                    | "--return-view"
                    | "--revival-view"
                    | "--sprint-view"
            )
        })
    {
        ui.page = menu::Page::Play;
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f64(1. / 60.),
        ));
    }
    let locale = i18n::Locale::load();
    if smoke {
        app.insert_resource(game::server::Server::new(&locale));
    }
    app.insert_resource(locale)
        .init_resource::<game::server::LocalLink>()
        .insert_resource(ClearColor(Color::srgb(0.46, 0.72, 0.94)))
        .insert_resource(AmbientLight {
            color: Color::srgb(0.65, 0.78, 1.),
            brightness: 11000.,
            ..default()
        })
        .insert_resource(if smoke {
            smoke::scene()
        } else {
            World::default()
        })
        .insert_resource(graphics)
        .insert_resource(Controls::load())
        .insert_resource(ui)
        .insert_resource(game::Session {
            menu: !smoke,
            slot: usize::from(!smoke),
            stats: game::Stats {
                creative: !(preview
                    || book
                    || (smoke
                        && std::env::args().any(|a| {
                            matches!(
                                a.as_str(),
                                "--hurt-view"
                                    | "--death-view"
                                    | "--return-view"
                                    | "--revival-view"
                                    | "--sprint-view"
                                    | "--energy-view"
                                    | "--drink-view"
                                    | "--map-view"
                                    | "--hud-view"
                                    | "--welcome-view"
                                    | "--benches-view"
                                    | "--workbench-view"
                                    | "--armorer-view"
                                    | "--leather-view"
                                    | "--parts-view"
                                    | "--workshop-view"
                                    | "--weapons-view"
                                    | "--inventory-view"
                                    | "--chest-view"
                                    | "--tooltip-view"
                                    | "--meal-view"
                                    | "--cooking-view"
                                    | "--campcraft-view"
                                    | "--hearth-view"
                                    | "--nightcamp-view"
                            )
                        }))),
                xp: if preview || book { 640 } else { 0 },
                hp: 20,
                ..default()
            },
            ..default()
        })
        .init_resource::<ChunkEntities>()
        .insert_resource(streaming::GeometryCache::new(
            !smoke || std::env::args().any(|arg| arg == "--mesh-cache"),
        ))
        .add_plugins(
            DefaultPlugins
                .set(streaming::task_pools())
                .set(platform_log::plugin())
                .set(AssetPlugin {
                    file_path: paths::assets().to_string_lossy().into_owned(),
                    ..default()
                })
                .set(WindowPlugin {
                    close_when_requested: false,
                    primary_window: Some(Window {
                        title: "Embervale".into(),
                        visible: !(smoke && std::env::args().any(|a| a == "--hidden")),
                        mode: graphics.screen.initial_mode(),
                        resolution: graphics.size.into(),
                        present_mode: PresentMode::AutoVsync,
                        ..default()
                    }),
                    ..default()
                })
                .set(RenderPlugin {
                    render_creation: RenderCreation::Automatic(WgpuSettings {
                        backends: Some(Backends::PRIMARY),
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_plugins(MaterialPlugin::<ChunkMaterial>::default())
        .add_plugins(MaterialPlugin::<world::water::Surface>::default())
        .add_plugins(MaterialPlugin::<lighting::SkyMaterial>::default());
    bevy::asset::load_internal_asset!(
        app,
        VOXEL_SHADER,
        "../assets/shaders/voxel.wgsl",
        Shader::from_wgsl
    );
    bevy::asset::load_internal_asset!(
        app,
        FIELD_SHADER,
        "../assets/shaders/field.wgsl",
        Shader::from_wgsl
    );
    performance::install(&mut app);
    if test_fullscreen {
        app.add_systems(
            Update,
            smoke::fullscreen
                .before(menu::input)
                .in_set(FramePhase::Input),
        );
    }
    if smoke && std::env::args().any(|a| a == "--profile-render") {
        app.add_plugins(bevy::render::diagnostic::RenderDiagnosticsPlugin);
    }
    app.add_message::<impact::Feedback>()
        .add_message::<impact::Footfall>()
        .init_resource::<target::Aim>()
        .insert_resource(client::Client::new(hud_preview))
        .add_systems(First, graphics::limit_fps.before(bevy::time::TimeSystems))
        .add_systems(Update, graphics::pacing.in_set(FramePhase::Presentation))
        .add_systems(
            PostUpdate,
            (
                nameplates::update.after(bevy::transform::TransformSystems::Propagate),
                lighting::shadows::stabilize
                    .after(bevy::light::SimulationLightSystems::UpdateDirectionalLightCascades)
                    .before(bevy::light::SimulationLightSystems::UpdateLightFrusta),
                lighting::shadows::cull
                    .after(bevy::light::SimulationLightSystems::CheckLightVisibility),
                streaming::occlusion::cull
                    .after(bevy::camera::visibility::VisibilitySystems::CheckVisibility),
            ),
        )
        .add_systems(PreStartup, clouds::setup)
        .add_systems(
            Startup,
            (
                setup,
                lighting::setup,
                hand::setup.after(setup),
                hearth::setup,
                target::setup,
                hud::setup,
                minimap::setup,
                impact::setup,
                fx::setup,
                fx::light_setup,
                life::setup,
                magic::setup,
            ),
        )
        .configure_sets(
            Update,
            (
                FramePhase::Input,
                FramePhase::Gameplay,
                FramePhase::State,
                FramePhase::Presentation,
                FramePhase::Diagnostics,
            )
                .chain(),
        )
        .insert_resource(magic::Wheel::new(book))
        .add_systems(
            Update,
            (menu::input, minimap::route::select, magic::select)
                .chain()
                .in_set(FramePhase::Input),
        )
        .add_systems(Update, music::sync.in_set(FramePhase::Presentation))
        .add_systems(
            Update,
            (
                client::update,
                (game::server::drive, client::receive_local)
                    .chain()
                    .run_if(resource_exists::<game::server::Server>),
                game::exploration::explore.run_if(game::playing),
            )
                .chain()
                .in_set(FramePhase::Gameplay),
        )
        .add_systems(
            Update,
            (game::manage, menu::life_screen, menu::validate_inventory)
                .chain()
                .in_set(FramePhase::State),
        )
        .add_systems(
            Update,
            (
                client::display,
                loot::display,
                hearth::display,
                life::display,
                magic::display,
                magic::hud,
                minimap::update,
                minimap::route::display,
                minimap::clock,
                vitals::needs,
                hud::armor,
                player::contact_shadow,
                magic::move_pointer,
            )
                .in_set(FramePhase::Presentation),
        )
        .add_systems(
            Update,
            (
                graphics::display,
                graphics::apply,
                lighting::sync,
                world::water::update_wake,
                graphics::update_shader_materials,
            )
                .chain()
                .in_set(FramePhase::Presentation),
        )
        .add_systems(Update, rebuild_chunks.in_set(FramePhase::Presentation))
        .add_systems(
            Update,
            interaction::falling_trees.in_set(FramePhase::Presentation),
        )
        .add_systems(Update, menu::render.in_set(FramePhase::Presentation))
        .add_systems(
            Update,
            menu::update_meters
                .after(menu::render)
                .in_set(FramePhase::Presentation),
        )
        .add_systems(
            Update,
            (menu::drag_icon, menu::show_tooltip)
                .after(menu::render)
                .in_set(FramePhase::Presentation),
        )
        .add_systems(
            Update,
            menu::progress
                .after(menu::render)
                .after(rebuild_chunks)
                .in_set(FramePhase::Presentation),
        )
        .add_systems(Update, menu::hotbar.in_set(FramePhase::Presentation))
        .add_systems(
            Update,
            (hand::refresh_skin, hand::portrait, hand::equip).in_set(FramePhase::Presentation),
        )
        .add_systems(Update, target::update.in_set(FramePhase::Presentation))
        .add_systems(
            Update,
            (
                impact::update,
                player::gait,
                impact::debris.after(player::gait).after(client::display),
                impact::pickups,
            )
                .in_set(FramePhase::Presentation),
        )
        .init_resource::<fx::Pulse>()
        .init_resource::<player::Gait>()
        .add_systems(
            Update,
            (fx::screen, fx::sparks.after(fx::screen), fx::lights).in_set(FramePhase::Presentation),
        )
        .add_systems(Update, vitals::update.in_set(FramePhase::Presentation))
        .add_systems(
            Update,
            hud::update_hud
                .after(rebuild_chunks)
                .in_set(FramePhase::Presentation),
        )
        .add_systems(
            Update,
            smoke::smoke_test
                .run_if(move || smoke)
                .in_set(FramePhase::Diagnostics),
        )
        .add_systems(
            PostUpdate,
            (view::follow, player::pose_body, hand::animate)
                .chain()
                .before(bevy::transform::TransformSystems::Propagate),
        )
        .add_systems(
            PostUpdate,
            view::reticle
                .after(view::follow)
                .before(bevy::ui::UiSystems::Layout),
        )
        .add_systems(
            PostUpdate,
            graphics::underwater.after(bevy::transform::TransformSystems::Propagate),
        )
        .run();
}

type TerrainAssets<'w> = (
    ResMut<'w, Assets<StandardMaterial>>,
    ResMut<'w, Assets<ChunkMaterial>>,
    ResMut<'w, Assets<world::water::Surface>>,
);

fn setup(
    mut commands: Commands,
    (mut materials, mut terrain, mut water): TerrainAssets,
    volume: Res<clouds::Volume>,
    mut images: ResMut<Assets<Image>>,
    world: Res<World>,
    mut session: ResMut<game::Session>,
    graphics: Res<graphics::Graphics>,
) {
    if session.slot == 0 {
        if std::env::args()
            .any(|arg| matches!(arg.as_str(), "--spellbook-view" | "--cooldown-view"))
        {
            session.stats.xp = session.stats.xp.max(225);
            session.stats.training.attributes[4..].copy_from_slice(&[2, 2]);
        }
        if std::env::args().any(|a| a == "--outfit-view" || a == "--armor-view") {
            session.stats.gear.clothes = [true; 4];
            if std::env::args().any(|a| a == "--armor-view") {
                session.stats.gear.outer = [Some(game::Layer::Iron); 4];
            }
        }
        session.stats.init_hotbar();
        if std::env::args().any(|a| {
            matches!(
                a.as_str(),
                "--campcraft-view" | "--hearth-view" | "--nightcamp-view" | "--cooking-view"
            )
        }) {
            smoke::camp(&world, &mut session);
        }
        if std::env::args().any(|arg| matches!(arg.as_str(), "--lantern-view" | "--bedrock-view")) {
            session.encounter.magic.light = 45.;
        }
    }
    let atlas = textures::atlas();
    commands.insert_resource(menu::Icons(
        Block::ALL.map(|b| {
            if let Some(i) = b.tool_index() {
                images.add(textures::sprite(&format!("textures/items/stone{i}")))
            } else {
                images.add(textures::icon(&atlas, b))
            }
        }),
        std::array::from_fn(|i| images.add(textures::sprite(&format!("textures/items/basic{i}")))),
        images.add(textures::iron_icon()),
    ));
    let base = StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(images.add(atlas)),
        alpha_mode: AlphaMode::Mask(0.5),
        reflectance: 0.05,
        perceptual_roughness: 1.,
        ..default()
    };
    commands.insert_resource(impact::ChipPaint(materials.add(StandardMaterial {
        unlit: true,
        base_color: Color::linear_rgb(0.82, 0.82, 0.82),
        ..base.clone()
    })));
    commands.insert_resource(TerrainMaterial(
        materials.add(base.clone()),
        terrain.add(ChunkMaterial {
            base,
            extension: TerrainLighting {
                orbit: lighting::SolarTime::default().orbit(),
                lantern: 0.,
                hearths: [Vec4::ZERO; 4],
                foliage: graphics.foliage_params(),
                visuals: graphics.shader_style.terrain_params(),
                cloud_settings: graphics.cloud_params(),
                sky_style: graphics.sky_style(),
                volume: volume.0.clone(),
            },
        }),
        water.add(world::water::Surface {
            orbit: lighting::SolarTime::default().orbit(),
            wake: Vec4::ZERO,
            cloud_settings: graphics.cloud_params(),
            sky_style: graphics.sky_style(),
            volume: volume.0.clone(),
        }),
    ));
    if session.menu {
        commands.spawn(Camera2d);
        commands.spawn((Transform::default(), player::Player::default()));
    } else {
        commands
            .spawn((
                Transform::from_translation(world.spawn()),
                player::Player::default(),
            ))
            .with_child(view::camera());
    }
}
