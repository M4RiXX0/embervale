//! The prepared spell belongs to the character. Live effects belong to the encounter.
use crate::{game::Session, world::World};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Spell {
    #[default]
    Spark,
    Lantern,
    Ward,
    Heal,
}
#[derive(Deserialize)]
struct SpellDefinition {
    spell: Spell,
    key: String,
    cost: u32,
    level: u32,
    color: [u8; 3],
}

fn spell_definitions() -> &'static [SpellDefinition] {
    use std::sync::OnceLock;
    static DEFINITIONS: OnceLock<Vec<SpellDefinition>> = OnceLock::new();
    DEFINITIONS.get_or_init(|| {
        let definitions: Vec<SpellDefinition> = crate::data::load_ron("spells.ron")
            .unwrap_or_else(|error| panic!("Nie można wczytać definicji zaklęć: {error}"));
        assert!(
            definitions.len() == Spell::ALL.len()
                && Spell::ALL.iter().all(|spell| {
                    definitions
                        .iter()
                        .filter(|definition| definition.spell == *spell)
                        .count()
                        == 1
                })
                && definitions.iter().all(|definition| {
                    !definition.key.is_empty() && definition.cost > 0 && definition.level > 0
                }),
            "Nieprawidłowe definicje zaklęć"
        );
        definitions
    })
}

impl Spell {
    pub const ALL: [Self; 4] = [Self::Spark, Self::Lantern, Self::Ward, Self::Heal];

    fn definition(self) -> &'static SpellDefinition {
        spell_definitions()
            .iter()
            .find(|definition| definition.spell == self)
            .expect("Brak definicji zaklęcia")
    }

    pub fn key(self) -> &'static str {
        &self.definition().key
    }

    pub fn cost(self) -> u32 {
        self.definition().cost
    }

    pub fn level(self) -> u32 {
        self.definition().level
    }

    pub fn color(self) -> Color {
        let [red, green, blue] = self.definition().color;
        Color::srgb_u8(red, green, blue)
    }
}
#[derive(Default)]
pub struct Magic {
    pub ward: f32,
    pub light: f32,
    pub cooldown: f32,
    bolt: Option<Bolt>,
}
#[derive(Clone, Copy)]
struct Bolt {
    pos: Vec3,
    dir: Vec3,
    remaining: f32,
    damage: u8,
}
impl Session {
    pub fn cast(&mut self, camera: &Transform) -> Result<(), &'static str> {
        let spell = self.stats.spell;
        let m = &mut self.encounter.magic;
        if self.stats.creative || self.stats.level() < spell.level() {
            return Err("magic.locked");
        }
        if m.cooldown > 0. {
            return Err("magic.wait");
        }
        if spell == Spell::Heal {
            self.stats.heal()?;
        } else {
            if self.stats.mana.0 < spell.cost() as f32 {
                return Err("magic.mana");
            }
            match spell {
                Spell::Spark => {
                    if m.bolt.is_some() {
                        return Err("magic.wait");
                    }
                    m.bolt = Some(Bolt {
                        pos: camera.translation,
                        dir: *camera.forward(),
                        remaining: 15.,
                        damage: 6 + self.stats.attribute(4) as u8 / 2,
                    });
                }
                Spell::Lantern if m.light <= 0. => m.light = 45.,
                Spell::Ward if m.ward <= 0. => m.ward = 12.,
                _ => return Err("magic.active"),
            }
            self.stats.mana.0 -= spell.cost() as f32;
        }
        m.cooldown = 0.6;
        Ok(())
    }
    pub fn tick_magic(&mut self, world: &World, dt: f32) {
        let m = &mut self.encounter.magic;
        for timer in [&mut m.light, &mut m.ward, &mut m.cooldown] {
            *timer = (*timer - dt).max(0.);
        }
        let Some(mut bolt) = m.bolt.take() else {
            return;
        };
        let distance = (dt * 26.).min(bolt.remaining);
        let steps = (distance * 10.).ceil().max(1.) as usize;
        for _ in 0..steps {
            bolt.pos += bolt.dir * (distance / steps as f32);
            world.settings.cross(&mut bolt.pos);
            let p = bolt.pos.floor().as_ivec3();
            if !world.editable(p) || world.solid(p) {
                return;
            }
            let mut d = self.encounter.pos - bolt.pos;
            world.settings.cross(&mut d);
            if self.encounter.hp > 0
                && d.length_squared() <= 0.33
                && crate::life::clear(world, bolt.pos, d)
            {
                self.hit_spirit(bolt.damage);
                return;
            }
        }
        bolt.remaining -= distance;
        if bolt.remaining > 0. {
            self.encounter.magic.bolt = Some(bolt);
        }
    }
}
#[derive(Component)]
pub struct Mote(usize);
#[derive(Component)]
pub struct Readout;

pub fn setup(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let cube = meshes.add(Cuboid::from_length(1.));
    for (group, spell) in [Spell::Spark, Spell::Lantern].into_iter().enumerate() {
        let material = mats.add(StandardMaterial {
            base_color: spell.color(),
            emissive: LinearRgba::from(spell.color()) * 3.,
            unlit: true,
            ..default()
        });
        for i in 0..5 {
            commands.spawn((
                Mote(group * 5 + i),
                Mesh3d(cube.clone()),
                MeshMaterial3d(material.clone()),
                Visibility::Hidden,
                bevy::light::NotShadowCaster,
            ));
        }
    }
    commands.spawn((
        Readout,
        Text::new(""),
        TextFont {
            font: assets.load("ui/menu/Lato-Bold.ttf"),
            font_size: 17.,
            ..default()
        },
        TextColor(Color::WHITE),
        Visibility::Hidden,
        Node {
            position_type: PositionType::Absolute,
            right: px(20),
            top: px(18),
            padding: UiRect::axes(px(14), px(9)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.025, 0.055, 0.095, 0.88)),
        BorderRadius::all(px(8)),
    ));
}

pub fn display(
    s: Res<Session>,
    world: Res<World>,
    camera: Single<&Transform, With<crate::player::Player>>,
    terrain: Res<crate::TerrainMaterial>,
    mut materials: ResMut<Assets<crate::ChunkMaterial>>,
    mut motes: Query<(&Mote, &mut Transform, &mut Visibility), Without<crate::player::Player>>,
) {
    let m = &s.encounter.magic;
    let lit = !s.menu && m.light > 0.;
    if materials
        .get(&terrain.1)
        .is_some_and(|mat| mat.extension.lantern != f32::from(lit))
        && let Some(mat) = materials.get_mut(&terrain.1)
    {
        mat.extension.lantern = f32::from(lit);
    }
    for (mote, mut tf, mut vis) in &mut motes {
        let i = (mote.0 % 5) as f32;
        let angle = m.light * 3. + i * 1.57;
        let (offset, size) = if mote.0 >= 5 && lit {
            let center = *camera.forward() * 1.45
                + *camera.left() * 0.72
                + *camera.up() * (0.36 + 0.07 * (m.light * 2.).sin());
            let orbit = if i == 0. {
                Vec3::ZERO
            } else {
                *camera.right() * angle.sin() * 0.1 + *camera.up() * angle.cos() * 0.08
            };
            if !crate::life::clear(&world, camera.translation, center + orbit) {
                vis.set_if_neq(Visibility::Hidden);
                continue;
            }
            (center + orbit, if i == 0. { 0.045 } else { 0.012 })
        } else if mote.0 < 5
            && !s.menu
            && let Some(b) = m.bolt
        {
            let mut delta = b.pos - camera.translation;
            world.settings.cross(&mut delta);
            (delta - b.dir * i * 0.125, 0.14 - i * 0.027)
        } else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        vis.set_if_neq(Visibility::Inherited);
        *tf = Transform::from_translation(camera.translation + offset)
            .with_scale(Vec3::splat(size))
            .with_rotation(Quat::from_rotation_z(angle + 0.7));
    }
}
#[derive(Default)]
pub struct Status(Option<(Spell, u32, u32, bool, bool)>);
pub fn hud(
    s: Res<Session>,
    cursor: Single<&bevy::window::CursorOptions>,
    controls: Res<crate::Controls>,
    locale: Res<crate::i18n::Locale>,
    mut cache: Local<Status>,
    mut readout: Single<(&mut Text, &mut TextColor, &mut Visibility), With<Readout>>,
) {
    let (text, color, vis) = &mut *readout;
    if s.menu || cursor.visible || s.stats.creative {
        vis.set_if_neq(Visibility::Hidden);
        cache.0 = None;
        return;
    }
    let spell = s.stats.spell;
    let m = &s.encounter.magic;
    let light = m.light.ceil() as u32;
    let ward = m.ward.ceil() as u32;
    let ready = s.stats.mana.0 >= spell.cost() as f32;
    let state = Some((spell, light, ward, ready, m.cooldown > 0.));
    if state == cache.0 && !locale.is_changed() && !controls.is_changed() {
        return;
    }
    cache.0 = state;
    vis.set_if_neq(Visibility::Inherited);
    color.0 = if ready {
        spell.color()
    } else {
        Color::srgb_u8(182, 185, 196)
    };
    let key = controls.label(crate::Key::Heal, &locale);
    text.0 = format!(
        "[{}]  {}  ·  {} MP",
        if m.cooldown > 0. { "…" } else { &key },
        locale.text(spell.key()),
        spell.cost()
    );
    for (effect, n) in [(Spell::Lantern, light), (Spell::Ward, ward)] {
        if n > 0 {
            text.0
                .push_str(&format!("\n{}  ·  {n} s", locale.text(effect.key())));
        }
    }
}

#[cfg(test)]
mod tests;
