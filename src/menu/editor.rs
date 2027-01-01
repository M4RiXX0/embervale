use super::*;
impl Style<'_> {
    pub(super) fn figure(&self, p: &mut ChildSpawnerCommands, w: f32) {
        p.spawn((
            ImageNode::new(self.portrait_image.clone()),
            Node {
                width: px(w),
                height: px(w * 1.5),
                ..default()
            },
            BackgroundColor(crate::theme::INSET),
            BorderRadius::all(px(8)),
            FocusPolicy::Pass,
        ));
    }
    pub(super) fn editor(
        &self,
        p: &mut ChildSpawnerCommands,
        m: &Menu,
        images: &mut Assets<Image>,
    ) {
        use crate::avatar::Sex;
        self.heading(p, self.locale.text("editor.title"), GOLD);
        p.spawn(Node {
            column_gap: px(28),
            ..row()
        })
        .with_children(|q| {
            q.spawn(column(10.)).with_children(|r| {
                self.figure(r, 192.);
                r.spawn(row()).with_children(|t| {
                    self.button(t, "<", Action::Turn(-0.45), false, 44.);
                    self.text(t, self.locale.text("editor.rotate"), 17., CREAM);
                    self.button(t, ">", Action::Turn(0.45), false, 44.);
                });
                self.switch(
                    r,
                    self.locale.text("editor.outfit"),
                    !m.hide_outfit,
                    Action::ToggleOutfit,
                    192.,
                );
            });
            q.spawn(column(12.)).with_children(|r| {
                r.spawn(Node {
                    width: px(340),
                    justify_content: JustifyContent::SpaceBetween,
                    ..row()
                })
                .with_children(|line| {
                    line.spawn((
                        ImageNode::new(images.add(crate::vitals::head_image(m.preview))),
                        crate::hud::square(88.),
                        BackgroundColor(crate::theme::INSET),
                        BorderRadius::MAX,
                    ));
                    line.spawn(Node {
                        align_items: AlignItems::FlexStart,
                        ..column(6.)
                    })
                    .with_children(|stats| {
                        let base = m.preview.race.pools(1);
                        let growth = m.preview.race.pools(2);
                        self.text(
                            stats,
                            self.locale
                                .format("editor.base", &[("hp", &base.hp), ("mp", &base.mp)]),
                            17.,
                            GOLD,
                        );
                        self.text(
                            stats,
                            self.locale.format(
                                "editor.growth",
                                &[
                                    ("hp", &(growth.hp - base.hp)),
                                    ("mp", &(growth.mp - base.mp)),
                                ],
                            ),
                            16.,
                            crate::theme::MUTED,
                        );
                    });
                });
                let mut field = |key, choices, current, up| {
                    r.spawn(Node {
                        width: px(340),
                        justify_content: JustifyContent::SpaceBetween,
                        ..row()
                    })
                    .with_children(|line| {
                        self.text(line, self.locale.text(key), 17., CREAM);
                        self.select(line, key, choices, current, 202., up);
                    });
                };
                field(
                    "editor.race",
                    Race::ALL
                        .into_iter()
                        .map(|race| {
                            (
                                self.locale.text(race.name_key()).to_owned(),
                                Action::Race(race),
                            )
                        })
                        .collect(),
                    Race::ALL.iter().position(|&r| r == m.preview.race).unwrap(),
                    false,
                );
                field(
                    "editor.sex",
                    vec![
                        (
                            self.locale.text("editor.male").to_owned(),
                            Action::Sex(Sex::Male),
                        ),
                        (
                            self.locale.text("editor.female").to_owned(),
                            Action::Sex(Sex::Female),
                        ),
                    ],
                    usize::from(m.preview.sex == Sex::Female),
                    false,
                );
                for (i, &(heading, choices)) in crate::avatar::FEATURES.iter().enumerate() {
                    let current = m.preview.styles[i];
                    let items = choices
                        .iter()
                        .enumerate()
                        .map(|(index, key)| {
                            (
                                self.locale.text(key).to_owned(),
                                Action::Feature(i, index as i32 - current as i32),
                            )
                        })
                        .collect();
                    field(heading, items, current, i > 0);
                }
            });
            q.spawn(Node {
                align_items: AlignItems::FlexStart,
                ..column(12.)
            })
            .with_children(|r| {
                for (i, (title, palette)) in m.preview.palettes().into_iter().enumerate() {
                    self.text(r, self.locale.text(title), 17., CREAM);
                    r.spawn(Node {
                        column_gap: px(6),
                        ..row()
                    })
                    .with_children(|t| {
                        for (j, c) in palette.into_iter().enumerate() {
                            let on = m.preview.colors[i] == j;
                            t.spawn((
                                Button,
                                Action::Swatch(i, j),
                                Accent(on),
                                BackgroundColor(paint(on, false)),
                                edge(on, false),
                                Node {
                                    width: px(42),
                                    height: px(42),
                                    padding: UiRect::all(px(4)),
                                    border: UiRect::all(px(2)),
                                    ..default()
                                },
                                BorderRadius::MAX,
                            ))
                            .with_child((
                                Node {
                                    width: percent(100),
                                    height: percent(100),
                                    ..default()
                                },
                                BackgroundColor(crate::avatar::color(c)),
                                BorderRadius::MAX,
                                FocusPolicy::Pass,
                            ));
                        }
                    });
                }
            });
        });
        divider(p);
        p.spawn(row()).with_children(|q| {
            self.button(
                q,
                self.locale.text("common.cancel"),
                Action::Back(Page::Home),
                false,
                196.,
            );
            self.button(
                q,
                self.locale.text("editor.save"),
                Action::SaveLook,
                true,
                224.,
            );
        });
    }
}
