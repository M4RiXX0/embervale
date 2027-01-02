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
    select: Option<Select>,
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
    fire: Option<(IVec3, Block, Option<Block>, bool)>,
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
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    s: Res<Session>,
    m: Res<Menu>,
    roots: Query<Entity, With<Root>>,
    window: Single<&Window>,
    mut scale: ResMut<UiScale>,
    mut previous: Local<Option<View>>,
    mut cover: Local<Option<[Handle<Image>; 2]>>,
) {
    if matches!(m.page, Page::Play | Page::Map)
        || (s.slot == 0
            && !matches!(
                m.page,
                Page::Inventory
                    | Page::Editor
                    | Page::Help
                    | Page::Graphics
                    | Page::Death
                    | Page::Settings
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
        Page::Inventory if m.chest.is_some() => (1280., 624.),
        Page::Inventory if s.stats.creative && s.stats.pack.backpack().is_some() => (1160., 762.),
        Page::Inventory => (1160., 624.),
        Page::Worlds => (876., 714.),
        Page::Multiplayer => (748., 742.),
        Page::Create => (750., 680.),
        Page::Editor => (1040., 674.),
        Page::Home => (920., 664.),
        Page::Help => (1080., 700.),
        Page::Graphics => (786., 710.),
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
        select: m.select,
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
        fire: m.fire.map(|(pos, kind)| {
            (
                pos,
                kind,
                s.hearths.get(&pos).and_then(|h| h.item()),
                s.navigation.home == Some(pos.to_array()),
            )
        }),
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
        select: m.select,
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
        // Keep the two large images live across a world change. Otherwise
        // returning to the menu flashes an empty sky while the PNGs reload.
        let images = cover.get_or_insert_with(|| {
            [
                assets.load("ui/menu/dusk.png"),
                assets.load("ui/menu/logo.png"),
            ]
        });
        root.insert((
            BackgroundColor(crate::theme::INSET),
            ImageNode::new(images[0].clone()),
        ));
    } else if m.page != Page::Death {
        root.insert(BackgroundColor(crate::theme::SCRIM));
    }
    root.with_children(|p| {
        if m.page == Page::Death {
            ui.death(p, &s, &art);
            return;
        }
        if m.page == Page::Inventory {
            ui.inventory(p, &s, &m, &icons);
            return;
        }
        if !s.message.is_empty() {
            p.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(8),
                    max_width: percent(90),
                    padding: UiRect::axes(px(14), px(6)),
                    ..default()
                },
                BackgroundColor(crate::theme::INSET),
                BorderRadius::all(px(8)),
            ))
            .with_children(|toast| ui.text(toast, s.message.render(&locale), 16., GOLD));
        }
        if home {
            if let Some([_, logo]) = cover.as_ref() {
                p.spawn((
                    ImageNode::new(logo.clone()),
                    Node {
                        width: px(510),
                        height: px(102),
                        ..default()
                    },
                ));
            }
            ui.home(p, &m);
            return;
        }
        if m.select.is_some() {
            widgets::backdrop(p);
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
            frame(),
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
