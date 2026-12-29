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
            BackgroundColor(Color::srgb_u8(22, 45, 63)),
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
        self.text(p, self.locale.text("editor.title"), 30., CREAM);
        p.spawn(Node {
            column_gap: px(20),
            ..row()
        })
        .with_children(|q| {
            q.spawn(column(7.)).with_children(|r| {
                self.text(r, self.locale.text("editor.race"), 16., GOLD);
                for race in Race::ALL {
                    self.button(
                        r,
                        self.locale.text(race.name_key()),
                        Action::Race(race),
                        m.preview.race == race,
                        180.,
                    );
                }
            });
            q.spawn(column(8.)).with_children(|r| {
                r.spawn(row()).with_children(|t| {
                    use crate::avatar::Sex;
                    for (sex, key) in [(Sex::Male, "editor.male"), (Sex::Female, "editor.female")] {
                        self.button(
                            t,
                            self.locale.text(key),
                            Action::Sex(sex),
                            m.preview.sex == sex,
                            124.,
                        );
                    }
                });
                self.figure(r, 160.);
                self.switch(
                    r,
                    !m.hide_outfit,
                    Action::ToggleOutfit,
                    self.locale.text("editor.outfit"),
                );
                let base = m.preview.race.pools(1);
                self.text(
                    r,
                    self.locale
                        .format("editor.base", &[("hp", &base.hp), ("mp", &base.mp)]),
                    17.,
                    GOLD,
                );
                r.spawn(row()).with_children(|t| {
                    self.button(t, "<", Action::Turn(-0.45), false, 52.);
                    self.text(t, self.locale.text("editor.rotate"), 18., CREAM);
                    self.button(t, ">", Action::Turn(0.45), false, 52.);
                });
            });
            q.spawn(column(6.)).with_children(|r| {
                r.spawn((
                    ImageNode::new(images.add(crate::vitals::head_image(m.preview))),
                    Node {
                        width: px(112),
                        height: px(112),
                        ..default()
                    },
                    BackgroundColor(Color::srgb_u8(20, 45, 70)),
                    BorderRadius::MAX,
                ));
                for (i, (heading, choices)) in crate::avatar::FEATURES.iter().enumerate() {
                    self.text(r, self.locale.text(heading), 16., GOLD);
                    r.spawn(row()).with_children(|t| {
                        self.button(t, "<", Action::Feature(i, -1), false, 40.);
                        t.spawn(Node {
                            width: px(130),
                            justify_content: JustifyContent::Center,
                            ..default()
                        })
                        .with_children(|label| {
                            self.text(
                                label,
                                self.locale.text(choices[m.preview.styles[i]]),
                                17.,
                                CREAM,
                            );
                        });
                        self.button(t, ">", Action::Feature(i, 1), false, 40.);
                    });
                }
            });
            q.spawn(column(13.)).with_children(|r| {
                for (i, (title, palette)) in m.preview.palettes().into_iter().enumerate() {
                    self.text(r, self.locale.text(title), 19., GOLD);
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
                                    width: px(48),
                                    height: px(48),
                                    padding: UiRect::all(px(4)),
                                    border: UiRect::all(px(2)),
                                    ..default()
                                },
                                BorderRadius::all(px(6)),
                            ))
                            .with_child((
                                Node {
                                    width: percent(100),
                                    height: percent(100),
                                    ..default()
                                },
                                BackgroundColor(crate::avatar::color(c)),
                                BorderRadius::all(px(3)),
                                FocusPolicy::Pass,
                            ));
                        }
                    });
                }
                let growth = m.preview.race.pools(2);
                let base = m.preview.race.pools(1);
                self.text(
                    r,
                    self.locale.format(
                        "editor.growth",
                        &[
                            ("hp", &(growth.hp - base.hp)),
                            ("mp", &(growth.mp - base.mp)),
                        ],
                    ),
                    16.,
                    CREAM,
                );
            });
        });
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
