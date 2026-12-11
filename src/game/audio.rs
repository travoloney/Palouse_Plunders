use std::collections::HashMap;
use macroquad::audio::{load_sound, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound};
use macroquad::prelude::get_time;

use crate::game::{enemy::EnemyKind, stage::Stage};

#[derive(Hash, Eq, PartialEq, Clone, Copy, Debug)]
pub enum Sfx {
    EnemyHit(EnemyKind),
    EnemyDeath,
    PlayerHit,
    PlayerDeath,
    XpSmall,
    XpMedium,
    XpLarge,
    LevelUp,
}

#[derive(Hash, Eq, PartialEq, Clone, Copy, Debug)]
pub enum BgmTrack {
    Menu,
    Stage(Stage),
    GameOver,
}

pub struct AudioManager {
    sfx: HashMap<Sfx, Sound>,
    last_played: HashMap<Sfx, f64>,
    bgm_tracks: HashMap<BgmTrack, Sound>,
    current_bgm: Option<BgmTrack>,
    bgm_ducked: bool,
    pub bgm_muted: bool,
    pub master_volume: f32,
    pub bgm_volume: f32,
    pub sfx_volume: f32,
    sfx_cooldown: f64,
}

impl AudioManager {
    pub async fn load() -> Self {
        let mut sfx = HashMap::new();

        let universal_files = [
            (Sfx::PlayerHit, "assets/audio/player_hit.wav"),
            (Sfx::PlayerDeath, "assets/audio/player_death.wav"),
            (Sfx::EnemyDeath, "assets/audio/enemy_death.wav"),
            (Sfx::XpSmall, "assets/audio/xp_small.wav"),
            (Sfx::XpMedium, "assets/audio/xp_medium.wav"),
            (Sfx::XpLarge, "assets/audio/xp_large.wav"),
            (Sfx::LevelUp, "assets/audio/level_up.wav"),
        ];

        for (key, path) in universal_files {
            if let Ok(sound) = load_sound(path).await {
                sfx.insert(key, sound);
            }
        }

        let enemy_hit_files = [
            (EnemyKind::Squirrel, "assets/audio/squirrel_hit.wav"),
        ];

        for (kind, path) in enemy_hit_files {
            if let Ok(sound) = load_sound(path).await {
                sfx.insert(Sfx::EnemyHit(kind), sound);
            }
        }

        let mut bgm_tracks = HashMap::new();
        let bgm_files = [
            (BgmTrack::Menu, "assets/audio/bgm.ogg"),
            (BgmTrack::Stage(Stage::Fields), "assets/audio/bgm_fields.ogg"),
            (BgmTrack::Stage(Stage::Campus), "assets/audio/bgm_campus.ogg"),
            (BgmTrack::Stage(Stage::Downtown), "assets/audio/bgm_downtown.ogg"),
            (BgmTrack::GameOver, "assets/audio/continue.ogg"),
        ];

        for (track, path) in bgm_files {
            if let Ok(sound) = load_sound(path).await {
                bgm_tracks.insert(track, sound);
            }
        }

        Self {
            sfx,
            last_played: HashMap::new(),
            bgm_tracks,
            current_bgm: None,
            bgm_ducked: false,
            bgm_muted: false,
            master_volume: 1.0,
            bgm_volume: 0.4,
            sfx_volume: 0.4,
            sfx_cooldown: 0.06,
        }
    }

    fn effective_bgm_volume(&self) -> f32 {
        let duck_factor = if self.bgm_ducked { 0.28 } else { 1.0 };
        (self.master_volume * self.bgm_volume * duck_factor).clamp(0.0, 1.0)
    }

    pub fn play_sfx(&mut self, effect: Sfx) {
        let resolved = match effect {
            Sfx::EnemyHit(kind) if !self.sfx.contains_key(&Sfx::EnemyHit(kind)) => {
                Sfx::EnemyHit(EnemyKind::Squirrel)
            }
            other => other,
        };

        let now = get_time();
        if let Some(&last) = self.last_played.get(&resolved) {
            if now - last < self.sfx_cooldown {
                return;
            }
        }

        if let Some(sound) = self.sfx.get(&resolved) {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: false,
                    volume: (self.master_volume * self.sfx_volume).clamp(0.0, 1.0),
                },
            );
            self.last_played.insert(resolved, now);
        }
    }

    /// Switches to the desired BGM track only if it differs from what is currently playing.
    /// Falls back to `BgmTrack::Menu` if a track's `.ogg` file has not been added yet.
    pub fn set_bgm(&mut self, requested: BgmTrack) {
        let resolved = if self.bgm_tracks.contains_key(&requested) {
            requested
        } else {
            BgmTrack::Menu
        };

        if self.current_bgm == Some(resolved) {
            return;
        }

        if let Some(prev) = self.current_bgm.take() {
            if let Some(sound) = self.bgm_tracks.get(&prev) {
                stop_sound(sound);
            }
        }

        if !self.bgm_muted {
            if let Some(sound) = self.bgm_tracks.get(&resolved) {
                play_sound(
                    sound,
                    PlaySoundParams {
                        looped: true,
                        volume: self.effective_bgm_volume(),
                    },
                );
            }
        }

        self.current_bgm = Some(resolved);
    }

    /// Lowers BGM volume when paused (or selecting upgrades) so audio steps into the background.
    pub fn set_bgm_ducked(&mut self, ducked: bool) {
        if self.bgm_ducked == ducked {
            return;
        }
        self.bgm_ducked = ducked;
        self.update_bgm_volume();
    }

    pub fn toggle_bgm_mute(&mut self) {
        self.bgm_muted = !self.bgm_muted;
        if let Some(track) = self.current_bgm {
            if let Some(sound) = self.bgm_tracks.get(&track) {
                if self.bgm_muted {
                    stop_sound(sound);
                } else {
                    play_sound(
                        sound,
                        PlaySoundParams {
                            looped: true,
                            volume: self.effective_bgm_volume(),
                        },
                    );
                }
            }
        }
    }

    pub fn update_bgm_volume(&self) {
        if let Some(track) = self.current_bgm {
            if let Some(sound) = self.bgm_tracks.get(&track) {
                set_sound_volume(sound, self.effective_bgm_volume());
            }
        }
    }
}