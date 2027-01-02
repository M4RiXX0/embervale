//! Initial conditions for the isolated render trials.
use super::{any, flag, hud_view};
use crate::{Block, avatar, game, graphics, menu, pack};
use bevy::prelude::*;

pub(crate) fn trained() -> bool {
    any(&["--training-view", "--spellbook-view"])
}

pub(crate) fn freeze_look() -> bool {
    hud_view()
        || any(&[
            "--spellbook-view",
            "--drink-view",
            "--hearth-view",
            "--nightcamp-view",
        ])
}

const MOTION: &[&str] = &[
    "--hurt-view",
    "--death-view",
    "--return-view",
    "--revival-view",
    "--sprint-view",
    "--walk-view",
];

pub(crate) fn survival() -> bool {
    trained()
        || freeze_look()
        || any(MOTION)
        || any(&[
            "--energy-view",
            "--map-view",
            "--benches-view",
            "--workbench-view",
            "--armorer-view",
            "--leather-view",
            "--parts-view",
            "--workshop-view",
            "--weapons-view",
            "--inventory-view",
            "--backpack-view",
            "--bigchest-view",
            "--storage-view",
            "--chest-view",
            "--tooltip-view",
            "--meal-view",
            "--cooking-view",
            "--campcraft-view",
        ])
}

pub(crate) fn configure(app: &mut App, ui: &mut menu::Menu, graphics: &mut graphics::Graphics) {
    use game::workshop::Station;
    use menu::{GraphicsTab, Page, WorkPage};

    if flag("--fullscreen-view") {
        graphics.screen = graphics::Screen::Window;
    }
    for (name, tab) in [
        ("--display-view", GraphicsTab::Display),
        ("--world-view", GraphicsTab::World),
        ("--shadows-view", GraphicsTab::Shadows),
        ("--sky-view", GraphicsTab::Sky),
        ("--nature-view", GraphicsTab::Nature),
    ] {
        if flag(name) {
            ui.page = Page::Graphics;
            ui.pending = *graphics;
            ui.set_preview_sizes();
            ui.graphics_tab = tab;
        }
    }
    if flag("--dropdown-view") {
        ui.page = Page::Graphics;
        ui.pending = *graphics;
        ui.set_preview_sizes();
        ui.select = Some(menu::Select {
            id: "graphics.fps_limit",
            focus: 4,
        });
    }
    if flag("--settings-view") {
        ui.page = Page::Settings;
    }
    if flag("--female-view") {
        ui.look.sex = avatar::Sex::Female;
    }
    if any(&["--portrait-view", "--outfit-view", "--armor-view"]) {
        ui.page = Page::Inventory;
    }
    if flag("--editor-view") {
        ui.page = Page::Editor;
        ui.preview = ui.look;
        ui.angle = -0.3;
    }
    if flag("--features-view") {
        ui.page = Page::Editor;
        ui.preview = avatar::Look {
            race: avatar::Race::Elf,
            sex: avatar::Sex::Female,
            styles: [2, 1, 2, 1],
            colors: [2, 3, 2, 3],
        };
        ui.angle = 0.35;
    }
    if flag("--styles-view") {
        ui.page = Page::Editor;
        ui.preview = ui.look;
        ui.select = Some(menu::Select {
            id: "style.hair",
            focus: 2,
        });
    }
    if flag("--bindings-view") {
        ui.page = Page::Help;
    }
    if any(&[
        "--impact-view",
        "--hunter-view",
        "--behind-view",
        "--front-view",
        "--clean-view",
        "--wall-view",
    ]) {
        ui.page = Page::Play;
    }
    if flag("--map-view") {
        ui.page = Page::Map;
    }
    for (name, page, station) in [
        ("--campcraft-view", WorkPage::Camp, None),
        ("--weapons-view", WorkPage::Basic, None),
        ("--workshop-view", WorkPage::Materials, None),
        ("--benches-view", WorkPage::Benches, None),
        ("--storage-view", WorkPage::Storage, None),
        ("--workbench-view", WorkPage::Stone, Some(Station::Tools)),
        ("--armorer-view", WorkPage::IronArmor, Some(Station::Armor)),
        (
            "--leather-view",
            WorkPage::LeatherArmor,
            Some(Station::Armor),
        ),
        ("--parts-view", WorkPage::Components, Some(Station::Tools)),
    ] {
        if flag(name) {
            ui.station = station;
            ui.page = Page::Inventory;
            ui.workshop = Some(page);
        }
    }
    if flag("--training-view") {
        ui.page = Page::Inventory;
        ui.training = true;
    }
    for (name, slot) in [
        ("--inventory-view", None),
        ("--backpack-view", None),
        ("--catalog-view", None),
        ("--bigchest-view", None),
        ("--tooltip-view", Some(12)),
        ("--meal-view", Some(8)),
        ("--chest-view", Some(pack::CHEST_START + 11)),
        ("--cooking-view", None),
    ] {
        if flag(name) {
            ui.page = Page::Inventory;
            if matches!(name, "--chest-view" | "--bigchest-view") {
                ui.chest = Some(IVec3::ZERO);
            }
            if name == "--cooking-view" {
                ui.fire = Some((super::HEARTH, Block::Hearth));
            }
            if let Some(slot) = slot {
                app.insert_resource(super::PreviewSlot(slot));
            }
        }
    }
    if any(MOTION) {
        ui.page = Page::Play;
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f64(1. / 60.),
        ));
    }
}

pub(crate) fn equip(world: &crate::World, session: &mut game::Session) {
    if any(&["--spellbook-view", "--cooldown-view"]) {
        session.stats.xp = session.stats.xp.max(225);
        session.stats.training.attributes[4..].copy_from_slice(&[2, 2]);
    }
    if any(&["--outfit-view", "--armor-view"]) {
        session.stats.gear.clothes = [true; 4];
        if flag("--armor-view") {
            session.stats.gear.outer = [Some(game::Layer::Iron); 4];
        }
    }
    session.stats.init_hotbar();
    if any(&[
        "--campcraft-view",
        "--hearth-view",
        "--nightcamp-view",
        "--cooking-view",
    ]) {
        super::camp(world, session);
    }
    if any(&["--lantern-view", "--bedrock-view"]) {
        session.encounter.magic.light = 45.;
    }
}
