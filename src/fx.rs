//! Client presentation for damage, death and return. The simulation owns
//! the timing of the return and the period of protection against wildlife.
mod art;
mod return_light;
use crate::{
    game::{RETURN_TIME, Session},
    i18n::Locale,
    impact::Feedback,
    menu::Menu,
};
use bevy::{prelude::*, ui::FocusPolicy};
pub use return_light::{lights, setup as light_setup};

#[derive(Resource)]
pub struct Art {
    pub crest: Handle<Image>,
    edge: Handle<Image>,
    veil: Handle<Image>,
    spark: Handle<Image>,
    font: Handle<Font>,
}
#[derive(Component)]
pub struct Crest;
#[derive(Component)]
pub struct Screen;
#[derive(Component)]
pub struct Flare(pub usize);
#[derive(Component)]
pub struct Loss;

#[derive(Resource, Default)]
pub struct Pulse {
    hit: f32,
    strength: f32,
    direction: f32,
    pub elapsed: f32,
    loss: u32,
}
impl Pulse {
    pub fn recoil(&self) -> Vec2 {
        if self.hit == 0. {
            return Vec2::ZERO;
        }
        let t = (1. - self.hit) * 0.84;
        let kick = ((t * 29.).sin() * (-t * 10.).exp()) * self.strength;
        Vec2::new(-kick * 0.036, kick * self.direction * 0.032)
    }
    fn advance(&mut self, dt: f32, loss: u32) {
        self.elapsed = (self.elapsed + dt) % 600.;
        self.hit = (self.hit - dt / 0.84).max(0.);
        if loss > 0 {
            self.hit = 1.;
            self.loss = loss;
            self.direction = if self.direction > 0. { -1. } else { 1. };
            self.strength = (0.44 + loss as f32 * 0.092).min(1.);
        }
    }
}

pub fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>, assets: Res<AssetServer>) {
    commands.insert_resource(Art {
        crest: images.add(art::crest()),
        edge: images.add(art::edge()),
        veil: images.add(art::veil()),
        spark: images.add(art::spark()),
        font: assets.load("ui/menu/Lato-Bold.ttf"),
    });
    commands.spawn((
        Screen,
        ImageNode::default(),
        GlobalZIndex(16),
        Visibility::Hidden,
        Node {
            width: percent(100),
            height: percent(100),
            position_type: PositionType::Absolute,
            ..default()
        },
        FocusPolicy::Pass,
    ));
}

#[allow(clippy::too_many_arguments)]
pub fn screen(
    mut commands: Commands,
    s: Res<Session>,
    menu: Res<Menu>,
    time: Res<Time>,
    mut pulse: ResMut<Pulse>,
    mut events: MessageReader<Feedback>,
    art: Res<Art>,
    locale: Res<Locale>,
    mut layer: Single<(&mut ImageNode, &mut Visibility, &mut GlobalZIndex), With<Screen>>,
    mut losses: Query<(Entity, &mut Text, &mut TextColor, &mut UiTransform), With<Loss>>,
) {
    let (image, visible, order) = &mut *layer;
    let loss = events
        .read()
        .filter_map(|ev| match ev {
            Feedback::Hurt(n) => Some(*n),
            _ => None,
        })
        .sum();
    if s.menu {
        *pulse = default();
    } else {
        pulse.advance(if s.paused { 0. } else { time.delta_secs() }, loss);
    }
    let dead = s.death.is_some();
    if dead {
        // A quick return must not inherit the fatal hit's tint or recoil.
        pulse.hit = 0.;
    }
    let show_number = pulse.hit > 0. && !s.menu && !dead && !menu.hide_hud;
    let mut existing = false;
    for (entity, mut text, mut color, mut transform) in &mut losses {
        if !show_number {
            commands.entity(entity).despawn();
            continue;
        }
        existing = true;
        if loss > 0 || locale.is_changed() {
            **text = locale.format("hurt.loss", &[("n", &pulse.loss)]);
        }
        let t = 1. - pulse.hit;
        color.0.set_alpha((pulse.hit * 2.7).min(1.));
        transform.translation.y = px(-t * 48.);
        transform.scale = Vec2::splat(1. + 0.26 * (-t * 9.).exp());
    }
    if show_number && !existing {
        commands.spawn((
            Loss,
            GlobalZIndex(70),
            Text::new(locale.format("hurt.loss", &[("n", &pulse.loss)])),
            TextFont {
                font: art.font.clone(),
                font_size: 24.,
                ..default()
            },
            TextColor(Color::srgb_u8(255, 117, 99)),
            TextShadow {
                offset: Vec2::splat(1.8),
                color: Color::BLACK,
            },
            Node {
                position_type: PositionType::Absolute,
                left: percent(54.),
                top: percent(39.),
                ..default()
            },
            FocusPolicy::Pass,
        ));
    }
    let critical = !s.stats.creative && s.stats.hp * 4 <= s.stats.pools().hp;
    let (texture, tint, z) = if s.menu {
        visible.set_if_neq(Visibility::Hidden);
        return;
    } else if dead {
        (&art.veil, Color::WHITE, 16)
    } else if s.returning > 0. && pulse.hit == 0. {
        (
            &art.edge,
            Color::srgba(0.39, 0.96, 1., 0.82 * (s.returning / RETURN_TIME).powf(1.7)),
            -2,
        )
    } else if pulse.hit > 0. || critical {
        let heartbeat = if critical {
            0.20 + 0.13 * (pulse.elapsed * 4.3).sin().max(0.).powi(4)
        } else {
            0.
        };
        (
            &art.edge,
            Color::srgba(
                0.93,
                0.033,
                0.09,
                (heartbeat + 0.76 * pulse.strength * pulse.hit.powf(2.2)).min(0.84),
            ),
            if matches!(
                menu.page,
                crate::menu::Page::Inventory | crate::menu::Page::Map
            ) {
                30
            } else {
                -2
            },
        )
    } else {
        visible.set_if_neq(Visibility::Hidden);
        return;
    };
    visible.set_if_neq(Visibility::Inherited);
    order.set_if_neq(GlobalZIndex(z));
    if image.image != *texture || image.color != tint {
        image.image = texture.clone();
        image.color = tint;
    }
}

pub fn sparks(
    mut commands: Commands,
    s: Res<Session>,
    art: Res<Art>,
    pulse: Res<Pulse>,
    mut crest: Query<&mut UiTransform, With<Crest>>,
    mut sparks: Query<
        (Entity, &Flare, &mut ImageNode, &mut Node, &mut UiTransform),
        Without<Crest>,
    >,
) {
    if s.menu || s.death.is_none() && s.returning <= 0. {
        for (entity, ..) in &sparks {
            commands.entity(entity).despawn();
        }
        return;
    }
    let dead = s.death.is_some();
    let clock = pulse.elapsed;
    for mut tr in &mut crest {
        tr.translation.y = px((clock * 2.1).sin() * 3.);
    }
    if sparks.is_empty() {
        for i in 0..36 {
            commands.spawn((
                Flare(i),
                GlobalZIndex(17),
                Node {
                    position_type: PositionType::Absolute,
                    width: px(0),
                    height: px(0),
                    ..default()
                },
                ImageNode::new(art.spark.clone()),
                FocusPolicy::Pass,
            ));
        }
    }
    for (_, f, mut img, mut node, mut tr) in &mut sparks {
        let i = f.0 as f32;
        let bits = crate::world::hash(417, f.0 as i32, 1);
        let spread = |shift: u32| ((bits >> shift) & 255) as f32 / 255.;
        let seed = (i * 0.618034).fract();
        let size = 9. + (i * 0.328).fract() * 28.;
        let end = 1. - s.returning / RETURN_TIME;
        let t = if dead {
            (clock * (0.08 + 0.05 * seed) + i * 0.38).fract()
        } else {
            (end * (1.13 + spread(0) * 0.8) - 0.18 * spread(8)).clamp(0., 1.)
        };
        let alpha = (t * std::f32::consts::PI).sin().max(0.);
        let side = if f.0.is_multiple_of(2) { 1. } else { -1. };
        let x = if dead {
            50. + side * (16. + seed * 35.) + 2.5 * (i + 4. * t).sin()
        } else {
            50. + side * (5. + seed * 41.) * (1.22 - 0.38 * t) + 5. * (i + 5. * t).sin()
        };
        node.left = percent(x);
        node.top = percent(if dead {
            100. - t * 95.
        } else {
            104. - t * (74. + spread(16) * 56.) - spread(24) * 45.
        });
        node.width = px(size);
        node.height = px(size * if dead { 1. } else { 1.8 });
        tr.scale = Vec2::splat(0.83 + (i + clock * 4.).sin() * 0.22);
        img.color = if dead {
            Color::srgba(1., 0.59 + seed * 0.27, 0.19, alpha * 0.83)
        } else if f.0.is_multiple_of(3) {
            Color::srgba(1., 0.87, 0.45, alpha)
        } else {
            Color::srgba(0.68, 1., 1., alpha)
        };
    }
}
