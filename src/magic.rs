//! The prepared spell belongs to the character. Live effects belong to the encounter.
use crate::{game::Session, world::World};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
mod wheel;
pub use wheel::{Wheel, free_input, hud, move_pointer, select};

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
    intellect: u32,
    magic: u32,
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
                    !definition.key.is_empty()
                        && definition.cost > 0
                        && definition.level > 0
                        && (1..=20).contains(&definition.intellect)
                        && (1..=20).contains(&definition.magic)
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
    fn cooldown(self) -> f32 {
        match self {
            Self::Spark => 0.6,
            Self::Lantern => 1.,
            Self::Ward => 4.,
            Self::Heal => 5.,
        }
    }

    pub fn level(self) -> u32 {
        self.definition().level
    }

    pub fn unlocked(self, stats: &crate::game::Stats) -> bool {
        let d = self.definition();
        stats.level() >= d.level
            && stats.attribute(4) >= d.intellect
            && stats.attribute(5) >= d.magic
    }
    pub fn requirements(self) -> String {
        let d = self.definition();
        format!("INT {} · MAG {}", d.intellect, d.magic)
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
    cooldowns: [f32; 4],
    pub pulse: f32,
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
        if self.stats.creative || !spell.unlocked(&self.stats) {
            return Err("magic.locked");
        }
        if m.cooldowns[spell as usize] > 0. {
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
        m.cooldowns[spell as usize] = spell.cooldown();
        m.pulse = 0.6;
        Ok(())
    }
    pub fn tick_magic(&mut self, world: &World, dt: f32) {
        let m = &mut self.encounter.magic;
        for timer in [&mut m.light, &mut m.ward, &mut m.pulse]
            .into_iter()
            .chain(&mut m.cooldowns)
        {
            *timer = (*timer - dt).max(0.);
        }
        let Some(mut bolt) = m.bolt.take() else {
            return;
        };
        let distance = (dt * 26.).min(bolt.remaining);
        // Intersect the whole swept segment once, even for small, fast fish.
        let animal = self
            .encounter
            .animal_target(world, bolt.pos, bolt.dir, distance);
        let travel = animal.as_ref().map_or(distance, |hit| hit.distance);
        let steps = (travel * 10.).ceil().max(1.) as usize;
        let step = travel / steps as f32;
        for _ in 0..steps {
            bolt.pos += bolt.dir * step;
            world.settings.cross(&mut bolt.pos);
            let p = bolt.pos.floor().as_ivec3();
            if !world.editable(p) || world.solid_at(bolt.pos).is_some() {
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
        if let Some(hit) = animal {
            self.hit_animal(world, hit, bolt.damage);
            return;
        }
        bolt.remaining -= distance;
        if bolt.remaining > 0. {
            self.encounter.magic.bolt = Some(bolt);
        }
    }
}
#[derive(Component)]
pub struct Mote(usize);

pub fn setup(
    mut commands: Commands,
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
#[cfg(test)]
mod tests;
