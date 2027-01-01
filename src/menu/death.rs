//! Death is a server state. Keep the screen until a confirmed return, even
//! when the client has sent its request but the LAN update is still in flight.
use super::*;

pub fn life_screen(
    mut menu: ResMut<Menu>,
    session: Res<Session>,
    mut cursor: Single<&mut CursorOptions>,
    mouse: Res<ButtonInput<MouseButton>>,
    window: Single<&Window>,
) {
    if session.menu {
        return;
    }
    if session.death.is_some() && menu.page != Page::Death {
        menu.requests.clear();
        menu.picked = None;
        menu.drag = None;
        menu.capture = None;
        menu.chest = None;
        menu.fire = None;
        menu.station = None;
        menu.workshop = None;
        menu.training = false;
        menu.select = None;
        menu.page = Page::Death;
        cursor.visible = true;
        cursor.grab_mode = CursorGrabMode::None;
    } else if session.death.is_none() && menu.page == Page::Death {
        menu.respawn = false;
        if window.focused || session.slot == 0 {
            menu.resume(&mut cursor, &mouse);
        } else {
            menu.page = Page::Play;
        }
    }
}

impl Style<'_> {
    pub(super) fn death(
        &self,
        parent: &mut ChildSpawnerCommands,
        s: &Session,
        art: &crate::fx::Art,
    ) {
        use crate::game::Death;
        let Some(cause) = s.death else { return };
        let reason = match cause {
            Death::Void => "death.void",
            Death::Fall => "death.fall",
            Death::Attack => "death.attack",
        };
        parent.spawn((
            crate::fx::Crest,
            Node {
                width: px(456),
                height: px(152),
                ..default()
            },
            ImageNode::new(art.crest.clone()),
            FocusPolicy::Pass,
        ));
        self.text(
            parent,
            self.locale.text("death.title"),
            62.,
            Color::srgb_u8(255, 232, 189),
        );
        self.text(parent, self.locale.text(reason), 24., CREAM);
        if let Some([x, y, z]) = s.navigation.grave {
            self.text(
                parent,
                self.locale
                    .format("death.grave", &[("x", &x), ("y", &y), ("z", &z)]),
                18.,
                GOLD,
            );
        }
        parent
            .spawn(Node {
                margin: UiRect::vertical(px(16)),
                ..column(14.)
            })
            .with_children(|p| {
                self.text(p, self.locale.text("death.kept"), 18., CREAM);
                self.button(
                    p,
                    self.locale.text("death.return"),
                    Action::Respawn,
                    true,
                    332.,
                );
                self.button(
                    p,
                    self.locale
                        .text(if s.remote { "lan.leave" } else { "pause.leave" }),
                    Action::Leave,
                    false,
                    332.,
                );
            });
        if !s.message.is_empty() {
            self.text(parent, s.message.render(self.locale), 17., GOLD);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_the_pause_menu_tree_stops_a_loaded_local_game() {
        let mut m = Menu::default();
        for page in [Page::Play, Page::Map, Page::Inventory, Page::Death] {
            m.page = page;
            assert!(!m.requests_pause());
        }
        for page in [Page::Pause, Page::Settings, Page::Help, Page::Graphics] {
            m.page = page;
            assert!(m.requests_pause());
        }
    }
}
