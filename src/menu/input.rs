//! Input, focus and action dispatch. Rendering is handled separately.
use super::*;
#[allow(clippy::too_many_arguments)]
pub fn input(
    mut locale: ResMut<Locale>,
    mut controls: ResMut<Controls>,
    cache: Res<ChunkEntities>,
    mut graphics: ResMut<Graphics>,
    monitors: crate::graphics::Monitors,
    window: Single<&Window>,
    mut cursor: Single<&mut CursorOptions>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut menu: ResMut<Menu>,
    mut s: ResMut<Session>,
    keys: Res<ButtonInput<KeyCode>>,
    mut buttons: Query<(
        Ref<Interaction>,
        &Action,
        &Accent,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
    mut exit: MessageWriter<AppExit>,
    mut typed: MessageReader<bevy::input::keyboard::KeyboardInput>,
) {
    if s.slot == 0 {
        return;
    }
    if menu.wait_release && !mouse.pressed(MouseButton::Left) {
        menu.wait_release = false;
    }
    let esc = keys.just_pressed(KeyCode::Escape);
    if let Some(target) = menu.capture {
        if esc {
            menu.capture = None;
            s.message.clear();
        } else if let Some(key) = keys.get_just_pressed().next() {
            if menu.keys.assign(target, *key) {
                menu.capture = None;
                s.message.clear();
            } else {
                s.notify("error.binding");
            }
        }
        return;
    }
    let monitor = crate::graphics::preferred(&monitors).map(|(_, m)| m);
    if keys.just_pressed(KeyCode::Enter) && keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight])
    {
        let mut next = *graphics;
        next.screen = if next.screen == Screen::Window {
            Screen::Borderless
        } else {
            Screen::Window
        };
        if next.save().is_ok() {
            *graphics = next;
            menu.pending.screen = next.screen;
            menu.sizes = next.screen.choices(monitor);
        } else {
            s.notify("error.settings");
        }
        return;
    }
    let bag = controls.tap(&keys, CommandKey::Bag);
    if menu.page == Page::Loading {
        if cache.ready() {
            if window.focused {
                menu.resume(&mut cursor, &mouse);
            } else {
                menu.page = Page::Pause;
            }
        }
        return;
    }
    let map = controls.tap(&keys, CommandKey::Map);
    if menu.page == Page::Map {
        if map || esc {
            menu.resume(&mut cursor, &mouse);
        } else if !window.focused {
            menu.page = Page::Pause;
            menu.save = true;
        }
        return;
    }
    if menu.page == Page::Play {
        if controls.tap(&keys, CommandKey::Hud) {
            menu.hide_hud = !menu.hide_hud;
        }
        if esc || !window.focused {
            cursor.visible = true;
            cursor.grab_mode = CursorGrabMode::None;
            menu.page = Page::Pause;
            menu.save = true;
        } else if map {
            cursor.visible = true;
            cursor.grab_mode = CursorGrabMode::None;
            menu.page = Page::Map;
        } else if bag {
            cursor.visible = true;
            cursor.grab_mode = CursorGrabMode::None;
            menu.picked = None;
            menu.drag = None;
            menu.page = Page::Inventory;
            s.message.clear();
        }
        return;
    }
    let mut action = None;
    let mut drop_slot = None;
    for (state, a, style, mut bg, mut border) in &mut buttons {
        let hover = *state != Interaction::None;
        if hover && let Action::Belt(i) = *a {
            drop_slot = Some(i);
        }
        if !state.is_changed() {
            continue;
        }
        bg.0 = if matches!(a, Action::Belt(_) | Action::Pick(_)) && !style.0 && !hover {
            crate::theme::SLOT
        } else {
            paint(style.0, hover)
        };
        *border = edge(style.0, hover);
        if *state == Interaction::Pressed {
            action = Some(*a);
        }
    }

    if menu.editing {
        let enter = keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter);
        if esc {
            menu.editing = false;
            typed.clear();
            return;
        }
        for event in typed.read().filter(|e| e.state.is_pressed()) {
            if event.key_code == KeyCode::Backspace {
                menu.name.pop();
            } else if let Some(text) = &event.text {
                for c in text.chars().filter(|&c| library::allowed(c)) {
                    if menu.name.chars().count() < library::MAX_NAME {
                        menu.name.push(c);
                    }
                }
            }
        }
        if enter {
            action = Some(if menu.page == Page::Rename {
                Action::SaveName
            } else {
                Action::Create
            });
        }
        if action.is_none() {
            return;
        }
        menu.editing = false;
    }
    if menu.draft.is_some() {
        if esc {
            menu.draft = None;
            return;
        }
        for event in typed.read().filter(|e| e.state.is_pressed()) {
            let draft = menu.draft.as_mut().unwrap();
            if event.key_code == KeyCode::Backspace {
                draft.pop();
            } else if let Some(text) = &event.text {
                for c in text.chars() {
                    if c.is_ascii_digit() && draft.len() < 5 {
                        draft.push(c);
                    }
                }
            }
        }
        if matches!(action, Some(Action::Open(_) | Action::Back(_))) {
            menu.draft = None;
        } else if action.is_some()
            || keys.just_pressed(KeyCode::Enter)
            || keys.just_pressed(KeyCode::NumpadEnter)
        {
            let Some(r) = radius(menu.draft.as_ref().unwrap(), s.chunks) else {
                s.notify("error.radius");
                return;
            };
            s.settings.radius = r;
            menu.draft = None;
            s.message.clear();
        }
    } else {
        typed.clear();
        if menu.page == Page::Inventory {
            if !window.focused {
                menu.drag = None;
                menu.chest = None;
                menu.picked = None;
                menu.page = Page::Pause;
                menu.save = true;
                return;
            }
            let quick = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
            if mouse.just_pressed(MouseButton::Right) {
                menu.drag = None;
                action = None;
                if let Some(i) = drop_slot {
                    menu.item(&mut s, i, true, false);
                } else {
                    menu.picked = None;
                }
            }
            if mouse.just_pressed(MouseButton::Left) {
                match action {
                    Some(Action::Pick(b)) => {
                        menu.picked = Some(inventory::Pick::Catalog(b));
                        menu.drag = Some((b, false)).zip(window.cursor_position());
                        action = None;
                    }
                    Some(Action::Belt(i)) => {
                        let source = menu.picked.is_none() && !quick;
                        menu.item(&mut s, i, false, quick);
                        if source {
                            menu.drag = menu
                                .stack(&s, i)
                                .map(|stack| {
                                    (stack.block, stack.condition.is_some_and(|c| c.basic))
                                })
                                .zip(window.cursor_position());
                        }
                        action = None;
                    }
                    _ => {
                        menu.picked = None;
                        menu.drag = None;
                    }
                }
            }
            if mouse.just_released(MouseButton::Left)
                && let Some((_, start)) = menu.drag.take()
                && (window
                    .cursor_position()
                    .is_none_or(|pos| pos.distance(start) > 5.)
                    || matches!(menu.picked,Some(inventory::Pick::Source(j,_)) if j>=inventory::EQUIP && drop_slot==Some(j)))
            {
                if let Some(i) = drop_slot {
                    menu.item(&mut s, i, false, false);
                } else {
                    menu.picked = None;
                }
            }
            if esc || bag {
                menu.drag = None;
                action = Some(Action::Resume);
            } else if let Some(i) = controls.belt_key(&keys) {
                menu.drag = None;
                action = Some(Action::Belt(i));
            }
        } else if esc {
            action = Some(match menu.page {
                Page::Pause => Action::Resume,
                Page::Create | Page::Rename | Page::Confirm => Action::Open(Page::Worlds),
                _ if !s.menu => Action::Open(Page::Pause),
                _ => Action::Open(Page::Home),
            });
        } else if menu.page == Page::Pause && keys.just_pressed(KeyCode::KeyM) {
            action = Some(Action::Leave);
        }
    }
    let Some(action) = action else {
        return;
    };
    s.message.clear();
    match action {
        Action::SetLanguage(lang) => {
            if lang != locale.language && locale.select(lang).is_err() {
                s.notify("error.settings");
            }
        }
        Action::Sex(sex) => {
            menu.preview.sex = sex;
            menu.revision += 1;
        }
        Action::Race(r) => {
            menu.preview.race = r;
            menu.revision += 1;
        }
        Action::Swatch(i, j) => {
            menu.preview.colors[i] = j;
            menu.revision += 1;
        }
        Action::Feature(i, step) => {
            menu.preview.cycle(i, step);
            menu.revision += 1;
        }
        Action::ToggleOutfit => {
            menu.hide_outfit = !menu.hide_outfit;
            menu.revision += 1;
        }
        Action::Turn(d) => menu.angle += d,
        Action::SaveLook => match menu.preview.save() {
            Ok(()) => {
                menu.look = menu.preview;
                menu.page = Page::Home;
                menu.refresh(&mut s);
            }
            Err(e) => s.notify(locale.format("error.character", &[("e", &(e))])),
        },
        Action::Open(page) | Action::Back(page) => {
            if page == Page::Editor {
                menu.preview = menu.look;
                menu.angle = -0.35;
            }
            if matches!(page, Page::Worlds | Page::Home) {
                if page == Page::Home {
                    menu.trash = false;
                    menu.index = 0;
                }
                menu.refresh(&mut s);
            }
            if page == Page::Help {
                menu.keys = *controls;
            }
            if page == Page::Graphics {
                menu.pending = *graphics;
                menu.sizes = graphics.screen.choices(monitor);
            }
            menu.page = page;
        }
        Action::Resume => {
            if window.focused {
                menu.resume(&mut cursor, &mouse);
            }
        }
        Action::Save => menu.save = true,
        Action::Leave => menu.leave = true,
        Action::Distance(n) => {
            menu.pending.distance += n;
            menu.pending = menu.pending.bounded();
        }
        Action::Fov(n) => {
            menu.pending.fov += n;
            menu.pending = menu.pending.bounded();
        }
        Action::FpsLimit(step) => menu.pending.change_limit(step),
        Action::Shadows(on) => menu.pending.shadows = on,
        Action::LightFx(on) => menu.pending.light_fx = on,
        Action::Clouds(on) => menu.pending.clouds = on,
        Action::CloudCoverage(delta) => {
            menu.pending.cloud_coverage = (menu.pending.cloud_coverage + delta).clamp(0, 100);
        }
        Action::Bloom(on) => menu.pending.bloom = on,
        Action::Fog(on) => menu.pending.fog = on,
        Action::ShaderStyle(style) => menu.pending.shader_style = style,
        Action::Quality(on) => menu.pending.quality = on,
        Action::Bind(a) => menu.capture = Some(a),
        Action::DefaultKeys => menu.keys = default(),
        Action::SaveKeys => match menu.keys.save() {
            Ok(()) => {
                *controls = menu.keys;
                menu.page = if s.menu { Page::Home } else { Page::Pause };
            }
            Err(_) => s.notify("error.controls"),
        },
        Action::Pick(_) => {}
        Action::Belt(i) => {
            if menu.picked.is_some() || i >= crate::pack::WIDTH {
                menu.item(&mut s, i, false, false);
            } else {
                s.stats.selected = i;
            }
        }
        Action::SortChest => {
            if let Some(c) = menu.chest.and_then(|pos| s.chests.get_mut(&pos)) {
                c.sort();
            }
            menu.picked = None;
        }
        Action::Store(deposit) => {
            menu.picked = None;
            if let Some(pos) = menu.chest {
                let session = &mut *s;
                let c = session.chests.entry(pos).or_default();
                c.store(&mut session.stats.pack, deposit);
            }
        }
        Action::Sort => {
            s.stats.pack.sort();
            menu.picked = None;
        }
        Action::Forge(i, basic) => {
            if !s.stats.creative {
                match s.stats.forge(i, basic) {
                    Ok(()) => {
                        menu.picked = None;
                        let n = if basic {
                            crate::game::max_tool_durability(true)
                        } else {
                            crate::game::max_tool_durability(false)
                        };
                        let xp = s
                            .stats
                            .practice(crate::game::Discipline::Craft, if basic { 10 } else { 20 });
                        let advanced = s.stats.gain(xp);
                        let level = s.stats.level();
                        let note = if advanced {
                            locale.format("craft.level", &[("level", &(level))])
                        } else {
                            locale.format("craft.xp", &[("xp", &(xp))])
                        };
                        s.notify(locale.format(
                            "craft.tool",
                            &[
                                ("tool", &(locale.text(&crate::game::tool(i).key))),
                                ("n", &(n)),
                                ("note", &(note)),
                            ],
                        ));
                    }
                    Err(msg) => s.notify(msg),
                }
            }
        }
        Action::Craft(i) => {
            if !s.stats.creative {
                match s.stats.pack.craft(i) {
                    Ok(b) => s.notify(locale.format(
                        "craft.made",
                        &[
                            ("item", &(locale.text(b.name_key()))),
                            (
                                "count",
                                &(crate::pack::recipes().get(i).map_or(1, |recipe| recipe.3)),
                            ),
                        ],
                    )),
                    Err(msg) => s.notify(msg),
                }
            }
        }
        Action::Training => {
            menu.training = true;
            menu.workshop = None;
        }
        Action::Invest(i) => s.stats.invest(i),
        Action::Talent(t) => s.stats.specialize(t),
        Action::Workshop(page) => {
            menu.training = false;
            menu.workshop = page;
            menu.picked = None;
            menu.drag = None;
        }
        Action::Tailor(layer, i) => match s.stats.tailor(layer, i) {
            Ok(()) => s.message.clear(),
            Err(key) => s.notify(key),
        },
        Action::Vsync(on) => menu.pending.vsync = on,
        Action::ScreenMode(mode) => {
            let sizes = mode.choices(monitor);
            if sizes.is_empty() {
                menu.pending.screen = if mode == Screen::Window {
                    Screen::Window
                } else {
                    Screen::Borderless
                };
                menu.sizes.clear();
                if mode == Screen::Exclusive {
                    s.notify("graphics.fallback");
                }
                return;
            }
            menu.sizes = sizes;
            menu.pending.screen = mode;
            if mode != Screen::Borderless && !menu.sizes.contains(&menu.pending.size) {
                menu.pending.size = *menu.sizes.last().unwrap();
            }
        }
        Action::Resolution(delta) => {
            if !menu.sizes.is_empty() {
                let i = menu
                    .sizes
                    .iter()
                    .position(|v| *v == menu.pending.size)
                    .unwrap_or(0);
                menu.pending.size =
                    menu.sizes[(i as i32 + delta).rem_euclid(menu.sizes.len() as i32) as usize];
            }
        }
        Action::Reset => {
            menu.pending = default();
            menu.sizes = Screen::Window.choices(monitor);
        }
        Action::Apply => match menu.pending.save() {
            Ok(()) => {
                *graphics = menu.pending;
                menu.page = if s.menu { Page::Home } else { Page::Pause };
            }
            Err(e) => {
                warn!("Grafika: {e}");
                s.notify("error.graphics");
            }
        },
        Action::Exit => {
            exit.write(AppExit::Success);
        }
        Action::Mode(creative) => s.stats.creative = creative,
        Action::Wrap(wrap) => s.settings.wrap = wrap,
        Action::Unit(chunks) => {
            s.chunks = chunks;
            if chunks {
                s.settings.radius = (s.settings.radius + CHUNK - 1) / CHUNK * CHUNK;
            }
        }
        Action::Step(n) => {
            s.settings.radius = (s.settings.radius + n * factor(s.chunks)).clamp(CHUNK, MAX_RADIUS)
        }
        Action::Edit => menu.draft = Some(String::new()),
        a => menu.world_action(a, &mut s, &locale),
    }
}
