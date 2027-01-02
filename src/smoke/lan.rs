//! LAN window test. Only tools/dev.py lan supplies both a fresh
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
    dedicated: bool,
    paused_at: Option<crate::lighting::SolarTime>,
    step: u8,
    frames: u32,
    press: Option<Action>,
    restore_unfocused: bool,
}
pub fn install(app: &mut App) {
    let Some(role) = super::args().find(|&a| {
        matches!(
            a,
            "--lan-trial-host" | "--lan-trial-guest" | "--lan-trial-solo"
        )
    }) else {
        return;
    };
    let title = std::env::var("EMBERVALE_LAN_TRIAL").expect("tools/dev.py lan");
    assert!(std::env::var_os("EMBERVALE_DATA").is_some() && !crate::library::root().exists());
    app.insert_resource(Trial {
        title,
        host: role == "--lan-trial-host",
        dedicated: role == "--lan-trial-solo",
        paused_at: None,
        step: 0,
        frames: 0,
        press: None,
        restore_unfocused: false,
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
fn press(
    mut trial: ResMut<Trial>,
    mut buttons: Query<(&Action, &mut Interaction)>,
    mut window: Single<&mut Window>,
) {
    if let Some(target) = trial.press.take() {
        // The guest may own OS focus. Simulate it for just the host's
        // dropdown click, otherwise input dismisses the list on focus loss.
        if matches!(target, Action::Mode(_)) && !window.focused {
            trial.restore_unfocused = true;
            window.bypass_change_detection().focused = true;
        }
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
    mut s: ResMut<Session>,
    sun: Res<crate::lighting::SolarTime>,
    window: Single<(&mut bevy::window::CursorOptions, &mut Window)>,
    mut commands: Commands,
    server: Option<Res<crate::game::server::Server>>,
) {
    let (mut cursor, mut window) = window.into_inner();
    if std::mem::take(&mut trial.restore_unfocused) {
        window.bypass_change_detection().focused = false;
    }
    trial.frames += 1;
    let dropdown = trial.host && trial.step == 3 && menu.select.is_some();
    if trial.frames < 12 && !dropdown && (trial.host || trial.step != 6 || !s.menu) {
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
        (true, 1 | 10) if menu.page == Page::Home => {
            trial.press = Some(Action::Open(Page::Worlds));
            trial.frames = 0;
            return;
        }
        (true, 1) if menu.page == Page::Worlds => {
            shot("empty");
            trial.press = Some(Action::New);
        }
        (true, 2) if menu.page == Page::Create => {
            assert!(!s.shared);
            menu.name.clone_from(&trial.title);
            trial.press = Some(Action::Share(true));
        }
        (true, 3) if s.shared && menu.select.is_none() => {
            trial.press = Some(Action::Expand(crate::menu::Select {
                id: "world.mode",
                focus: usize::from(s.stats.creative),
            }));
            trial.frames = 0;
            return;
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
            trial.paused_at = Some(sun.clone());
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
            assert_ne!(trial.paused_at.as_ref(), Some(&*sun));
            assert!(!s.paused);
            trial.press = Some(Action::Share(false));
        }
        (true, 8) if !s.shared && server.as_ref().is_some_and(|v| !v.connected()) => {
            assert_eq!(menu.players, 1);
            assert!(s.paused);
            shot("private");
        }
        (true, 9) => trial.press = Some(Action::Leave),
        (true, 10) if menu.page == Page::Worlds && s.menu && server.is_none() => {
            shot("worlds");
            trial.press = Some(Action::Slot(0));
        }
        (true, 11) if !s.menu && menu.page != Page::Loading => {
            assert_eq!(s.title, trial.title);
            assert!(!s.shared && !s.guests.is_empty());
            assert!(server.as_ref().is_some_and(|v| !v.connected()));
            cursor.visible = true;
            trial.paused_at = Some(sun.clone());
            menu.page = Page::Inventory;
            menu.requests.push(Order::Select(2));
        }
        (true, 12) if menu.page == Page::Inventory && s.stats.selected == 2 => {
            assert_ne!(trial.paused_at.as_ref(), Some(&*sun));
            assert!(!s.paused);
            shot("inventory");
        }
        (true, 13) => s.charge_hit(99),
        (true, 14) if menu.page == Page::Death => {
            assert!(s.death.is_some() && cursor.visible);
            shot("fallen");
            trial.press = Some(Action::Respawn);
        }
        (true, 15) if menu.page == Page::Play && s.death.is_none() => {
            assert_eq!(s.stats.selected, 2);
            assert_eq!(s.stats.hp, s.stats.pools().hp);
            cursor.visible = true;
            menu.page = Page::Pause;
            trial.paused_at = Some(sun.clone());
        }
        (true, 16) => {
            assert!(s.paused);
            assert_eq!(trial.paused_at.as_ref(), Some(&*sun));
            trial.press = Some(Action::Leave);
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
        (false, 5) if s.stats.selected == 4 && s.remote && trial.dedicated && menu.players == 1 => {
            menu.page = Page::Pause;
            cursor.visible = true;
            trial.paused_at = Some(sun.clone());
        }
        (false, 6) if trial.dedicated && s.remote && trial.paused_at.as_ref() != Some(&*sun) => {
            assert!(!s.paused);
            assert_eq!(menu.players, 1);
            shot("running");
            trial.press = Some(Action::Leave);
        }
        (false, 5)
            if s.stats.selected == 4 && s.remote && !trial.dedicated && menu.players == 2 =>
        {
            // Focus can belong to either window. Capture the unobscured replica.
            menu.page = Page::Play;
            shot("joined");
        }
        (false, 6) if s.menu && !trial.dedicated => {
            assert!(matches!(s.message, crate::i18n::Message::Key("lan.lost")));
            shot("disconnected");
        }
        (true, 17) | (false, 7) if s.menu && server.is_none() => {
            info!("LAN trial completed");
            commands.write_message(AppExit::Success);
        }
        _ => return,
    }
    debug!("LAN trial step {} completed", trial.step);
    trial.step += 1;
    trial.frames = 0;
}
