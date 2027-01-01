use super::*;
impl Style<'_> {
    pub(super) fn settings(&self, p: &mut ChildSpawnerCommands, back: Page) {
        use Action::*;
        self.heading(p, self.locale.text("settings.title"), GOLD);
        p.spawn(Node {
            width: px(420),
            justify_content: JustifyContent::SpaceBetween,
            ..row()
        })
        .with_children(|q| {
            self.text(q, self.locale.text("language.title"), 18., CREAM);
            self.select(
                q,
                "language.title",
                vec![
                    (
                        self.locale.text("language.pl").into(),
                        SetLanguage(Language::Pl),
                    ),
                    (
                        self.locale.text("language.en").into(),
                        SetLanguage(Language::En),
                    ),
                ],
                usize::from(self.locale.language == Language::En),
                220.,
                false,
            );
        });
        divider(p);
        self.button(
            p,
            self.locale.text("home.graphics"),
            Open(Page::Graphics),
            false,
            420.,
        );
        self.button(
            p,
            self.locale.text("home.controls"),
            Open(Page::Help),
            false,
            420.,
        );
        self.button(p, self.locale.text("world.back"), Back(back), true, 420.);
    }

    pub(super) fn sharing(&self, p: &mut ChildSpawnerCommands, shared: bool) {
        self.switch(
            p,
            self.locale.text("lan.sharing"),
            shared,
            Action::Share(!shared),
            340.,
        );
    }

    pub(super) fn create(&self, p: &mut ChildSpawnerCommands, s: &Session, m: &Menu) {
        use Action::*;
        self.heading(p, self.locale.text("home.new"), GOLD);
        self.name_field(p, m);
        divider(p);
        for (title, first, second, active, action) in [
            (
                "world.mode",
                "mode.survival",
                "mode.creative",
                s.stats.creative,
                Mode as fn(bool) -> Action,
            ),
            (
                "world.edges",
                "world.barrier",
                "world.loop",
                s.settings.wrap,
                Wrap,
            ),
            (
                "world.units",
                "world.blocks",
                "world.chunks",
                s.chunks,
                Unit,
            ),
        ] {
            p.spawn(Node {
                width: px(530),
                justify_content: JustifyContent::SpaceBetween,
                ..row()
            })
            .with_children(|q| {
                self.text(q, self.locale.text(title), 18., CREAM);
                self.select(
                    q,
                    title,
                    vec![
                        (self.locale.text(first).into(), action(false)),
                        (self.locale.text(second).into(), action(true)),
                    ],
                    usize::from(active),
                    244.,
                    false,
                );
            });
        }
        let title = if s.chunks {
            self.locale
                .format("world.chunk_radius", &[("max", &(MAX_RADIUS / CHUNK))])
        } else {
            self.locale.format(
                "world.block_radius",
                &[("min", &CHUNK), ("max", &MAX_RADIUS)],
            )
        };
        p.spawn(Node {
            width: px(530),
            justify_content: JustifyContent::SpaceBetween,
            ..row()
        })
        .with_children(|q| {
            self.text(q, title, 16., CREAM);
            q.spawn(row()).with_children(|q| {
                self.button(q, "−", Step(-1), false, 44.);
                let value = m
                    .draft
                    .as_ref()
                    .map_or_else(|| s.size().to_string(), |d| format!("{d}│"));
                self.button(q, &value, Edit, m.draft.is_some(), 136.);
                self.button(q, "+", Step(1), false, 44.);
            });
        });
        let value = match &m.draft {
            Some(d) => radius(d, s.chunks),
            None => Some(s.settings.radius),
        };
        let caption = value.map_or_else(
            || self.locale.text("world.radius_help").into(),
            |r| {
                self.locale.format(
                    "world.size",
                    &[
                        ("width", &(2 * r)),
                        ("depth", &(2 * r)),
                        ("min_y", &crate::world::MIN_Y),
                        ("max_y", &crate::world::MAX_Y),
                    ],
                )
            },
        );
        self.text(p, caption, 16., GOLD);
        self.switch(
            p,
            self.locale.text("lan.sharing"),
            s.shared,
            Share(!s.shared),
            530.,
        );
        divider(p);
        p.spawn(row()).with_children(|q| {
            self.button(
                q,
                self.locale.text("world.back"),
                Back(Page::Worlds),
                false,
                200.,
            );
            self.button(q, self.locale.text("world.create"), Create, true, 320.);
        });
    }
    fn setting(
        &self,
        p: &mut ChildSpawnerCommands,
        title: &str,
        build: impl FnOnce(&mut ChildSpawnerCommands),
    ) {
        p.spawn(Node {
            width: px(644),
            height: px(48),
            justify_content: JustifyContent::SpaceBetween,
            ..row()
        })
        .with_children(|q| {
            self.text(q, self.locale.text(title), 19., CREAM);
            build(q);
        });
    }

    fn slider(
        &self,
        p: &mut ChildSpawnerCommands,
        title: &'static str,
        caption: String,
        value: i32,
        range: [i32; 3],
        action: fn(i32) -> Action,
    ) {
        p.spawn(Node {
            width: px(644),
            height: px(48),
            justify_content: JustifyContent::SpaceBetween,
            ..row()
        })
        .with_children(|r| {
            r.spawn(Node {
                align_items: AlignItems::FlexStart,
                ..column(1.)
            })
            .with_children(|q| {
                self.text(q, self.locale.text(title), 18., CREAM);
                self.text(q, caption, 15., crate::theme::FOCUS);
            });
            r.spawn(Node {
                column_gap: px(14),
                ..row()
            })
            .with_children(|q| {
                let step = range[2];
                self.button(q, "−", action(-step), false, 44.);
                widgets::Slider {
                    id: title,
                    value,
                    range,
                    action,
                }
                .track(q);
                self.button(q, "+", action(step), false, 44.);
            });
        });
    }

    fn toggle(
        &self,
        p: &mut ChildSpawnerCommands,
        title: &str,
        on: bool,
        action: fn(bool) -> Action,
    ) {
        self.setting(p, title, |q| {
            self.switch(
                q,
                self.locale
                    .text(if on { "graphics.on" } else { "graphics.off" }),
                on,
                action(!on),
                126.,
            );
        });
    }

    fn choices<T: Copy + PartialEq, const N: usize>(
        &self,
        p: &mut ChildSpawnerCommands,
        title: &'static str,
        selected: T,
        action: fn(T) -> Action,
        choices: [(&'static str, T); N],
    ) {
        self.setting(p, title, |q| {
            let current = choices
                .iter()
                .position(|&(_, v)| v == selected)
                .unwrap_or(0);
            let entries = choices
                .into_iter()
                .map(|(key, value)| (self.locale.text(key).to_owned(), action(value)))
                .collect();
            self.select(q, title, entries, current, 328., false);
        });
    }

    fn presets<T: Copy + PartialEq>(
        &self,
        p: &mut ChildSpawnerCommands,
        title: &'static str,
        selected: T,
        choices: &[T],
        label: impl Fn(T) -> String,
        step: fn(i32) -> Action,
    ) {
        self.setting(p, title, |q| {
            let current = choices.iter().position(|&v| v == selected).unwrap_or(0);
            let entries = choices
                .iter()
                .enumerate()
                .map(|(i, &v)| (label(v), step(i as i32 - current as i32)))
                .collect();
            self.select(q, title, entries, current, 328., choices.len() > 6);
        });
    }

    pub(super) fn graphics(&self, p: &mut ChildSpawnerCommands, m: &Menu, back: Page) {
        use Action::*;
        let g = m.pending;
        self.heading(p, self.locale.text("graphics.title"), GOLD);
        p.spawn(row()).with_children(|q| {
            for (name, tab) in [
                ("graphics.display", GraphicsTab::Display),
                ("graphics.world", GraphicsTab::World),
                ("graphics.shadows", GraphicsTab::Shadows),
                ("graphics.sky", GraphicsTab::Sky),
                ("graphics.nature", GraphicsTab::Nature),
            ] {
                self.button(
                    q,
                    self.locale.text(name),
                    GraphicsPage(tab),
                    m.graphics_tab == tab,
                    120.,
                );
            }
        });
        // Keep the tabs and action buttons in place when switching pages.
        p.spawn(Node {
            height: px(396),
            ..column(10.)
        })
        .with_children(|q| match m.graphics_tab {
            GraphicsTab::Display => {
                self.choices(
                    q,
                    "graphics.mode",
                    g.screen,
                    ScreenMode,
                    [
                        ("graphics.window", Screen::Window),
                        ("graphics.fullscreen", Screen::Fullscreen),
                    ],
                );
                if g.screen == Screen::Fullscreen {
                    self.setting(q, "graphics.resolution", |r| {
                        self.text(r, self.locale.text("graphics.native"), 18., GOLD)
                    });
                } else {
                    self.setting(q, "graphics.resolution", |r| {
                        let mut sizes = m.sizes.clone();
                        if !sizes.contains(&g.size) {
                            sizes.push(g.size);
                            sizes.sort();
                        }
                        let i = sizes.iter().position(|&v| v == g.size).unwrap();
                        let entries = sizes
                            .into_iter()
                            .map(|(w, h)| (format!("{w} × {h}"), Resolution((w, h))))
                            .collect();
                        self.select(r, "graphics.resolution", entries, i, 328., false);
                    });
                }
                self.slider(
                    q,
                    "graphics.fov",
                    format!("{}°", g.fov),
                    g.fov,
                    [40, 100, 5],
                    Fov,
                );
                self.slider(
                    q,
                    "graphics.camera_motion",
                    format!("{}%", g.motion_percent),
                    g.motion_percent,
                    [0, 100, 25],
                    CameraMotion,
                );
                self.presets(
                    q,
                    "graphics.fps_limit",
                    g.fps_limit,
                    &crate::graphics::FPS_LIMITS,
                    |fps| {
                        if fps == 0 {
                            self.locale.text("graphics.unlimited").to_owned()
                        } else {
                            format!("{fps} FPS")
                        }
                    },
                    FpsLimit,
                );
                self.toggle(q, "graphics.vsync", g.vsync, Vsync);
                self.slider(
                    q,
                    "graphics.hud_scale",
                    format!("{}%", g.hud_percent),
                    g.hud_percent,
                    [70, 160, 10],
                    HudSize,
                );
            }
            GraphicsTab::World => {
                self.slider(
                    q,
                    "graphics.distance",
                    self.locale
                        .format("graphics.chunks", &[("distance", &g.distance)]),
                    g.distance,
                    [2, crate::graphics::MAX_DISTANCE, 1],
                    Distance,
                );
                self.choices(
                    q,
                    "graphics.image",
                    g.quality,
                    Quality,
                    [("graphics.performance", false), ("graphics.quality", true)],
                );
                self.choices(
                    q,
                    "graphics.antialiasing",
                    g.antialiasing,
                    AntiAlias,
                    [
                        ("graphics.auto", Antialiasing::Auto),
                        ("graphics.off", Antialiasing::Off),
                        ("graphics.msaa4", Antialiasing::Msaa4),
                    ],
                );
                self.choices(
                    q,
                    "graphics.style",
                    g.shader_style,
                    ShaderStyle,
                    [
                        ("graphics.natural", crate::graphics::ShaderStyle::Natural),
                        ("graphics.vibrant", crate::graphics::ShaderStyle::Vibrant),
                        (
                            "graphics.cinematic",
                            crate::graphics::ShaderStyle::Cinematic,
                        ),
                    ],
                );
                self.toggle(q, "graphics.adaptive", g.adaptive, Adaptive);
                self.toggle(q, "graphics.fog", g.fog, Fog);
                self.toggle(q, "graphics.bloom", g.bloom, Bloom);
            }
            GraphicsTab::Shadows => {
                self.toggle(q, "graphics.shadows", g.shadows, Shadows);
                self.slider(
                    q,
                    "graphics.shadow_distance",
                    self.locale.format(
                        "graphics.shadow_reach",
                        &[
                            ("percent", &g.shadow_distance),
                            ("blocks", &(g.shadow_reach().round() as i32)),
                        ],
                    ),
                    g.shadow_distance,
                    [20, 100, 10],
                    ShadowDistance,
                );
                self.presets(
                    q,
                    "graphics.shadow_resolution",
                    g.shadow_resolution,
                    &crate::graphics::SHADOW_SIZES,
                    |size| {
                        if size == 0 {
                            format!(
                                "{} · {} px",
                                self.locale.text("graphics.auto"),
                                g.shadow_size()
                            )
                        } else {
                            format!("{size} px")
                        }
                    },
                    ShadowSize,
                );
                self.choices(
                    q,
                    "graphics.light_fx",
                    g.light_fx,
                    LightFx,
                    [("graphics.gaussian", false), ("graphics.hardware", true)],
                );
                self.toggle(q, "graphics.cloud_shadows", g.cloud_shadows, CloudShadows);
            }
            GraphicsTab::Nature => {
                self.slider(
                    q,
                    "graphics.plant_distance",
                    self.locale.format(
                        "graphics.shadow_reach",
                        &[
                            ("percent", &g.plant_distance),
                            ("blocks", &(g.plant_reach().round() as i32)),
                        ],
                    ),
                    g.plant_distance,
                    [25, 100, 5],
                    PlantDistance,
                );
                self.slider(
                    q,
                    "graphics.wind_strength",
                    format!("{}%", g.wind_strength),
                    g.wind_strength,
                    [0, 200, 25],
                    WindStrength,
                );
                self.toggle(q, "graphics.ground_cover", g.ground_cover, GroundCover);
                self.toggle(q, "graphics.plant_shadows", g.plant_shadows, PlantShadows);
            }
            GraphicsTab::Sky => {
                self.toggle(q, "graphics.clouds", g.clouds, Clouds);
                self.choices(
                    q,
                    "graphics.cloud_quality",
                    g.cloud_detail,
                    CloudQuality,
                    [
                        ("graphics.low", CloudDetail::Low),
                        ("graphics.medium", CloudDetail::Medium),
                        ("graphics.high", CloudDetail::High),
                    ],
                );
                self.slider(
                    q,
                    "graphics.cloud_coverage",
                    format!("{}%", g.cloud_coverage),
                    g.cloud_coverage,
                    [0, 100, 5],
                    CloudCoverage,
                );
                self.slider(
                    q,
                    "graphics.cloud_height",
                    format!("Y = {}", g.cloud_height),
                    g.cloud_height,
                    [60, 320, 10],
                    CloudHeight,
                );
                self.slider(
                    q,
                    "graphics.cloud_speed",
                    format!("{}%", g.cloud_speed),
                    g.cloud_speed,
                    [0, 300, 25],
                    CloudSpeed,
                );
            }
        });
        p.spawn(row()).with_children(|q| {
            self.button(q, self.locale.text("graphics.defaults"), Reset, false, 190.);
            self.button(
                q,
                self.locale.text("common.cancel"),
                Back(back),
                false,
                190.,
            );
            self.button(q, self.locale.text("common.apply"), Apply, true, 244.);
        });
    }

    pub(super) fn bindings(&self, p: &mut ChildSpawnerCommands, m: &Menu, back: Page) {
        use Action::*;

        self.heading(p, self.locale.text("home.controls"), GOLD);
        use CommandKey as Key;
        p.spawn(Node {
            column_gap: px(12),
            ..row()
        })
        .with_children(|columns| {
            for (heading, keys) in [
                (
                    "controls.movement",
                    [
                        Key::Forward,
                        Key::Back,
                        Key::Left,
                        Key::Right,
                        Key::Jump,
                        Key::Crouch,
                        Key::Sprint,
                        Key::Fly,
                    ],
                ),
                (
                    "controls.actions",
                    [
                        Key::Bag,
                        Key::Throw,
                        Key::Drink,
                        Key::Heal,
                        Key::Boards,
                        Key::Bricks,
                        Key::Sit,
                        Key::Lie,
                    ],
                ),
                (
                    "controls.world",
                    [
                        Key::Map,
                        Key::View,
                        Key::Hud,
                        Key::Debug,
                        Key::Sun,
                        Key::Earlier,
                        Key::Later,
                        Key::Save,
                    ],
                ),
            ] {
                columns
                    .spawn((
                        Node {
                            padding: UiRect::all(px(14)),
                            ..column(6.)
                        },
                        BackgroundColor(crate::theme::INSET),
                        BorderRadius::all(px(12)),
                    ))
                    .with_children(|c| {
                        self.text(c, self.locale.text(heading), 18., crate::theme::FOCUS);
                        divider(c);
                        for a in keys {
                            c.spawn(Node {
                                width: px(288),
                                justify_content: JustifyContent::SpaceBetween,
                                ..row()
                            })
                            .with_children(|r| {
                                self.text(r, self.locale.text(ACTIONS[a as usize].1), 16., CREAM);
                                let active = m.capture == Some(a);
                                let name = if active {
                                    "…".to_string()
                                } else {
                                    m.keys.label(a, self.locale)
                                };
                                self.button(r, &name, Bind(a), active, 122.);
                            });
                        }
                    });
            }
        });
        self.text(
            p,
            self.locale.text(if m.capture.is_some() {
                "controls.capture"
            } else {
                "controls.mouse"
            }),
            16.,
            crate::theme::MUTED,
        );
        p.spawn(row()).with_children(|q| {
            self.button(
                q,
                self.locale.text("common.cancel"),
                Back(back),
                false,
                190.,
            );
            self.button(
                q,
                self.locale.text("graphics.defaults"),
                DefaultKeys,
                false,
                190.,
            );
            self.button(q, self.locale.text("common.apply"), SaveKeys, true, 210.);
        });
    }
}
