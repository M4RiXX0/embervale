//! Input, focus and action dispatch. Rendering is handled separately.
use super::*;

type Buttons<'w, 's> = Query<
    'w,
    's,
    (
        Ref<'static, Interaction>,
        &'static Action,
        &'static Accent,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
        Option<&'static widgets::Choice>,
    ),
>;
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
    mut buttons: Buttons,
    sliders: Query<(
        &Interaction,
        &widgets::Slider,
        &bevy::ui::RelativeCursorPosition,
    )>,
    mut exit: MessageWriter<AppExit>,
    mut typed: MessageReader<bevy::input::keyboard::KeyboardInput>,
) {
    let monitor = crate::graphics::preferred(&monitors).map(|(_, m)| m);
    if menu.capture.is_none()
        && (keys.just_pressed(KeyCode::F11)
            || (keys.just_pressed(KeyCode::Enter)
                && keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight])))
    {
        menu.select = None;
        graphics.screen = graphics.screen.toggle();
        menu.pending.screen = graphics.screen;
        menu.sizes = graphics.screen.choices(monitor);
        if s.slot != 0
            && let Err(e) = graphics.save()
        {
            warn!("Grafika: {e}");
            s.notify("error.settings");
        }
        return;
    }
    if s.slot == 0 {
        return;
    }
    if menu.wait_release && mouse.get_pressed().next().is_none() {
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
    let bag = controls.tap(&keys, CommandKey::Bag);
    if menu.page == Page::Loading {
        if cache.ready() {
            if window.focused {
                menu.resume(&mut cursor, &mouse);
            } else {
                menu.page = Page::Play;
            }
        }
        return;
    }
    let map = controls.tap(&keys, CommandKey::Map);
    if menu.page == Page::Map {
        if map || esc {
            menu.resume(&mut cursor, &mouse);
        }
        return;
    }
    if menu.page == Page::Play {
        if !window.focused {
            if !cursor.visible {
                cursor.visible = true;
                cursor.grab_mode = CursorGrabMode::None;
                menu.save = true;
            }
            return;
        }
        if cursor.visible {
            menu.resume(&mut cursor, &mouse);
        }
        if controls.tap(&keys, CommandKey::View) {
            menu.perspective = menu.perspective.next();
        }
        if controls.tap(&keys, CommandKey::Hud) {
            menu.hide_hud = !menu.hide_hud;
        }
        if esc {
            cursor.visible = true;
            cursor.grab_mode = CursorGrabMode::None;
            menu.page = Page::Pause;
            menu.save = true;
        } else if map {
            cursor.visible = true;
            cursor.grab_mode = CursorGrabMode::None;
            menu.page = Page::Map;
        } else if bag {
            menu.open_inventory(&mut cursor);
            s.message.clear();
        }
        return;
    }
    let mut action = None;
    let mut drop_slot = None;
    if menu.page == Page::Graphics
        && menu.select.is_none()
        && mouse.pressed(MouseButton::Left)
        && window.focused
    {
        for (state, slider, cursor) in &sliders {
            if mouse.just_pressed(MouseButton::Left) && *state == Interaction::Pressed {
                menu.sliding = Some(slider.id);
            }
            if menu.sliding == Some(slider.id) {
                action = cursor.normalized.and_then(|pos| slider.drag(pos.x));
                break;
            }
        }
    } else {
        menu.sliding = None;
    }
    if let Some(mut list) = menu.select {
        if esc || mouse.just_pressed(MouseButton::Right) || !window.focused {
            menu.select = None;
            typed.clear();
            return;
        }
        let count = buttons.iter().filter(|b| b.5.is_some()).count();
        list.navigate(&keys, count);
        menu.select = Some(list);
    }
    for (state, a, style, mut bg, mut border, item) in &mut buttons {
        if let Some(list) = menu.select {
            if let Some(item) = item {
                if item.0 == list.focus
                    && keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter])
                {
                    action = Some(*a);
                }
            } else if matches!(a, Action::Dismiss) {
                if state.is_changed() && *state == Interaction::Pressed {
                    action = Some(Action::Dismiss);
                }
                continue;
            } else {
                continue;
            }
        }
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
        if menu.page == Page::Death {
            if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
                action = Some(Action::Respawn);
            }
        } else if menu.page == Page::Inventory {
            if !window.focused {
                menu.drag = None;
                menu.picked = None;
                return;
            }
            let quick = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
            if mouse.just_pressed(MouseButton::Right) {
                menu.drag = None;
                action = None;
                if let Some(i) = drop_slot {
                    menu.item(&s, i, true, false);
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
                        menu.item(&s, i, false, quick);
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
                    menu.item(&s, i, false, false);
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
                Page::Graphics => Action::Back(Page::Settings),
                Page::Help => Action::Back(menu.help_from),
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
    menu.select = None;
    s.message.clear();
    match action {
        Action::Expand(list) => menu.select = Some(list),
        Action::Dismiss => {}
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
            }
            Err(e) => s.notify(locale.format("error.character", &[("e", &(e))])),
        },
        Action::Open(page) | Action::Back(page) => {
            if page == Page::Multiplayer {
                menu.index = 0;
            }
            if page == Page::Editor {
                menu.preview = menu.look;
                menu.angle = -0.35;
            }
            if page == Page::Home {
                menu.trash = false;
                menu.index = 0;
            } else if page == Page::Worlds {
                menu.refresh(&mut s);
            }
            if page == Page::Help {
                menu.help_from = menu.page;
                menu.keys = *controls;
            }
            if page == Page::Graphics {
                menu.pending = *graphics;
                menu.graphics_tab = GraphicsTab::Display;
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
        Action::Respawn => menu.respawn = s.death.is_some(),
        Action::Leave => menu.leave = true,
        Action::GraphicsPage(tab) => menu.graphics_tab = tab,
        Action::CameraMotion(delta) => {
            menu.pending.motion_percent = (menu.pending.motion_percent + delta).clamp(0, 100)
        }
        Action::Adaptive(value) => menu.pending.adaptive = value,
        Action::AntiAlias(mode) => menu.pending.antialiasing = mode,
        Action::ShadowDistance(step) => {
            menu.pending.shadow_distance += step;
            menu.pending = menu.pending.bounded();
        }
        Action::ShadowSize(step) => menu.pending.change_shadow_size(step),
        Action::CloudQuality(detail) => menu.pending.cloud_detail = detail,
        Action::CloudHeight(step) => {
            menu.pending.cloud_height += step;
            menu.pending = menu.pending.bounded();
        }
        Action::CloudSpeed(step) => {
            menu.pending.cloud_speed += step;
            menu.pending = menu.pending.bounded();
        }
        Action::CloudShadows(on) => menu.pending.cloud_shadows = on,
        Action::PlantShadows(on) => menu.pending.plant_shadows = on,
        Action::GroundCover(on) => menu.pending.ground_cover = on,
        Action::PlantDistance(step) => {
            menu.pending.plant_distance += step;
            menu.pending = menu.pending.bounded();
        }
        Action::WindStrength(step) => {
            menu.pending.wind_strength += step;
            menu.pending = menu.pending.bounded();
        }
        Action::Distance(n) => {
            menu.pending.distance += n;
            menu.pending = menu.pending.bounded();
        }
        Action::HudSize(n) => {
            menu.pending.hud_percent += n;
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
                menu.page = menu.help_from;
            }
            Err(_) => s.notify("error.controls"),
        },
        Action::Pick(_) => {}
        Action::Belt(i) if menu.picked.is_some() || i >= crate::pack::WIDTH => {
            menu.item(&s, i, false, false)
        }
        Action::Belt(i) => menu.requests.push(Order::Select(i)),
        Action::SortChest | Action::Store(_) => {
            if let Some(p) = menu.chest {
                let op = if let Action::Store(v) = action {
                    Some(v)
                } else {
                    None
                };
                menu.requests.push(Order::Chest(p, op));
            }
            menu.picked = None;
        }
        Action::Sort => {
            menu.requests.push(Order::Sort);
            menu.picked = None;
        }
        Action::Make(job) => {
            menu.requests.push(Order::Craft(job));
            menu.picked = None;
        }
        Action::Fire(op) => {
            if let Some((pos, _)) = menu.fire {
                menu.requests.push(Order::Fire(pos, op));
            }
        }
        Action::Training => {
            menu.training = true;
            menu.workshop = None;
        }
        Action::Invest(i) => menu.requests.push(Order::Invest(i)),
        Action::Talent(t) => menu.requests.push(Order::Talent(t)),
        Action::Workshop(page) => {
            menu.training = false;
            menu.workshop = page;
            menu.picked = None;
            menu.drag = None;
        }
        Action::Vsync(on) => menu.pending.vsync = on,
        Action::ScreenMode(mode) => {
            menu.sizes = mode.choices(monitor);
            menu.pending.screen = mode;
        }
        Action::Resolution(size) => menu.pending.size = size,
        Action::Reset => {
            menu.pending = default();
            menu.sizes = Screen::Window.choices(monitor);
        }
        Action::Apply => match menu.pending.save() {
            Ok(()) => {
                *graphics = menu.pending;
                menu.page = Page::Settings;
            }
            Err(e) => {
                warn!("Grafika: {e}");
                s.notify("error.graphics");
            }
        },
        Action::Exit => {
            exit.write(AppExit::Success);
        }
        Action::Share(value) if !s.remote => {
            s.shared = value;
            menu.save = !s.menu;
        }
        Action::Join(addr) => {
            if !menu.connecting {
                menu.join = Some(addr);
            }
        }
        Action::Next(forward) if menu.page == Page::Multiplayer => {
            let pages = menu.servers.len().div_ceil(6).max(1);
            menu.index = (menu.index + if forward { 1 } else { pages - 1 }) % pages;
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
