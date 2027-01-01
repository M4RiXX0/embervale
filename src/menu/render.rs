//! Rebuild the UI only when the visible state changes.
use super::*;
#[derive(PartialEq)]
pub struct View {
    death: Option<crate::game::Death>,
    remote: bool,
    shared: bool,
    players: usize,
    connecting: bool,
    servers: Vec<(std::net::SocketAddr, String)>,
    index: usize,
    trash: bool,
    name: String,
    editing: bool,
    revision: u64,
    page: Page,
    pending: Graphics,
    graphics_tab: GraphicsTab,
    draft: Option<String>,
    message: crate::i18n::Message,
    slot: usize,
    creative: bool,
    chunks: bool,
    settings: crate::world::Settings,
    keys: Controls,
    capture: Option<CommandKey>,
    workshop: Option<WorkPage>,
    station: Option<Station>,
    magic: crate::magic::Spell,
    training: (bool, crate::game::Training, u64),
    picked: Option<inventory::Pick>,
    chest: Option<crate::pack::Chest>,
    pack: crate::pack::Pack,
    selected: usize,
    gear: crate::game::Gear,
    health: (u32, u32),
}
#[allow(clippy::too_many_arguments)]
pub fn render(
    locale: Res<Locale>,
    graphics: Res<Graphics>,
    stage: Res<crate::hand::Stage>,
    art: Res<crate::fx::Art>,
    icons: Res<Icons>,
    controls: Res<Controls>,
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    s: Res<Session>,
    m: Res<Menu>,
    roots: Query<Entity, With<Root>>,
    window: Single<&Window>,
    mut scale: ResMut<UiScale>,
    mut previous: Local<Option<View>>,
) {
    if matches!(m.page, Page::Play | Page::Map)
        || (s.slot == 0
            && !matches!(
                m.page,
                Page::Inventory | Page::Editor | Page::Help | Page::Graphics | Page::Death
            ))
    {
        if previous.take().is_some() {
            for id in &roots {
                commands.entity(id).despawn();
            }
        }
        let size = graphics.hud_scale(window.size());
        if scale.0 != size {
            scale.0 = size;
        }
        return;
    }
    let (w, h) = match m.page {
        Page::Death => (940., 670.),
        Page::Inventory if m.chest.is_some() => (1150., 640.),
        Page::Inventory => (1060., 640.),
        Page::Worlds => (850., 700.),
        Page::Create => (740., 848.),
        Page::Editor => (1210., 690.),
        Page::Home => (1050., 710.),
        Page::Help => (720., 940.),
        Page::Graphics => (756., 772.),
        Page::Settings => (720., 520.),
        _ => (720., 700.),
    };
    let size = (window.width() / w).min(window.height() / h).max(0.1);
    if scale.0 != size {
        scale.0 = size;
    }
    let view = View {
        death: s.death,
        remote: s.remote,
        shared: s.shared,
        players: m.players,
        connecting: m.connecting,
        servers: m.servers.clone(),
        index: m.index,
        trash: m.trash,
        name: m.name.clone(),
        editing: m.editing,
        revision: m.revision,
        page: m.page,
        pending: m.pending,
        graphics_tab: m.graphics_tab,
        draft: m.draft.clone(),
        message: s.message.clone(),
        slot: s.slot,
        creative: s.stats.creative,
        chunks: s.chunks,
        settings: s.settings,
        keys: m.keys,
        capture: m.capture,
        workshop: m.workshop,
        station: m.station,
        magic: s.stats.spell,
        training: (
            m.training,
            crate::game::Training {
                stamina: 0.,
                exhaustion: 0.,
                ..s.stats.training
            },
            s.stats.xp,
        ),
        picked: m.picked,
        chest: m
            .chest
            .map(|p| s.chests.get(&p).copied().unwrap_or_default()),
        pack: s.stats.pack,
        selected: s.stats.selected,
        gear: s.stats.gear,
        health: (s.stats.hp, s.stats.mana.0 as u32),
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
    } else if m.page != Page::Death {
        root.insert(BackgroundColor(crate::theme::SCRIM));
    }
    root.with_children(|p| {
        if m.page == Page::Death {
            ui.death(p, &s, &art);
            return;
        }
        if m.page == Page::Inventory {
            ui.inventory(p, &s, &m, &icons, &controls);
            return;
        }
        if home {
            ui.image(p, "logo", 570., 114.);
            ui.home(p, &m);
            if !s.message.is_empty() {
                ui.text(p, s.message.render(&locale), 16., GOLD);
            }
            return;
        } else {
            ui.image(p, "logo", 250., 50.);
        }
        p.spawn((
            Node {
                padding: UiRect {
                    top: px(6),
                    ..UiRect::axes(px(28), px(24))
                },
                border: UiRect::all(px(1)),
                ..column(10.)
            },
            frame(&assets),
        ))
        .with_children(|q| ui.page(q, &s, &m, &mut images));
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
