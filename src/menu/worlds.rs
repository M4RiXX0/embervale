use super::*;
impl Menu {
    pub fn start() -> Self {
        Self {
            look: Look::load(),
            ..default()
        }
    }
    pub(super) fn refresh(&mut self, s: &mut Session) {
        match library::scan(&library::root()) {
            Ok(entries) => self.entries = entries,
            Err(e) => {
                self.entries.clear();
                s.notify(crate::i18n::Message::ReadError(e.to_string()));
            }
        }
        self.revision += 1;
        self.index = self.index.min(self.pages() - 1);
    }
    fn visible(&self) -> impl Iterator<Item = (usize, &Entry)> {
        self.entries
            .iter()
            .enumerate()
            .filter(|(_, e)| e.trash == self.trash)
    }
    fn pages(&self) -> usize {
        self.visible().count().div_ceil(PAGE).max(1)
    }
    pub(super) fn world_action(
        &mut self,
        a: Action,
        s: &mut Session,
        locale: &crate::i18n::Locale,
    ) {
        use Action::*;
        let result = match a {
            New => {
                self.name.clear();
                self.editing = true;
                self.page = Page::Create;
                s.settings = default();
                s.shared = false;
                self.trash = false;
                return;
            }
            Name => {
                self.editing = true;
                return;
            }
            Next(forward) => {
                self.index = if forward {
                    (self.index + 1) % self.pages()
                } else {
                    (self.index + self.pages() - 1) % self.pages()
                };
                return;
            }
            RefreshWorlds => {
                self.refresh(s);
                return;
            }
            Trash(show) => {
                self.trash = show;
                self.index = 0;
                self.refresh(s);
                return;
            }
            Slot(i) => {
                let e = &self.entries[i];
                if e.trash || e.check().is_err() {
                    self.refresh(s);
                    s.notify("world.changed");
                    return;
                }
                s.file = e.file.clone();
                s.title = e.title.clone();
                s.slot = e.id;
                self.launch = Some(false);
                return;
            }
            Create => {
                match library::new_world(
                    &library::root(),
                    &self.name,
                    locale.text("world.new_name"),
                ) {
                    Ok((id, file, title)) => {
                        s.file = file;
                        s.slot = id;
                        s.title = title;
                        self.launch = Some(true);
                    }
                    Err(e) => {
                        self.editing = true;
                        s.notify(crate::i18n::Message::FileError(e.to_string()));
                    }
                }
                return;
            }
            Rename(i) => {
                self.selected = i;
                self.name = self.entries[i].display_title(locale);
                self.editing = true;
                self.page = Page::Rename;
                return;
            }
            Remove(i) => {
                self.selected = i;
                self.page = Page::Confirm;
                return;
            }
            SaveName => self.entries[self.selected].change(Some(&self.name)),
            Restore(i) => self.entries[i].change(None),
            Confirm => {
                let e = &self.entries[self.selected];
                if e.trash { e.purge() } else { e.change(None) }
            }
            _ => unreachable!(),
        };
        match result {
            Ok(()) => {
                self.page = Page::Worlds;
                self.refresh(s);
                s.notify(match a {
                    SaveName => "world.renamed",
                    Restore(_) => "world.restored",
                    Confirm if self.trash => "world.deleted",
                    _ => "world.trashed",
                });
            }
            Err(e) => {
                self.editing = self.page == Page::Rename;
                s.notify(crate::i18n::Message::FileError(e.to_string()));
            }
        }
    }
}
impl Style<'_> {
    pub(super) fn home(&self, p: &mut ChildSpawnerCommands, m: &Menu) {
        use Action::*;
        p.spawn(Node {
            column_gap: px(16),
            ..row()
        })
        .with_children(|row| {
            row.spawn((
                Node {
                    width: px(370),
                    height: px(386),
                    padding: UiRect::all(px(24)),
                    border: UiRect::all(px(1)),
                    justify_content: JustifyContent::Center,
                    ..column(12.)
                },
                frame(),
            ))
            .with_children(|q| {
                q.spawn((
                    Button,
                    Open(Page::Worlds),
                    Accent(true),
                    Node {
                        width: px(320),
                        height: px(66),
                        border: UiRect::all(px(1)),
                        justify_content: JustifyContent::Center,
                        ..super::row()
                    },
                    BackgroundColor(paint(true, false)),
                    edge(true, false),
                    BorderRadius::all(px(12)),
                    BoxShadow::new(
                        crate::theme::FOCUS.with_alpha(0.13),
                        px(0),
                        px(3),
                        px(0),
                        px(16),
                    ),
                ))
                .with_children(|button| {
                    self.image(button, "play", 26., 26.);
                    self.text(button, self.locale.text("home.play"), 26., CREAM);
                });
                self.button(
                    q,
                    self.locale.text("lan.title"),
                    Open(Page::Multiplayer),
                    false,
                    320.,
                );
                divider(q);
                self.button(
                    q,
                    self.locale.text("pause.settings"),
                    Open(Page::Settings),
                    false,
                    320.,
                );
                self.button(
                    q,
                    self.locale.text("home.controls"),
                    Open(Page::Help),
                    false,
                    320.,
                );
                self.button(q, self.locale.text("home.quit"), Exit, false, 320.);
            });
            row.spawn((
                Node {
                    width: px(248),
                    height: px(386),
                    padding: UiRect::all(px(18)),
                    border: UiRect::all(px(1)),
                    justify_content: JustifyContent::SpaceBetween,
                    ..column(6.)
                },
                frame(),
            ))
            .with_children(|q| {
                self.text(
                    q,
                    self.locale.text("home.character"),
                    14.,
                    crate::theme::MUTED,
                );
                self.figure(q, 154.);
                self.text(q, self.locale.text(m.look.race.name_key()), 21., GOLD);
                self.button(
                    q,
                    self.locale.text("home.edit"),
                    Open(Page::Editor),
                    false,
                    210.,
                );
            });
        });
    }
    pub(super) fn name_field(&self, p: &mut ChildSpawnerCommands, m: &Menu) {
        p.spawn(Node {
            width: px(530),
            align_items: AlignItems::Start,
            ..column(7.)
        })
        .with_children(|q| {
            self.text(
                q,
                self.locale.format(
                    "world.name",
                    &[
                        ("count", &m.name.chars().count()),
                        ("max", &library::MAX_NAME),
                    ],
                ),
                16.,
                crate::theme::MUTED,
            );
            q.spawn((
                Button,
                Action::Name,
                Accent(m.editing),
                edge(m.editing, false),
                BackgroundColor(paint(m.editing, false)),
                Node {
                    width: percent(100),
                    height: px(46),
                    padding: UiRect::horizontal(px(14)),
                    border: UiRect::all(px(1)),
                    ..row()
                },
                BorderRadius::all(px(9)),
            ))
            .with_children(|field| {
                if m.name.is_empty() {
                    let placeholder = self.locale.text(if m.page == Page::Create {
                        "world.new_name"
                    } else {
                        "world.type"
                    });
                    self.text(
                        field,
                        format!("{}{placeholder}", if m.editing { "│ " } else { "" }),
                        18.,
                        crate::theme::MUTED,
                    );
                } else {
                    self.text(
                        field,
                        format!("{}{}", m.name, if m.editing { "│" } else { "" }),
                        18.,
                        CREAM,
                    );
                }
            });
        });
    }

    fn empty_list(&self, p: &mut ChildSpawnerCommands, width: f32, icon: &str, label: &str) {
        p.spawn((
            Node {
                width: px(width),
                height: px(140),
                justify_content: JustifyContent::Center,
                ..column(12.)
            },
            BackgroundColor(crate::theme::INSET),
            BorderRadius::all(px(12)),
        ))
        .with_children(|q| {
            self.image(q, icon, 40., 40.);
            self.text(q, self.locale.text(label), 18., crate::theme::MUTED);
        });
    }

    fn browse(&self, p: &mut ChildSpawnerCommands, page: usize, total: usize) {
        p.spawn(row()).with_children(|q| {
            self.button(
                q,
                self.locale.text("world.back"),
                Action::Back(Page::Home),
                false,
                162.,
            );
            if total > 1 {
                self.button(
                    q,
                    self.locale.text("world.previous"),
                    Action::Next(false),
                    false,
                    145.,
                );
                self.text(q, format!("{} / {}", page + 1, total), 18., CREAM);
                self.button(
                    q,
                    self.locale.text("world.next"),
                    Action::Next(true),
                    false,
                    145.,
                );
            }
        });
    }

    pub(super) fn multiplayer(&self, p: &mut ChildSpawnerCommands, m: &Menu) {
        self.heading(p, self.locale.text("lan.title"), GOLD);
        if m.connecting || m.servers.is_empty() {
            self.empty_list(
                p,
                594.,
                "world",
                if m.connecting {
                    "lan.connecting"
                } else {
                    "lan.search"
                },
            );
        } else {
            for (addr, title) in m.servers.iter().skip(m.index * 6).take(6) {
                p.spawn((
                    Button,
                    Action::Join(*addr),
                    Accent(false),
                    edge(false, false),
                    BackgroundColor(paint(false, false)),
                    BorderRadius::all(px(11)),
                    Node {
                        width: px(594),
                        height: px(68),
                        padding: UiRect::horizontal(px(16)),
                        border: UiRect::all(px(1)),
                        column_gap: px(15),
                        ..row()
                    },
                ))
                .with_children(|line| {
                    self.image(line, "world", 31., 31.);
                    line.spawn(Node {
                        align_items: AlignItems::Start,
                        flex_grow: 1.,
                        ..column(3.)
                    })
                    .with_children(|labels| {
                        self.text(labels, title, 18., CREAM);
                        self.text(labels, addr.to_string(), 15., crate::theme::MUTED);
                    });
                    self.text(line, self.locale.text("lan.join"), 17., crate::theme::FOCUS);
                    self.image(line, "play", 18., 18.);
                });
            }
        }
        self.browse(
            p,
            m.index,
            if m.connecting {
                1
            } else {
                m.servers.len().div_ceil(6)
            },
        );
    }

    pub(super) fn worlds(&self, p: &mut ChildSpawnerCommands, m: &Menu) {
        use Action::*;
        let back = Back(Page::Worlds);
        if m.page == Page::Confirm {
            let e = &m.entries[m.selected];
            self.heading(
                p,
                if e.trash {
                    self.locale.text("world.delete_question")
                } else {
                    self.locale.text("world.trash_question")
                },
                Color::srgb_u8(255, 154, 124),
            );
            self.text(p, e.display_title(self.locale), 24., CREAM);
            self.text(
                p,
                if e.trash {
                    self.locale.text("world.permanent")
                } else {
                    self.locale.text("world.recoverable")
                },
                17.,
                GOLD,
            );
            p.spawn(row()).with_children(|q| {
                self.button(q, self.locale.text("common.cancel"), back, true, 210.);
                self.button(
                    q,
                    if e.trash {
                        self.locale.text("world.delete_forever")
                    } else {
                        self.locale.text("world.move")
                    },
                    Confirm,
                    false,
                    210.,
                );
            });
            return;
        }
        if m.page == Page::Rename {
            self.heading(p, self.locale.text("world.rename"), GOLD);
            self.name_field(p, m);
            p.spawn(row()).with_children(|q| {
                self.button(q, self.locale.text("common.cancel"), back, false, 210.);
                self.button(q, self.locale.text("world.save_name"), SaveName, true, 210.);
            });
            return;
        }
        self.heading(
            p,
            format!(
                "{}    ·    {}",
                if m.trash {
                    self.locale.text("world.trash")
                } else {
                    self.locale.text("world.list")
                },
                m.visible().count()
            ),
            GOLD,
        );
        p.spawn(row()).with_children(|q| {
            self.button(q, self.locale.text("home.new"), New, true, 290.);
            self.button(
                q,
                if m.trash {
                    self.locale.text("world.list")
                } else {
                    self.locale.text("world.trash")
                },
                Trash(!m.trash),
                false,
                210.,
            );
            self.button(
                q,
                self.locale.text("world.refresh"),
                RefreshWorlds,
                false,
                210.,
            );
        });
        if m.visible().next().is_none() {
            let (icon, label) = if m.trash {
                ("trash", "world.empty_trash")
            } else {
                ("world", "world.empty_list")
            };
            self.empty_list(p, 730., icon, label);
        }
        for (i, e) in m.visible().skip(m.index * PAGE).take(PAGE) {
            p.spawn((
                Node {
                    width: px(730),
                    min_height: px(68),
                    padding: UiRect::all(px(10)),
                    ..row()
                },
                BackgroundColor(crate::theme::INSET),
                BorderRadius::all(px(14)),
            ))
            .with_children(|q| {
                self.image(q, if m.trash { "trash" } else { "world" }, 29., 29.);
                q.spawn(Node {
                    flex_grow: 1.,
                    flex_basis: px(0),
                    min_width: px(0),
                    align_items: AlignItems::Start,
                    ..column(3.)
                })
                .with_children(|r| {
                    self.text(r, e.display_title(self.locale), 18., CREAM);
                    let mins = e.modified.elapsed().unwrap_or_default().as_secs() / 60;
                    let age = match mins {
                        0 => self.locale.text("world.now").into(),
                        1..60 => self.locale.format("world.minutes", &[("mins", &(mins))]),
                        60..1440 => self
                            .locale
                            .format("world.hours", &[("hours", &(mins / 60))]),
                        _ => self
                            .locale
                            .format("world.days", &[("days", &(mins / 1440))]),
                    };
                    self.text(
                        r,
                        format!("{age}    ·    {} KB", e.bytes.div_ceil(1024)),
                        15.,
                        crate::theme::MUTED,
                    );
                });
                if m.trash {
                    self.button(q, self.locale.text("world.restore"), Restore(i), true, 175.);
                    self.button(q, self.locale.text("world.purge"), Remove(i), false, 178.);
                } else {
                    self.button(q, self.locale.text("world.play"), Slot(i), true, 103.);
                    self.button(
                        q,
                        self.locale.text("world.rename_short"),
                        Rename(i),
                        false,
                        135.,
                    );
                    self.button(q, self.locale.text("world.delete"), Remove(i), false, 105.);
                }
            });
        }
        self.browse(p, m.index, m.pages());
    }
}
