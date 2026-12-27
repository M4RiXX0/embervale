//! Rebuild the UI only when the visible state changes.
use super::*;
#[derive(PartialEq)]
pub struct View {
    index: usize,
    trash: bool,
    name: String,
    editing: bool,
    revision: u64,
    page: Page,
    pending: Graphics,
    draft: Option<String>,
    message: crate::i18n::Message,
    slot: usize,
    creative: bool,
    chunks: bool,
    settings: crate::world::Settings,
    keys: Controls,
    capture: Option<CommandKey>,
    workshop: Option<usize>,
    magic: (bool, crate::magic::Spell),
    training: (bool, crate::game::Training, u32),
    picked: Option<inventory::Pick>,
    chest: Option<crate::pack::Chest>,
    pack: crate::pack::Pack,
    selected: usize,
    gear: crate::game::Gear,
    health: (u32, u32),
    reserve: [u32; 7],
}
#[allow(clippy::too_many_arguments)]
pub fn render(
    locale: Res<Locale>,
    stage: Res<crate::hand::Stage>,
    icons: Res<Icons>,
    controls: Res<Controls>,
    mut commands: Commands,
    assets: Res<AssetServer>,
    s: Res<Session>,
    m: Res<Menu>,
    roots: Query<Entity, With<Root>>,
    window: Single<&Window>,
    mut scale: ResMut<UiScale>,
    mut previous: Local<Option<View>>,
) {
    if m.page == Page::Play || (s.slot == 0 && m.page != Page::Inventory) {
        if previous.take().is_some() {
            for id in &roots {
                commands.entity(id).despawn();
            }
            scale.0 = 1.;
        }
        return;
    }
    let (w, h) = match m.page {
        Page::Inventory if m.chest.is_some() => (1150., 640.),
        Page::Inventory => (1060., 640.),
        Page::Worlds => (850., 700.),
        Page::Create => (740., 780.),
        Page::Editor => (955., 675.),
        Page::Home => (1050., 710.),
        Page::Help => (720., 830.),
        Page::Graphics => (720., 1040.),
        _ => (720., 700.),
    };
    let size = (window.width() / w).min(window.height() / h).max(0.1);
    if scale.0 != size {
        scale.0 = size;
    }
    let view = View {
        index: m.index,
        trash: m.trash,
        name: m.name.clone(),
        editing: m.editing,
        revision: m.revision,
        page: m.page,
        pending: m.pending,
        draft: m.draft.clone(),
        message: s.message.clone(),
        slot: s.slot,
        creative: s.stats.creative,
        chunks: s.chunks,
        settings: s.settings,
        keys: m.keys,
        capture: m.capture,
        workshop: m.workshop,
        magic: (m.spellbook, s.stats.spell),
        training: (m.training, s.stats.training, s.stats.xp),
        picked: m.picked,
        chest: m
            .chest
            .map(|p| s.chests.get(&p).copied().unwrap_or_default()),
        pack: s.stats.pack,
        selected: s.stats.selected,
        gear: s.stats.gear,
        health: (s.stats.hp, s.stats.mana.0 as u32),
        reserve: s.stats.bag,
    };
    if !locale.is_changed() && previous.as_ref() == Some(&view) {
        return;
    }
    *previous = Some(view);
    for id in &roots {
        commands.entity(id).despawn();
    }
    let ui = Style {
        locale: &locale,
        portrait_image: stage.image.clone(),
        assets: &assets,
        font: assets.load("ui/menu/Lato-Bold.ttf"),
    };
    let home = m.page == Page::Home;
    let mut root = commands.spawn((
        Root,
        GlobalZIndex(20),
        Node {
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            ..column(if home { 18. } else { 12. })
        },
    ));
    if s.menu || m.page == Page::Loading {
        root.insert(ImageNode::new(assets.load("ui/menu/dusk.png")));
    } else {
        root.insert(BackgroundColor(Color::srgba(0.01, 0.025, 0.06, 0.63)));
    }
    root.with_children(|p| {
        if m.page == Page::Inventory {
            ui.inventory(p, &s, &m, &icons, &controls);
            return;
        }
        if home {
            ui.image(p, "logo", 570., 114.);
            ui.home(p, &m);
            p.spawn((
                Node {
                    padding: UiRect::axes(px(18), px(6)),
                    ..row()
                },
                BackgroundColor(Color::srgba(0.026, 0.058, 0.112, 0.94)),
                BorderRadius::all(px(20)),
            ))
            .with_children(|q| ui.language(q));
            if !s.message.is_empty() {
                ui.text(p, s.message.render(&locale), 16., GOLD);
            }
            return;
        } else {
            ui.image(p, "logo", 310., 62.);
        }
        p.spawn((
            Node {
                padding: UiRect::all(px(22)),
                border: UiRect::all(px(2)),
                ..column(10.)
            },
            BackgroundColor(Color::srgba(0.025, 0.065, 0.112, 0.955)),
            BorderRadius::all(px(20)),
            BorderColor::all(Color::srgb_u8(95, 174, 166)),
        ))
        .with_children(|q| ui.page(q, &s, &m));
    });
}

#[derive(Component)]
pub struct Fill;
#[derive(Component)]
pub struct Count;
pub fn progress(
    locale: Res<Locale>,
    cache: Res<ChunkEntities>,
    mut bar: Query<&mut Node, With<Fill>>,
    mut text: Query<&mut Text, With<Count>>,
) {
    let (done, total) = cache.progress();
    if total == 0 {
        return;
    }
    let percentage = 100 * done / total;
    for mut node in &mut bar {
        node.width = percent(percentage as f32);
    }
    for mut label in &mut text {
        label.0 = locale.format(
            "world.progress",
            &[
                ("done", &(done)),
                ("total", &(total)),
                ("percentage", &(percentage)),
            ],
        );
    }
}
