use super::*;
impl Style<'_> {
    pub(super) fn settings(&self, p: &mut ChildSpawnerCommands, back: Page) {
        use Action::*;
        self.text(p, self.locale.text("settings.title"), 30., GOLD);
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
        self.button(p, self.locale.text("common.cancel"), Open(back), true, 220.);
    }
    pub(super) fn create(&self, p: &mut ChildSpawnerCommands, s: &Session, m: &Menu) {
        use Action::*;
        self.text(p, self.locale.text("home.new"), 30., GOLD);
        self.name_field(p, m);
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
                Open(Page::Worlds),
                false,
                155.,
            );
            self.button(q, self.locale.text("world.create"), Create, true, 265.);
        });
    }
    pub(super) fn graphics(&self, p: &mut ChildSpawnerCommands, m: &Menu, back: Page) {
        use Action::*;

        let g = m.pending;
        self.text(p, self.locale.text("graphics.title"), 30., GOLD);
        p.spawn(row()).with_children(|q| {
            for (name, mode) in [
                (self.locale.text("graphics.window"), Screen::Window),
                (self.locale.text("graphics.borderless"), Screen::Borderless),
                (self.locale.text("graphics.fullscreen"), Screen::Exclusive),
            ] {
                self.button(q, name, ScreenMode(mode), g.screen == mode, 195.);
            }
        });
        self.text(p, self.locale.text("graphics.shortcut"), 15., CREAM);
        for (title, value, down, up) in [
            (
                self.locale.text("graphics.resolution"),
                format!("{} × {}", g.size.0, g.size.1),
                Resolution(-1),
                Resolution(1),
            ),
            (
                self.locale.text("graphics.distance"),
                self.locale
                    .format("graphics.chunks", &[("distance", &(g.distance))]),
                Distance(-1),
                Distance(1),
            ),
            (
                self.locale.text("graphics.fov"),
                format!("{}°", g.fov),
                Fov(-5),
                Fov(5),
            ),
        ] {
            p.spawn(Node {
                width: px(605),
                justify_content: JustifyContent::SpaceBetween,
                ..row()
            })
            .with_children(|q| {
                self.text(q, title, 19., CREAM);
                if matches!(down, Resolution(_)) && g.screen == Screen::Borderless {
                    self.text(q, self.locale.text("graphics.native"), 18., GOLD);
                    return;
                }
                q.spawn(row()).with_children(|r| {
                    self.button(r, "−", down, false, 64.);
                    r.spawn(Node {
                        width: px(175),
                        justify_content: JustifyContent::Center,
                        ..row()
                    })
                    .with_children(|t| self.text(t, value, 19., GOLD));
                    self.button(r, "+", up, false, 64.);
                });
            });
        }
        self.text(p, self.locale.text("graphics.style"), 18., GOLD);
        p.spawn(row()).with_children(|q| {
            for (label, style) in [
                ("graphics.natural", crate::graphics::ShaderStyle::Natural),
                ("graphics.vibrant", crate::graphics::ShaderStyle::Vibrant),
                (
                    "graphics.cinematic",
                    crate::graphics::ShaderStyle::Cinematic,
                ),
            ] {
                self.button(
                    q,
                    self.locale.text(label),
                    ShaderStyle(style),
                    g.shader_style == style,
                    185.,
                );
            }
        });
        for (title, on, action, off_label, on_label) in [
            (
                self.locale.text("graphics.shadows"),
                g.shadows,
                Shadows as fn(bool) -> Action,
                self.locale.text("graphics.off"),
                self.locale.text("graphics.on"),
            ),
            (
                self.locale.text("graphics.vsync"),
                g.vsync,
                Vsync,
                self.locale.text("graphics.off"),
                self.locale.text("graphics.on"),
            ),
            (
                self.locale.text("graphics.light_fx"),
                g.light_fx,
                LightFx,
                self.locale.text("graphics.gaussian"),
                self.locale.text("graphics.hardware"),
            ),
            (
                self.locale.text("graphics.image"),
                g.quality,
                Quality,
                self.locale.text("graphics.performance"),
                self.locale.text("graphics.quality"),
            ),
            (
                self.locale.text("graphics.clouds"),
                g.clouds,
                Clouds,
                self.locale.text("graphics.off"),
                self.locale.text("graphics.on"),
            ),
            (
                self.locale.text("graphics.bloom"),
                g.bloom,
                Bloom,
                self.locale.text("graphics.off"),
                self.locale.text("graphics.on"),
            ),
            (
                self.locale.text("graphics.fog"),
                g.fog,
                Fog,
                self.locale.text("graphics.off"),
                self.locale.text("graphics.on"),
            ),
        ] {
            p.spawn(Node {
                width: px(605),
                justify_content: JustifyContent::SpaceBetween,
                ..row()
            })
            .with_children(|q| {
                self.text(q, title, 19., CREAM);
                q.spawn(row()).with_children(|r| {
                    self.button(r, off_label, action(false), !on, 156.);
                    self.button(r, on_label, action(true), on, 156.);
                });
            });
        }
        p.spawn(Node {
            width: px(605),
            justify_content: JustifyContent::SpaceBetween,
            ..row()
        })
        .with_children(|q| {
            self.text(q, self.locale.text("graphics.cloud_coverage"), 19., CREAM);
            q.spawn(row()).with_children(|r| {
                self.button(r, "−", CloudCoverage(-10), false, 64.);
                self.text(r, format!("{}%", g.cloud_coverage), 19., GOLD);
                self.button(r, "+", CloudCoverage(10), false, 64.);
            });
        });
        p.spawn(row()).with_children(|q| {
            self.button(q, self.locale.text("graphics.defaults"), Reset, false, 170.);
            self.button(
                q,
                self.locale.text("common.cancel"),
                Open(back),
                false,
                170.,
            );
            self.button(q, self.locale.text("common.apply"), Apply, true, 245.);
        });
    }
    pub(super) fn bindings(&self, p: &mut ChildSpawnerCommands, m: &Menu, back: Page) {
        use Action::*;

        self.text(p, self.locale.text("home.controls"), 32., GOLD);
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
            ..row()
        })
        .with_children(|q| {
            for group in ACTIONS.chunks(10) {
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
                Open(back),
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
