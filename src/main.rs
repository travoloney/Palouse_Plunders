#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod game;
mod geographic_art;
mod ui;

use game::{
    FrameInput, Game, Upgrade,
    audio::{AudioFrame, GameSounds},
    map::WorldMap,
};
use macroquad::prelude::*;

#[macroquad::main("Palouse Plunders")]
async fn main() {
<<<<<<< HEAD
    ui::load_palouse_fonts();
    if let Ok(now) = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        macroquad::rand::srand(now.as_nanos() as u64);
    }
    let mut sounds = GameSounds::load().await;
    if std::env::args().any(|arg| arg == "--smoke-test") {
        release_smoke(&mut sounds).await;
        geographic_art::release();
        ui::release_palouse_fonts();
        return;
    }
=======
    next_frame().await;
    
>>>>>>> origin/main
    let mut game = Game::default();
    game.select_companion(game::CompanionKind::Fox);
    let mut world = WorldMap::new(game::stage::Stage::Fields);
    let mut scenery = world.obstacles();
    game.select_stage(world.stage());

    loop {
        let frame_start = std::time::Instant::now();
        if is_key_pressed(KeyCode::M) {
            sounds.muted = !sounds.muted;
        }
        if is_key_pressed(KeyCode::N) {
            sounds.music_muted = !sounds.music_muted;
        }
        if is_key_pressed(KeyCode::F7) {
            sounds.music_volume = (sounds.music_volume - 0.05).max(0.);
        }
        if is_key_pressed(KeyCode::F8) {
            sounds.music_volume = (sounds.music_volume + 0.05).min(0.7);
        }
        let old_audio = AudioFrame::capture(&game);
        if is_key_pressed(KeyCode::Tab) {
            game.toggle_shop();
        }
        if game.screen() == game::Screen::Menu {
            if let Some(ranger) = if is_key_pressed(KeyCode::F1) {
                Some(false)
            } else if is_key_pressed(KeyCode::F2) {
                Some(true)
            } else {
                ui::menu_character_click()
            } {
                game.select_ranger(ranger);
            }
            if let Some(kind) = if is_key_pressed(KeyCode::F) {
                Some(game::CompanionKind::Fox)
            } else if is_key_pressed(KeyCode::B) {
                Some(game::CompanionKind::Butch)
            } else {
                ui::menu_companion_click()
            } {
                game.select_companion(kind);
            }
            if let Some(minutes) = if is_key_pressed(KeyCode::Key4) {
                Some(5)
            } else if is_key_pressed(KeyCode::Key5) {
                Some(10)
            } else if is_key_pressed(KeyCode::Key6) {
                Some(15)
            } else {
                ui::menu_duration_click()
            } {
                game.select_minutes(minutes);
            }
            use game::stage::Stage;
            let selected = if is_key_pressed(KeyCode::Key1) {
                Some(Stage::Fields)
            } else if is_key_pressed(KeyCode::Key2) {
                Some(Stage::Campus)
            } else if is_key_pressed(KeyCode::Key3) {
                Some(Stage::Downtown)
            } else {
                ui::menu_stage_click()
            };
            if let Some(stage) = selected {
                world = WorldMap::new(stage);
                scenery = world.obstacles();
                game.select_stage(stage);
            }
        }
        // Continue from victory without taking the normal restart transition.
        if game.can_continue()
            && (is_key_pressed(KeyCode::C) || ui::victory_continue_clicked(&game))
        {
            game.continue_five_minutes();
            sounds.play(40, 0.45);
            sounds.update_music(&game, get_frame_time());
            ui::draw(&game, &world);
            next_frame().await;
            continue;
        }
        let input = FrameInput {
            upgrade: if is_key_pressed(KeyCode::R) {
                Some(Upgrade::Regeneration)
            } else if is_key_pressed(KeyCode::Key1) {
                Some(Upgrade::Damage)
            } else if is_key_pressed(KeyCode::Key2) {
                Some(Upgrade::AttackSpeed)
            } else if is_key_pressed(KeyCode::Key3) {
                Some(Upgrade::MovementSpeed)
            } else if is_key_pressed(KeyCode::Key4) {
                Some(Upgrade::PalouseAbility(0))
            } else if is_key_pressed(KeyCode::Key5) {
                Some(Upgrade::PalouseAbility(1))
            } else if is_key_pressed(KeyCode::Key6) {
                Some(Upgrade::PalouseAbility(2))
            } else if is_key_pressed(KeyCode::Key7) {
                Some(Upgrade::PalouseAbility(3))
            } else if is_key_pressed(KeyCode::Key8) {
                Some(Upgrade::PalouseAbility(4))
            } else if is_key_pressed(KeyCode::Key9) {
                Some(Upgrade::PalouseAbility(5))
            } else if is_key_pressed(KeyCode::Key0) {
                Some(Upgrade::PalouseAbility(6))
            } else if is_key_pressed(KeyCode::Q) {
                Some(Upgrade::PalouseAbility(7))
            } else if is_key_pressed(KeyCode::E) {
                Some(Upgrade::PalouseAbility(8))
            } else if is_key_pressed(KeyCode::Z) {
                Some(Upgrade::PalouseAbility(9))
            } else if is_key_pressed(KeyCode::X) {
                Some(Upgrade::PalouseAbility(10))
            } else if is_key_pressed(KeyCode::C) {
                Some(Upgrade::PalouseAbility(11))
            } else if is_key_pressed(KeyCode::V) {
                Some(Upgrade::PalouseAbility(12))
            } else if is_key_pressed(KeyCode::T) {
                Some(Upgrade::PalouseAbility(13))
            } else if is_key_pressed(KeyCode::Y) {
                Some(Upgrade::PalouseAbility(14))
            } else if is_key_pressed(KeyCode::U) {
                Some(Upgrade::PalouseAbility(15))
            } else if game.screen() == game::Screen::UpgradeSelection && is_key_pressed(KeyCode::F)
            {
                Some(Upgrade::PalouseAbility(16))
            } else if game.screen() == game::Screen::UpgradeSelection && is_key_pressed(KeyCode::G)
            {
                Some(Upgrade::PalouseAbility(17))
            } else if game.screen() == game::Screen::UpgradeSelection {
                ui::palouse_upgrade_click(&game)
            } else {
                None
            },
            enter: is_key_pressed(KeyCode::Enter)
                || (game.screen() == game::Screen::Menu && ui::menu_start_clicked())
                || (game.screen() == game::Screen::UpgradeSelection && ui::palouse_skip_click()),
            escape: is_key_pressed(KeyCode::Escape)
                || (game.screen() == game::Screen::GameOver && ui::death_menu_clicked(&game))
                || (game.screen() == game::Screen::Victory && ui::victory_menu_clicked()),
            movement: vec2(
                axis(KeyCode::D, KeyCode::Right) - axis(KeyCode::A, KeyCode::Left),
                axis(KeyCode::S, KeyCode::Down) - axis(KeyCode::W, KeyCode::Up),
            ),
        };
        let aim =
            if game.screen() == game::Screen::Playing && is_mouse_button_down(MouseButton::Left) {
                let view = world.follow_rect(
                    game.player_position(),
                    vec2(screen_width(), screen_height()),
                );
                let mut camera = Camera2D::from_display_rect(view);
                camera.zoom.y = camera.zoom.y.abs();
                camera.target += game.shake_offset() + ui::palouse_landing_shake(&game);
                let (x, y) = mouse_position();
                Some(camera.screen_to_world(vec2(x, y)))
            } else {
                None
            };
        game.set_manual_aim(aim);
        let was = game.screen();
        if !game.update_with_scenery(input, get_frame_time(), world.size(), &scenery) {
            break;
        }

        if matches!(
            was,
            game::Screen::Menu | game::Screen::GameOver | game::Screen::Victory
        ) && game.screen() == game::Screen::Playing
        {
            ui::palouse_new_lighting();
        }
        if game.screen() == game::Screen::GameOver {
            game.death_cinematic(get_frame_time(), &scenery);
        }
        sounds.update(&old_audio, &game, get_frame_time());
        sounds.update_music(&game, get_frame_time());
        ui::draw(&game, &world);
        set_default_camera();
        if game.screen() == game::Screen::Menu || game.screen() == game::Screen::Paused {
            draw_text(
                &format!(
                    "M: SFX {} | N: Music {} | F7/F8: music volume {}%",
                    if sounds.muted { "OFF" } else { "ON" },
                    if sounds.music_muted { "OFF" } else { "ON" },
                    (sounds.music_volume * 100.) as u32
                ),
                16.,
                screen_height() - 14.,
                16.,
                LIGHTGRAY,
            );
        }
        let cap = std::time::Duration::from_secs_f64(1.0 / 240.0);
        if let Some(left) = cap.checked_sub(frame_start.elapsed()) {
            std::thread::sleep(left);
        }
        next_frame().await;
    }
    geographic_art::release();
    ui::release_palouse_fonts();
}

fn axis(key: KeyCode, alternate: KeyCode) -> f32 {
    u8::from(is_key_down(key) || is_key_down(alternate)) as f32
}

async fn release_smoke(sounds: &mut GameSounds) {
    use game::stage::Stage;

    sounds.verify_assets();
    for (index, stage) in [Stage::Fields, Stage::Campus, Stage::Downtown]
        .into_iter()
        .enumerate()
    {
        let world = WorldMap::new(stage);
        let scenery = world.obstacles();
        let mut game = Game::default();
        game.select_stage(stage);
        game.select_minutes(5 + index as u32 * 5);
        game.select_ranger(index != 0);
        game.select_companion(game::CompanionKind::CrimsonHawk);
        for _ in 0..4 {
            sounds.update_music(&game, 1. / 60.);
            ui::draw(&game, &world);
            next_frame().await;
        }
        let start = FrameInput {
            enter: true,
            ..FrameInput::default()
        };
        assert!(game.update_with_scenery(start, 1. / 60., world.size(), &scenery));
        assert_eq!(game.screen(), game::Screen::Playing);
        assert_eq!(game.run_seconds(), 300. * (index + 1) as f32);
        // Draw from the live gameplay camera while exercising movement and spawning.
        for _ in 0..65 {
            let input = FrameInput {
                movement: Vec2::X,
                ..FrameInput::default()
            };
            assert!(game.update_with_scenery(input, 1. / 60., world.size(), &scenery));
            sounds.update_music(&game, 1. / 60.);
            ui::draw(&game, &world);
            next_frame().await;
        }
        assert!(game.elapsed() > 1.);
        assert!(!game.enemies().is_empty());
        game.toggle_shop();
        assert_eq!(game.screen(), game::Screen::UpgradeSelection);
        eprintln!("Verified {}", stage.name());
        ui::draw(&game, &world);
        next_frame().await;
    }
}
