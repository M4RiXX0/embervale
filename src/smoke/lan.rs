//! Two-process window test. Only tools/dev.py lan supplies both a fresh
//! directory and a unique title. No access to existing saves is required.
use crate::{
    game::{Session, inventory::Order},
    menu::{Action, Menu, Page},
    paths,
};
use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};
#[derive(Resource)]
struct Trial {
    title: String,
    host: bool,
    step: u8,
    frames: u32,
    press: Option<Action>,
}
pub fn install(app: &mut App) {
    let Some(role) =
        std::env::args().find(|a| matches!(a.as_str(), "--lan-trial-host" | "--lan-trial-guest"))
    else {
        return;
    };
    let title = std::env::var("EMBERVALE_LAN_TRIAL").expect("tools/dev.py lan");
    assert!(std::env::var_os("EMBERVALE_DATA").is_some() && !crate::library::root().exists());
    app.insert_resource(Trial {
        title,
        host: role == "--lan-trial-host",
        step: 0,
        frames: 0,
        press: None,
    })
    .add_systems(
        Update,
        press
            .before(crate::menu::input)
            .in_set(crate::FramePhase::Input),
    )
    .add_systems(
        Update,
        drive
            .after(crate::menu::input)
            .in_set(crate::FramePhase::Input),
    );
}
// Exercise the real rendered buttons and the normal input dispatch.
fn press(mut trial: ResMut<Trial>, mut buttons: Query<(&Action, &mut Interaction)>) {
    if let Some(target) = trial.press.take() {
        let (_, mut state) = buttons
            .iter_mut()
            .find(|(action, _)| **action == target)
            .expect("LAN trial button missing");
        *state = Interaction::Pressed;
    }
}
fn drive(
    mut trial: ResMut<Trial>,
    mut menu: ResMut<Menu>,
    s: Res<Session>,
    mut cursor: Single<&mut bevy::window::CursorOptions>,
    mut commands: Commands,
    server: Option<Res<crate::game::server::Server>>,
) {
    trial.frames += 1;
    if trial.frames < 25 && (trial.host || trial.step != 6 || !s.menu) {
        return;
    }
    let mut shot = |label: &str| {
        let path = paths::data().join(format!("{label}.png"));
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
    };
    match (trial.host, trial.step) {
        (_, 0) => shot("home"),
        (true, 1) => trial.press = Some(Action::New),
        (true, 2) if menu.page == Page::Create => {
            assert!(!s.shared);
            menu.name.clone_from(&trial.title);
            trial.press = Some(Action::Share(true));
        }
        (true, 3) if s.shared => trial.press = Some(Action::Mode(false)),
        (true, 4) if !s.stats.creative => shot("create"),
        (true, 5) => trial.press = Some(Action::Create),
        (true, 6)
            if !s.menu
                && server.as_ref().is_some_and(|v| v.connected())
                && menu.page != Page::Loading =>
        {
            menu.page = Page::Pause;
            cursor.visible = true;
            shot("pause");
        }
        // The guest screenshot confirms a round trip before access is revoked.
        (true, 7)
            if paths::data()
                .with_file_name("guest")
                .join("joined.png")
                .is_file() =>
        {
            assert!(server.as_ref().is_some_and(|v| v.connected()));
            trial.press = Some(Action::Share(false));
        }
        (true, 8) if !s.shared && server.as_ref().is_some_and(|v| !v.connected()) => {
            assert_eq!(menu.players, 1);
            shot("private");
        }
        (true, 9 | 12) => trial.press = Some(Action::Leave),
        (true, 10) if s.menu && server.is_none() => trial.press = Some(Action::Slot(0)),
        (true, 11) if !s.menu && menu.page != Page::Loading => {
            assert_eq!(s.title, trial.title);
            assert!(!s.shared && !s.guests.is_empty());
            assert!(server.as_ref().is_some_and(|v| !v.connected()));
            cursor.visible = true;
            menu.page = Page::Pause;
        }
        (false, 1) => trial.press = Some(Action::Open(Page::Multiplayer)),
        (false, 2) if menu.servers.iter().any(|(_, t)| *t == trial.title) => shot("list"),
        (false, 3) => {
            let Some((addr, _)) = menu.servers.iter().find(|(_, t)| *t == trial.title) else {
                return;
            };
            trial.press = Some(Action::Join(*addr));
        }
        (false, 4) if s.remote && menu.page != Page::Loading => {
            assert!(server.is_none());
            menu.page = Page::Play;
            menu.requests.push(Order::Select(4));
        }
        (false, 5) if s.stats.selected == 4 && s.remote && menu.players == 2 => {
            // Focus can belong to either window. Capture the unobscured replica.
            menu.page = Page::Play;
            shot("joined");
        }
        (false, 6) if s.menu => {
            assert!(matches!(s.message, crate::i18n::Message::Key("lan.lost")));
            shot("disconnected");
        }
        (true, 13) | (false, 7) if s.menu && server.is_none() => {
            info!("LAN trial completed");
            commands.write_message(AppExit::Success);
        }
        _ => return,
    }
    trial.step += 1;
    trial.frames = 0;
}
