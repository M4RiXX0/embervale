#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod avatar;
mod controls;
mod data;
mod game;
mod graphics;
mod hand;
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
mod pack;
mod paths;
mod player;
mod smoke;
mod streaming;
mod target;
mod textures;
mod theme;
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
    #[uniform(100)]
    lantern: f32,
    #[uniform(101)]
    visuals: Vec4,
}

impl bevy::pbr::MaterialExtension for TerrainLighting {
    fn fragment_shader() -> bevy::shader::ShaderRef {
        "shaders/terrain.wgsl".into()
    }

    fn prepass_fragment_shader() -> bevy::shader::ShaderRef {
        "shaders/terrain_depth.wgsl".into()
    }
}

fn main() {
    let smoke = std::env::args().any(|a| a == "--smoke-test");
    let hud_preview = smoke && std::env::args().any(|a| a == "--hud-view" || a == "--drink-view");
    let preview = smoke && std::env::args().any(|a| a == "--training-view");
    let book = smoke && std::env::args().any(|a| a == "--spellbook-view");
    let mut ui = menu::Menu::start();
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
    if smoke && std::env::args().any(|a| a == "--bindings-view") {
        ui.page = menu::Page::Help;
    }
    if smoke && std::env::args().any(|a| a == "--map-view") {
        ui.page = menu::Page::Map;
    }
    if smoke && std::env::args().any(|a| a == "--weapons-view") {
        ui.page = menu::Page::Inventory;
        ui.workshop = Some(2);
    }
    if smoke && std::env::args().any(|a| a == "--workshop-view") {
        ui.page = menu::Page::Inventory;
        ui.workshop = Some(0);
    }
    if preview {
        ui.page = menu::Page::Inventory;
        ui.training = true;
    }
    let mut app = App::new();
    app.insert_resource(i18n::Locale::load())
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
        .insert_resource(graphics::Graphics::load())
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
                                "--energy-view"
                                    | "--drink-view"
                                    | "--map-view"
                                    | "--hud-view"
                                    | "--workshop-view"
                                    | "--weapons-view"
                            )
                        }))),
                xp: if preview || book { 640 } else { 0 },
                hp: 20,
                ..default()
            },
            ..default()
        })
        .init_resource::<ChunkEntities>()
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    file_path: paths::assets().to_string_lossy().into_owned(),
                    ..default()
                })
                .set(WindowPlugin {
                    close_when_requested: false,
                    primary_window: Some(Window {
                        title: "Embervale".into(),
                        resolution: (1280, 720).into(),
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
    if smoke && std::env::args().any(|a| a == "--profile-render") {
        app.add_plugins(bevy::render::diagnostic::RenderDiagnosticsPlugin);
    }
    app.init_resource::<target::Aim>()
        .add_systems(First, graphics::limit_fps.before(bevy::time::TimeSystems))
        .add_systems(Update, graphics::pacing.in_set(FramePhase::Presentation))
        .add_systems(
            PostUpdate,
            nameplates::update.after(bevy::transform::TransformSystems::Propagate),
        )
        .add_systems(
            Startup,
            (
                setup,
                lighting::setup,
                hand::setup.after(setup),
                target::setup,
                hud::setup,
                minimap::setup,
                impact::setup,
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
            (menu::input, magic::select)
                .chain()
                .in_set(FramePhase::Input),
        )
        .add_systems(Update, music::sync.in_set(FramePhase::Presentation))
        .add_systems(
            Update,
            (
                player::look
                    .run_if(magic::free_input)
                    .run_if(move || !hud_preview),
                life::tick,
                interaction::grow_trees,
                player::movement,
                interaction::edit_blocks.run_if(magic::free_input),
                loot::simulate,
            )
                .chain()
                .run_if(game::playing)
                .in_set(FramePhase::Gameplay),
        )
        .add_systems(
            Update,
            lighting::update
                .run_if(game::playing)
                .in_set(FramePhase::Gameplay),
        )
        .add_systems(Update, game::manage.in_set(FramePhase::State))
        .add_systems(
            Update,
            (
                loot::display,
                life::display,
                magic::display,
                magic::hud,
                minimap::update,
                hud::held_item,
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
                graphics::underwater,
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
            (menu::drag_icon, menu::tool_details)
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
        .add_systems(
            Update,
            target::update
                .after(interaction::edit_blocks)
                .in_set(FramePhase::Presentation),
        )
        .add_systems(
            Update,
            impact::update
                .after(interaction::edit_blocks)
                .in_set(FramePhase::Presentation),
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
            (player::pose_body, hand::animate)
                .chain()
                .before(bevy::transform::TransformSystems::Propagate),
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
    ));
    let base = StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(images.add(atlas)),
        alpha_mode: AlphaMode::Mask(0.5),
        reflectance: 0.05,
        perceptual_roughness: 1.,
        ..default()
    };
    commands.insert_resource(TerrainMaterial(
        materials.add(base.clone()),
        terrain.add(ChunkMaterial {
            base,
            extension: TerrainLighting {
                lantern: 0.,
                visuals: graphics.shader_style.terrain_params(),
            },
        }),
        water.add(world::water::Surface { wake: Vec4::ZERO }),
    ));
    if session.menu {
        commands.spawn(Camera2d);
        commands.spawn((Transform::default(), player::Player::default()));
    } else {
        commands.spawn((
            Camera3d::default(),
            lighting::camera(),
            Transform::from_translation(world.spawn()),
            player::Player::default(),
        ));
    }
}
