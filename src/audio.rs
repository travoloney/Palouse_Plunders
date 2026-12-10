use crate::game::{self, Game};
use macroquad::prelude::*;

use macroquad::audio::{
    PlaySoundParams, Sound, load_sound_from_bytes, play_sound, set_sound_volume, stop_sound,
};
const SFX_DATA: &[&[u8]] = &[
    include_bytes!("../../assets/palouse_sfx/seed_mortar.wav"),
    include_bytes!("../../assets/palouse_sfx/storm_coil.wav"),
    include_bytes!("../../assets/palouse_sfx/hawk_bow.wav"),
    include_bytes!("../../assets/palouse_sfx/twin_comets.wav"),
    include_bytes!("../../assets/palouse_sfx/skyburst.wav"),
    include_bytes!("../../assets/palouse_sfx/pitchfork.wav"),
    include_bytes!("../../assets/palouse_sfx/goo_bomb.wav"),
    include_bytes!("../../assets/palouse_sfx/wire_trap.wav"),
    include_bytes!("../../assets/palouse_sfx/scythe.wav"),
    include_bytes!("../../assets/palouse_sfx/haymaker.wav"),
    include_bytes!("../../assets/palouse_sfx/frost_bell.wav"),
    include_bytes!("../../assets/palouse_sfx/cougar_claws.wav"),
    include_bytes!("../../assets/palouse_sfx/crimson_hammer.wav"),
    include_bytes!("../../assets/palouse_sfx/static_ring.wav"),
    include_bytes!("../../assets/palouse_sfx/wheat_whirl.wav"),
    include_bytes!("../../assets/palouse_sfx/ember_burst.wav"),
    include_bytes!("../../assets/palouse_sfx/slingshot.wav"),
    include_bytes!("../../assets/palouse_sfx/hit.wav"),
    include_bytes!("../../assets/palouse_sfx/hurt.wav"),
    include_bytes!("../../assets/palouse_sfx/xp.wav"),
    include_bytes!("../../assets/palouse_sfx/health.wav"),
    include_bytes!("../../assets/palouse_sfx/menu.wav"),
    include_bytes!("../../assets/palouse_sfx/purchase.wav"),
    include_bytes!("../../assets/palouse_sfx/level.wav"),
    include_bytes!("../../assets/palouse_sfx/boss_spawn.wav"),
    include_bytes!("../../assets/palouse_sfx/boss_rage.wav"),
    include_bytes!("../../assets/palouse_sfx/boss_charge.wav"),
    include_bytes!("../../assets/palouse_sfx/boss_impact.wav"),
    include_bytes!("../../assets/palouse_sfx/boss_defeat.wav"),
    include_bytes!("../../assets/palouse_sfx/death.wav"),
    include_bytes!("../../assets/palouse_sfx/victory.wav"),
    include_bytes!("../../assets/palouse_sfx/fox.wav"),
    include_bytes!("../../assets/palouse_sfx/butch.wav"),
    include_bytes!("../../assets/palouse_sfx/hawk.wav"),
    include_bytes!("../../assets/palouse_sfx/cub.wav"),
    include_bytes!("../../assets/palouse_sfx/enemy_shot.wav"),
    include_bytes!("../../assets/palouse_sfx/footstep.wav"),
    include_bytes!("../../assets/palouse_sfx/bird.wav"),
    include_bytes!("../../assets/palouse_sfx/wind.wav"),
    include_bytes!("../../assets/palouse_sfx/medkit_drop.wav"),
    include_bytes!("../../assets/palouse_sfx/extend.wav"),
    include_bytes!("../../assets/palouse_sfx/explosion.wav"),
    include_bytes!("../../assets/palouse_sfx/wire_trigger.wav"),
    include_bytes!("../../assets/palouse_sfx/longbow.wav"),
];
pub(crate) struct AudioFrame {
    screen: game::Screen,
    hp: u16,
    xp: u32,
    level: u32,
    kills: u32,
    shots: u64,
    hostile: usize,
    bosses: usize,
    rage: bool,
    warning: bool,
    impact: bool,
    packs: usize,
    upgrades: u32,
    elapsed: f32,
}
impl AudioFrame {
    pub(crate) fn capture(g: &Game) -> Self {
        let bosses = g.enemies().iter().filter(|e| e.kind().is_boss());
        Self {
            screen: g.screen(),
            hp: g.player_health(),
            xp: g.experience(),
            level: g.level_progress().0,
            kills: g.defeated(),
            shots: g.audio_shots(),
            hostile: g.hostile_shots().len(),
            bosses: g.bosses_alive(),
            rage: bosses.clone().any(|e| e.health().fraction() <= 0.5),
            warning: bosses
                .clone()
                .any(|e| e.attack_cue().is_some() || e.palouse_takeoff().is_some()),
            impact: bosses.clone().any(|e| e.palouse_impact().is_some()),
            packs: g.health_packs().len(),
            upgrades: g.pending_upgrades(),
            elapsed: g.elapsed(),
        }
    }
}
const MUSIC_DATA: &[&[u8]] = &[
    include_bytes!("../../assets/palouse_sfx/music_menu.wav"),
    include_bytes!("../../assets/palouse_sfx/music_fields.wav"),
    include_bytes!("../../assets/palouse_sfx/music_campus.wav"),
    include_bytes!("../../assets/palouse_sfx/music_downtown.wav"),
    include_bytes!("../../assets/palouse_sfx/music_boss.wav"),
    include_bytes!("../../assets/palouse_sfx/music_death.wav"),
    include_bytes!("../../assets/palouse_sfx/music_victory.wav"),
];
pub(crate) struct GameSounds {
    music: Vec<Option<Sound>>,
    levels: [f32; 7],
    playing: [bool; 7],
    pub(crate) music_muted: bool,
    pub(crate) music_volume: f32,
    sounds: Vec<Option<Sound>>,
    last: Vec<f64>,
    pub(crate) muted: bool,
    step: f32,
    ambient: f32,
}
impl GameSounds {
    pub(crate) async fn load() -> Self {
        let mut sounds = Vec::new();
        for data in SFX_DATA {
            sounds.push(load_sound_from_bytes(data).await.ok());
        }
        // Keep the tracks mixed by the team on main. The new boss and victory
        // tracks are original procedural music. Each session can run offline.
        let team_music: [Option<&[u8]>; 7] = [
            Some(include_bytes!("../../assets/audio/bgm.ogg")),
            Some(include_bytes!("../../assets/audio/bgm_fields.ogg")),
            Some(include_bytes!("../../assets/audio/bgm_campus.ogg")),
            Some(include_bytes!("../../assets/audio/bgm_downtown.ogg")),
            None,
            Some(include_bytes!("../../assets/audio/continue.ogg")),
            None,
        ];
        let mut music = Vec::new();
        for (i, fallback) in MUSIC_DATA.iter().enumerate() {
            let sound = if let Some(data) = team_music[i] {
                load_sound_from_bytes(data).await.ok()
            } else {
                None
            };
            music.push(match sound {
                Some(sound) => Some(sound),
                None => load_sound_from_bytes(fallback).await.ok(),
            });
        }
        Self {
            music,
            levels: [0.; 7],
            playing: [false; 7],
            music_muted: false,
            music_volume: 0.32,
            last: vec![-100.; sounds.len()],
            sounds,
            muted: false,
            step: 0.,
            ambient: 8.,
        }
    }

    pub(crate) fn verify_assets(&self) {
        assert!(
            self.music.iter().all(Option::is_some),
            "could not load one or more music tracks"
        );
        assert!(
            self.sounds.iter().all(Option::is_some),
            "could not load one or more effects"
        );
    }

    pub(crate) fn update_music(&mut self, game: &Game, dt: f32) {
        use game::Screen::*;
        let screen = game.screen();
        let desired = match screen {
            Menu => 0,
            GameOver => 5,
            Victory => 6,
            _ if game.bosses_alive() > 0 => 4,
            _ => match game.selected_stage() {
                Some(game::stage::Stage::Campus) => 2,
                Some(game::stage::Stage::Downtown) => 3,
                _ => 1,
            },
        };
        let volume = if self.music_muted {
            0.
        } else if matches!(screen, Paused | UpgradeSelection) {
            self.music_volume * 0.28
        } else {
            self.music_volume
        };
        for (id, sound) in self.music.iter().enumerate() {
            let Some(sound) = sound else {
                continue;
            };
            if id == desired && !self.playing[id] && volume > 0. {
                play_sound(
                    sound,
                    PlaySoundParams {
                        looped: true,
                        volume: 0.,
                    },
                );
                self.playing[id] = true;
            }
            if !self.playing[id] {
                continue;
            }
            let previous = self.levels[id];
            let target = if id == desired { volume } else { 0. };
            self.levels[id] += (target - previous).clamp(-dt * 0.9, dt * 0.9);
            if previous != self.levels[id] {
                set_sound_volume(sound, self.levels[id]);
            }
            if id != desired && self.levels[id] <= 0. {
                stop_sound(sound);
                self.playing[id] = false;
            }
        }
    }
    pub(crate) fn play(&mut self, id: usize, volume: f32) {
        if self.muted || id >= self.sounds.len() {
            return;
        }
        let now = get_time();
        if now - self.last[id] < 0.075 {
            return;
        }
        if let Some(sound) = &self.sounds[id] {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: false,
                    volume,
                },
            );
            self.last[id] = now;
        }
    }
    pub(crate) fn update(&mut self, old: &AudioFrame, g: &Game, dt: f32) {
        use game::Screen::*;
        let new = AudioFrame::capture(g);
        if new.screen != old.screen {
            match new.screen {
                GameOver => self.play(29, 0.65),
                Victory => self.play(30, 0.6),
                UpgradeSelection => self.play(23, 0.42),
                Menu | Paused => self.play(21, 0.4),
                Playing => {
                    if old.screen == UpgradeSelection && new.upgrades < old.upgrades {
                        self.play(22, 0.45);
                    } else {
                        self.play(21, 0.3);
                    }
                }
            }
        }
        if old.screen == UpgradeSelection
            && new.screen == UpgradeSelection
            && new.upgrades < old.upgrades
        {
            self.play(22, 0.45);
        }
        if old.screen == Menu
            && new.screen == Menu
            && (is_mouse_button_pressed(MouseButton::Left)
                || is_key_pressed(KeyCode::Key1)
                || is_key_pressed(KeyCode::Key2)
                || is_key_pressed(KeyCode::Key3))
        {
            self.play(21, 0.25);
        }
        if old.screen != Playing {
            return;
        }
        if new.hp < old.hp {
            self.play(18, 0.55);
        } else if new.hp > old.hp {
            self.play(20, 0.4);
        }
        if new.xp > old.xp {
            self.play(19, 0.23);
        }
        if new.level > old.level {
            self.play(23, 0.42);
        }
        if new.shots != old.shots {
            self.play(if g.ranger() { 43 } else { 16 }, 0.27);
        }
        if new.kills > old.kills {
            self.play(17, 0.22);
        }
        if new.hostile > old.hostile {
            self.play(35, 0.2);
        }
        if new.bosses > old.bosses {
            self.play(24, 0.6);
        }
        if new.bosses < old.bosses {
            self.play(28, 0.6);
        }
        if new.rage && !old.rage {
            self.play(25, 0.55);
        }
        if new.warning && !old.warning {
            self.play(26, 0.42);
        }
        if new.impact && !old.impact {
            self.play(27, 0.55);
        }
        if new.packs > old.packs {
            self.play(39, 0.45);
        }
        if new.elapsed <= old.elapsed {
            return;
        }
        for fx in g.palouse_loadout().effects() {
            if fx.age == 0. {
                let id = if fx.phase == 4 {
                    42
                } else if fx.id < 6 && fx.phase == 2 {
                    41
                } else {
                    match fx.id {
                        16 => 2,
                        17 => 10,
                        id => id,
                    }
                };
                self.play(id, if fx.id >= 8 { 0.39 } else { 0.33 });
            }
        }
        if g.companion()
            .attack_effect()
            .is_some_and(|(_, _, p)| p <= 0.001)
        {
            let id = match g.companion_kind() {
                game::CompanionKind::Fox => 31,
                game::CompanionKind::Butch => 32,
                game::CompanionKind::CrimsonHawk => 33,
                game::CompanionKind::CougarCub => 34,
                _ => 31,
            };
            self.play(id, 0.25);
        }
        self.step = (self.step - dt).max(0.);
        if g.player_pose().2 && self.step <= 0. {
            self.step = 0.32;
            self.play(36, 0.10);
        }
        self.ambient -= dt;
        if self.ambient <= 0. {
            self.ambient = macroquad::rand::gen_range(10., 25.);
            self.play(
                if macroquad::rand::gen_range(0, 2) == 0 {
                    37
                } else {
                    38
                },
                0.10,
            );
        }
    }
}
