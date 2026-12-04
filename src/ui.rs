use crate::game::{Game, PLAYER_RADIUS, Projectile, Screen, enemy::EnemyKind};
use macroquad::prelude::*;

pub fn draw(game: &Game) {
    clear_background(Color::from_rgba(28, 39, 34, 255));

    let center_y = screen_height() * 0.5;
    match game.screen() {
        Screen::Menu => {
            centered("Palouse Plunders", center_y - 10.0, 44, WHITE);
            centered(
                "Enter: Start   |   Esc: Quit",
                center_y + 30.0,
                22,
                LIGHTGRAY,
            );
        }
        Screen::Playing => {
            for enemy in game.enemies() {
                let pos = enemy.position();
                let radius = enemy.kind().radius();
                let color = match enemy.kind() {
                    EnemyKind::Crawler => ORANGE,
                    EnemyKind::Jackrabbit => PINK,
                };
                draw_circle(pos.x, pos.y, radius, color);
                let health = enemy.health().fraction();
                if health < 1.0 {
                    let x = pos.x - radius;
                    let y = pos.y - radius - 7.0;
                    let width = radius * 2.0;
                    draw_rectangle(x, y, width, 3.0, DARKGRAY);
                    draw_rectangle(x, y, width * health, 3.0, LIME);
                }
            }
            for shot in game.projectiles() {
                draw_circle(shot.position.x, shot.position.y, Projectile::RADIUS, YELLOW);
            }
            let player = game.player_position();
            let player_color = if game.player_touching_enemy() {
                RED
            } else {
                SKYBLUE
            };
            draw_circle_lines(player.x, player.y, PLAYER_RADIUS, 3.0, player_color);
            let timer = format!("Survived: {:.1}s", game.elapsed());
            draw_text(&timer, 20.0, 32.0, 24.0, WHITE);
            let count = format!(
                "Enemies: {}   Defeated: {}",
                game.enemies().len(),
                game.defeated()
            );
            draw_text(&count, 20.0, 56.0, 20.0, WHITE);
            centered(
                "WASD / Arrows: Move   |   Esc: Pause",
                screen_height() - 18.0,
                20,
                LIGHTGRAY,
            );
        }
        Screen::Paused => {
            centered("Paused", center_y - 10.0, 40, WHITE);
            let timer = format!("Survived: {:.1}s", game.elapsed());
            centered(&timer, center_y + 24.0, 22, WHITE);
            centered(
                "Esc: Resume   |   Enter: Main Menu",
                center_y + 55.0,
                20,
                LIGHTGRAY,
            );
        }
    }
}

fn centered(text: &str, y: f32, size: u16, color: Color) {
    let width = measure_text(text, None, size, 1.0).width;
    draw_text(
        text,
        (screen_width() - width) * 0.5,
        y,
        f32::from(size),
        color,
    );
}
