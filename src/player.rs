use macroquad::prelude::Vec2;

#[derive(Debug)]
pub(super) struct Player {
    pub(super) position: Vec2,
    health: u16,
    speed: f32,
    damage_cooldown: f32,
    slow_left: f32,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            position: Vec2::ZERO,
            health: Self::MAX_HEALTH,
            speed: Self::SPEED,
            damage_cooldown: 0.0,
            slow_left: 0.0,
        }
    }
}

impl Player {
    const SPEED: f32 = 220.0;
    pub(super) const MAX_HEALTH: u16 = 100;
    const CONTACT_DAMAGE: u16 = 10;
    const DAMAGE_INTERVAL: f32 = 1.0;

    pub(super) fn health(&self) -> u16 {
        self.health
    }

    pub(super) fn update_contact(&mut self, touching_enemy: bool, seconds: f32) {
        self.damage_cooldown = (self.damage_cooldown - seconds).max(0.0);
        if touching_enemy && self.damage_cooldown == 0.0 && self.health > 0 {
            self.health = self.health.saturating_sub(Self::CONTACT_DAMAGE);
            self.damage_cooldown = Self::DAMAGE_INTERVAL;
        }
    }

    pub(super) fn receive_special_hit(
        &mut self,
        hit: super::enemy_attacks::EnemyHit,
        arena: Vec2,
        scenery: &[super::environment::Scenery],
    ) {
        if self.damage_cooldown > 0.0 || self.health == 0 {
            return;
        }
        self.health = self.health.saturating_sub(hit.damage);
        self.damage_cooldown = Self::DAMAGE_INTERVAL;
        self.slow_left = self.slow_left.max(hit.slow);
        let inset = (arena * 0.5).min(Vec2::splat(super::PLAYER_RADIUS));
        let target = (self.position + hit.knockback).clamp(inset, arena - inset);
        self.position = super::collision::slide(
            self.position,
            target - self.position,
            super::PLAYER_RADIUS,
            scenery,
        );
    }

    pub(super) fn heal(&mut self, amount: u16) -> u16 {
        if self.health == 0 {
            return 0;
        }
        let before = self.health;
        self.health = self.health.saturating_add(amount).min(Self::MAX_HEALTH);
        self.health - before
    }
    pub(super) fn upgrade_speed(&mut self) {
        self.speed = (self.speed * 1.1).min(320.0);
    }

    #[cfg(test)]
    pub(super) fn move_in(&mut self, direction: Vec2, seconds: f32, arena: Vec2) {
        self.move_in_with_scenery(direction, seconds, arena, &[]);
    }

    pub(super) fn move_in_with_scenery(
        &mut self,
        direction: Vec2,
        seconds: f32,
        arena: Vec2,
        scenery: &[super::environment::Scenery],
    ) {
        let slowed = seconds.max(0.0).min(self.slow_left);
        self.slow_left = (self.slow_left - seconds.max(0.0)).max(0.0);
        let step =
            direction.normalize_or_zero() * self.speed.min(320.0) * (seconds - slowed * 0.35);
        let inset = (arena * 0.5).min(Vec2::splat(super::PLAYER_RADIUS));
        let target = (self.position + step).clamp(inset, arena - inset);
        self.position = if scenery.is_empty() {
            target
        } else {
            super::collision::slide(
                self.position,
                target - self.position,
                super::PLAYER_RADIUS,
                scenery,
            )
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speed_upgrades_stack_and_default_resets_speed() {
        let mut player = Player::default();
        player.upgrade_speed();
        player.upgrade_speed();
        assert!((player.speed - 266.2).abs() < 0.001);
        player.position = Vec2::splat(100.0);
        player.move_in(Vec2::X, 1.0, Vec2::splat(1000.0));
        assert!((player.position.x - 366.2).abs() < 0.001);
        assert_eq!(Player::default().speed, 220.0);
    }

    #[test]
    fn contact_damage_respects_cooldown() {
        let mut player = Player::default();
        assert_eq!(player.health(), 100);
        player.update_contact(false, 2.0);
        assert_eq!(player.health(), 100);
        player.update_contact(true, 0.0);
        assert_eq!(player.health(), 90);
        player.update_contact(true, 0.5);
        assert_eq!(player.health(), 90);
        player.update_contact(true, 0.5);
        assert_eq!(player.health(), 80);
    }

    #[test]
    fn cooldown_expires_while_away_from_enemies() {
        let mut player = Player::default();
        player.update_contact(true, 0.0);
        player.update_contact(false, 1.0);
        assert_eq!(player.health(), 90);
        player.update_contact(true, 0.0);
        assert_eq!(player.health(), 80);
    }

    #[test]
    fn special_hit_applies_damage_slow_and_bounded_knockback() {
        let mut player = Player::default();
        player.position = Vec2::splat(50.0);
        let arena = Vec2::splat(200.0);
        let hit = super::super::enemy_attacks::EnemyHit {
            damage: 20,
            slow: 1.0,
            knockback: Vec2::new(-100.0, 0.0),
        };
        player.receive_special_hit(hit, arena, &[]);
        assert_eq!(player.health(), 80);
        assert_eq!(player.position.x, 13.0);
        player.receive_special_hit(hit, arena, &[]);
        assert_eq!(player.health(), 80);
        player.move_in(Vec2::X, 0.5, arena);
        assert!((player.position.x - 84.5).abs() < 0.001);
    }

    #[test]
    fn damage_saturates_at_zero() {
        let mut player = Player::default();
        player.health = 5;
        player.update_contact(true, 0.0);
        assert_eq!(player.health(), 0);
        player.update_contact(true, 1.0);
        assert_eq!(player.health(), 0);
    }
}

#[cfg(test)]
mod palouse_speed_cap_v014_tests {
    use super::*;
    #[test]
    fn player_speed_never_exceeds_320_from_upgrades() {
        let mut p = Player::default();
        for _ in 0..100 {
            p.upgrade_speed();
        }
        assert_eq!(p.speed, 320.0);
    }
}
