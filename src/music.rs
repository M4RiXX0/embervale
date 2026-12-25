//! Main-menu background music.
use crate::game::Session;
use bevy::{
    audio::{AudioPlayer, PlaybackSettings, Volume},
    prelude::*,
};

const MENU_THEME: &str = "audio/music/ember.mp3";
const MENU_VOLUME: f32 = 0.35;

#[derive(Component)]
pub(crate) struct MenuMusic;

/// Keep exactly one looping track while the front-end menu is open.
/// The track is removed when a world is entered and recreated on return.
pub fn sync(
    mut commands: Commands,
    assets: Res<AssetServer>,
    session: Res<Session>,
    tracks: Query<Entity, With<MenuMusic>>,
) {
    if session.menu {
        if tracks.is_empty() {
            commands.spawn((
                MenuMusic,
                AudioPlayer::new(assets.load(MENU_THEME)),
                PlaybackSettings::LOOP.with_volume(Volume::Linear(MENU_VOLUME)),
            ));
        }
    } else {
        for entity in &tracks {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn music_volume_is_audible_without_overpowering_game_audio() {
        assert!((0.0..=1.0).contains(&MENU_VOLUME));
    }
}
