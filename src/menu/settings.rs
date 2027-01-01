use super::*;
impl Style<'_> {
    pub(super) fn switch(
        &self,
        p: &mut ChildSpawnerCommands,
        on: bool,
        action: Action,
        label: &str,
    ) {
        p.spawn((
            Button,
            action,
            Accent(on),
            edge(on, false),
            BackgroundColor(paint(on, false)),
            bevel(self.assets),
            BorderRadius::all(px(5)),
            Node {
                width: px(168),
                height: px(43),
                border: UiRect::all(px(1)),
                padding: UiRect::horizontal(px(14)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },
        ))
        .with_children(|q| {
            self.text(q, label, 17., CREAM);
            q.spawn((
                Node {
                    width: px(52),
                    height: px(26),
                    padding: UiRect::all(px(3)),
                    justify_content: if on {
                        JustifyContent::End
                    } else {
                        JustifyContent::Start
                    },
                    ..default()
                },
                BorderRadius::MAX,
                FocusPolicy::Pass,
                BackgroundColor(if on {
                    crate::theme::FOCUS
                } else {
                    crate::theme::INSET
                }),
            ))
            .with_child((
                Node {
                    width: px(20),
                    height: px(20),
                    ..default()
                },
                BorderRadius::MAX,
                BackgroundColor(CREAM),
                FocusPolicy::Pass,
            ));
        });
    }

    pub(super) fn settings(&self, p: &mut ChildSpawnerCommands, back: Page) {
        use Action::*;
        self.heading(p, self.locale.text("settings.title"), GOLD);
        self.language(p);
        p.spawn(row()).with_children(|q| {
            self.button(
                q,
                self.locale.text("home.graphics"),
                Open(Page::Graphics),
                false,
                220.,
            );
            self.button(
                q,
                self.locale.text("home.controls"),
                Open(Page::Help),
                false,
                220.,
            );
        });
        self.button(p, self.locale.text("common.cancel"), Back(back), true, 220.);
    }
    pub(super) fn sharing(&self, p: &mut ChildSpawnerCommands, shared: bool) {
        self.button(
            p,
            self.locale
                .text(if shared { "lan.shared" } else { "lan.private" }),
            Action::Share(!shared),
            shared,
            340.,
        );
    }
    pub(super) fn create(&self, p: &mut ChildSpawnerCommands, s: &Session, m: &Menu) {
        use Action::*;
        self.heading(p, self.locale.text("home.new"), GOLD);
        self.name_field(p, m);
        self.sharing(p, s.shared);
        for (title, first, second, active, action) in [
            (
                self.locale.text("world.mode"),
                self.locale.text("mode.creative"),
                self.locale.text("mode.survival"),
                s.stats.creative,
                Mode as fn(bool) -> Action,
            ),
            (
                self.locale.text("world.edges"),
                self.locale.text("world.loop"),
                self.locale.text("world.barrier"),
                s.settings.wrap,
                Wrap,
            ),
            (
                self.locale.text("world.units"),
                self.locale.text("world.chunks"),
                self.locale.text("world.blocks"),
                s.chunks,
                Unit,
            ),
        ] {
            self.text(p, title, 16., CREAM);
            p.spawn(row()).with_children(|q| {
                self.button(q, first, action(true), active, 210.);
                self.button(q, second, action(false), !active, 210.);
            });
        }
        self.text(
            p,
            if s.chunks {
                self.locale
                    .format("world.chunk_radius", &[("max", &(MAX_RADIUS / CHUNK))])
            } else {
                self.locale.format(
                    "world.block_radius",
                    &[("min", &(CHUNK)), ("max", &(MAX_RADIUS))],
                )
            },
            16.,
            CREAM,
        );
        p.spawn(row()).with_children(|q| {
            self.button(q, "−", Step(-1), false, 80.);
            let value = m
                .draft
                .as_ref()
                .map_or_else(|| s.size().to_string(), |d| format!("{d}|"));
            self.button(q, &value, Edit, m.draft.is_some(), 250.);
            self.button(q, "+", Step(1), false, 80.);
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
        self.text(p, caption, 17., GOLD);
        p.spawn(row()).with_children(|q| {
            self.button(
                q,
                self.locale.text("world.back"),
                Back(Page::Worlds),
                false,
                155.,
            );
            self.button(q, self.locale.text("world.create"), Create, true, 265.);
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

    fn stepper(
        &self,
        p: &mut ChildSpawnerCommands,
        title: &str,
        value: String,
        action: fn(i32) -> Action,
        step: i32,
    ) {
        self.setting(p, title, |q| {
            q.spawn(row()).with_children(|r| {
                self.button(r, "−", action(-step), false, 64.);
                r.spawn(Node {
                    width: px(212),
                    justify_content: JustifyContent::Center,
                    ..row()
                })
                .with_children(|t| self.text(t, value, 19., GOLD));
                self.button(r, "+", action(step), false, 64.);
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
                on,
                action(!on),
                self.locale
                    .text(if on { "graphics.on" } else { "graphics.off" }),
            );
        });
    }

    fn choices<T: Copy + PartialEq, const N: usize>(
        &self,
        p: &mut ChildSpawnerCommands,
        title: &str,
        selected: T,
        action: fn(T) -> Action,
        choices: [(&str, T); N],
    ) {
        self.setting(p, title, |q| {
            q.spawn(row()).with_children(|r| {
                for (key, value) in choices {
                    self.button(
                        r,
                        self.locale.text(key),
                        action(value),
                        selected == value,
                        if N == 2 { 176. } else { 114. },
                    );
                }
            });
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
                    self.stepper(
                        q,
                        "graphics.resolution",
                        format!("{} × {}", g.size.0, g.size.1),
                        Resolution,
                        1,
                    );
                }
                self.stepper(q, "graphics.fov", format!("{}°", g.fov), Fov, 5);
                self.stepper(
                    q,
                    "graphics.camera_motion",
                    format!("{}%", g.motion_percent),
                    CameraMotion,
                    25,
                );
                let limit = if g.fps_limit == 0 {
                    self.locale.text("graphics.unlimited").to_owned()
                } else {
                    format!("{} FPS", g.fps_limit)
                };
                self.stepper(q, "graphics.fps_limit", limit, FpsLimit, 1);
                self.toggle(q, "graphics.vsync", g.vsync, Vsync);
                self.stepper(
                    q,
                    "graphics.hud_scale",
                    format!("{}%", g.hud_percent),
                    HudSize,
                    10,
                );
            }
            GraphicsTab::World => {
                self.stepper(
                    q,
                    "graphics.distance",
                    self.locale
                        .format("graphics.chunks", &[("distance", &g.distance)]),
                    Distance,
                    1,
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
                self.stepper(
                    q,
                    "graphics.shadow_distance",
                    self.locale.format(
                        "graphics.shadow_reach",
                        &[
                            ("percent", &g.shadow_distance),
                            ("blocks", &(g.shadow_reach().round() as i32)),
                        ],
                    ),
                    ShadowDistance,
                    10,
                );
                let size = if g.shadow_resolution == 0 {
                    format!(
                        "{} · {} px",
                        self.locale.text("graphics.auto"),
                        g.shadow_size()
                    )
                } else {
                    format!("{} px", g.shadow_resolution)
                };
                self.stepper(q, "graphics.shadow_resolution", size, ShadowSize, 1);
                self.choices(
                    q,
                    "graphics.light_fx",
                    g.light_fx,
                    LightFx,
                    [("graphics.gaussian", false), ("graphics.hardware", true)],
                );
                self.toggle(q, "graphics.cloud_shadows", g.cloud_shadows, CloudShadows);
                self.text(q, self.locale.text("graphics.shadow_hint"), 16., GOLD);
            }
            GraphicsTab::Nature => {
                self.stepper(
                    q,
                    "graphics.plant_distance",
                    self.locale.format(
                        "graphics.shadow_reach",
                        &[
                            ("percent", &g.plant_distance),
                            ("blocks", &(g.plant_reach().round() as i32)),
                        ],
                    ),
                    PlantDistance,
                    5,
                );
                self.stepper(
                    q,
                    "graphics.wind_strength",
                    format!("{}%", g.wind_strength),
                    WindStrength,
                    25,
                );
                self.toggle(q, "graphics.ground_cover", g.ground_cover, GroundCover);
                self.toggle(q, "graphics.plant_shadows", g.plant_shadows, PlantShadows);
                self.text(q, self.locale.text("graphics.plant_hint"), 16., GOLD);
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
                self.stepper(
                    q,
                    "graphics.cloud_coverage",
                    format!("{}%", g.cloud_coverage),
                    CloudCoverage,
                    5,
                );
                self.stepper(
                    q,
                    "graphics.cloud_height",
                    format!("Y = {}", g.cloud_height),
                    CloudHeight,
                    10,
                );
                self.stepper(
                    q,
                    "graphics.cloud_speed",
                    format!("{}%", g.cloud_speed),
                    CloudSpeed,
                    25,
                );
                self.text(q, self.locale.text("graphics.cloud_hint"), 16., GOLD);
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
        self.text(
            p,
            if m.capture.is_some() {
                self.locale.text("controls.capture")
            } else {
                self.locale.text("controls.swap")
            },
            16.,
            CREAM,
        );
        p.spawn(Node {
            column_gap: px(24),
            align_items: AlignItems::FlexStart,
            ..row()
        })
        .with_children(|q| {
            for group in ACTIONS.chunks(ACTIONS.len().div_ceil(2)) {
                q.spawn(column(2.)).with_children(|c| {
                    for &(a, title, _) in group {
                        c.spawn(Node {
                            width: px(294),
                            justify_content: JustifyContent::SpaceBetween,
                            ..row()
                        })
                        .with_children(|r| {
                            self.text(r, self.locale.text(title), 17., CREAM);
                            let active = m.capture == Some(a);
                            let name = if active {
                                "...".to_string()
                            } else {
                                m.keys.label(a, self.locale)
                            };
                            self.button(r, &name, Bind(a), active, 135.);
                        });
                    }
                });
            }
        });
        self.text(p, self.locale.text("controls.mouse"), 15., GOLD);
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
