use super::*;
impl Menu {
    pub fn start() -> Self {
        Self {
            look: Look::load(),
            entries: library::scan(&library::root()).unwrap_or_default(),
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
        let panel = |w| {
            (
                Node {
                    width: px(w),
                    height: px(506),
                    padding: UiRect::all(px(24)),
                    border: UiRect::all(px(2)),
                    justify_content: JustifyContent::SpaceBetween,
                    ..column(8.)
                },
                frame(self.assets),
            )
        };
        p.spawn(Node {
            column_gap: px(22),
            ..row()
        })
        .with_children(|row_parent| {
            row_parent.spawn(panel(486)).with_children(|q| {
                let recent = m.visible().next();
                self.text(
                    q,
                    if recent.is_some() {
                        self.locale.text("home.latest")
                    } else {
                        self.locale.text("home.first")
                    },
                    18.,
                    CREAM,
                );
                self.text(
                    q,
                    recent.map_or_else(
                        || self.locale.text("home.create").to_owned(),
                        |(_, e)| e.display_title(self.locale),
                    ),
                    27.,
                    GOLD,
                );
                if let Some((i, _)) = recent {
                    self.button(q, self.locale.text("home.continue"), Slot(i), true, 428.);
                } else {
                    self.text(q, self.locale.text("home.hint"), 17., CREAM);
                }
                self.button(q, self.locale.text("home.new"), New, recent.is_none(), 428.);
                self.button(
                    q,
                    &self
                        .locale
                        .format("home.worlds", &[("count", &(m.visible().count()))]),
                    Open(Page::Worlds),
                    false,
                    428.,
                );
                self.button(
                    q,
                    self.locale.text("lan.title"),
                    Open(Page::Multiplayer),
                    false,
                    428.,
                );
                q.spawn(row()).with_children(|r| {
                    self.button(
                        r,
                        self.locale.text("home.graphics"),
                        Open(Page::Graphics),
                        false,
                        209.,
                    );
                    self.button(
                        r,
                        self.locale.text("pause.settings"),
                        Open(Page::Settings),
                        false,
                        209.,
                    );
                });
                self.button(q, self.locale.text("home.quit"), Exit, false, 428.);
            });
            row_parent.spawn(panel(268)).with_children(|q| {
                self.text(q, self.locale.text("home.character"), 18., CREAM);
                self.figure(q, 161.);
                self.text(q, self.locale.text(m.look.race.name_key()), 22., CREAM);
                self.button(
                    q,
                    self.locale.text("home.edit"),
                    Open(Page::Editor),
                    false,
                    212.,
                );
            });
        });
    }
    pub(super) fn name_field(&self, p: &mut ChildSpawnerCommands, m: &Menu) {
        self.text(
            p,
            self.locale.format(
                "world.name",
                &[
                    ("count", &(m.name.chars().count())),
                    ("max", &(library::MAX_NAME)),
                ],
            ),
            16.,
            CREAM,
        );
        let text = if m.page == Page::Create && m.name.trim().is_empty() {
            self.locale.text("world.new_name").to_owned()
        } else if m.name.is_empty() {
            self.locale.text("world.type").to_string()
        } else {
            format!("{}{}", m.name, if m.editing { "│" } else { "" })
        };
        self.button(p, &text, Action::Name, m.editing, 530.);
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
            self.button(q, self.locale.text("home.new"), New, true, 230.);
            self.button(
                q,
                if m.trash {
                    self.locale.text("world.list")
                } else {
                    self.locale.text("world.trash")
                },
                Trash(!m.trash),
                false,
                200.,
            );
            self.button(
                q,
                self.locale.text("world.refresh"),
                RefreshWorlds,
                false,
                200.,
            );
        });
        if m.visible().next().is_none() {
            self.text(
                p,
                if m.trash {
                    self.locale.text("world.empty_trash")
                } else {
                    self.locale.text("world.empty_list")
                },
                20.,
                CREAM,
            );
        }
        for (i, e) in m.visible().skip(m.index * PAGE).take(PAGE) {
            p.spawn((
                Node {
                    padding: UiRect::all(px(9)),
                    ..row()
                },
                BackgroundColor(crate::theme::INSET),
                BorderRadius::all(px(14)),
            ))
            .with_children(|q| {
                q.spawn(Node {
                    width: px(332),
                    align_items: AlignItems::Start,
                    ..column(3.)
                })
                .with_children(|r| {
                    self.text(r, e.display_title(self.locale), 17., CREAM);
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
                        14.,
                        GOLD,
                    );
                });
                if m.trash {
                    self.button(q, self.locale.text("world.restore"), Restore(i), true, 165.);
                    self.button(q, self.locale.text("world.purge"), Remove(i), false, 166.);
                } else {
                    self.button(q, self.locale.text("world.play"), Slot(i), true, 103.);
                    self.button(
                        q,
                        self.locale.text("world.rename_short"),
                        Rename(i),
                        false,
                        112.,
                    );
                    self.button(q, self.locale.text("world.delete"), Remove(i), false, 105.);
                }
            });
        }
        p.spawn(row()).with_children(|q| {
            self.button(
                q,
                self.locale.text("world.menu"),
                Back(Page::Home),
                false,
                162.,
            );
            if m.pages() > 1 {
                self.button(
                    q,
                    self.locale.text("world.previous"),
                    Next(false),
                    false,
                    145.,
                );
                self.text(q, format!("{} / {}", m.index + 1, m.pages()), 18., CREAM);
                self.button(q, self.locale.text("world.next"), Next(true), false, 145.);
            }
        });
    }
}
