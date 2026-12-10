use super::{Projectile, enemy::Enemy};
use macroquad::prelude::Vec2;

#[derive(Debug)]
pub struct Weapon {
    damage: u16,
    projectile_speed: f32,
    fire_interval: f32,
    cooldown: f32,
    range: f32,
}

impl Default for Weapon {
    fn default() -> Self {
        Self {
            damage: 1,
            projectile_speed: 380.0,
            fire_interval: 0.25,
            cooldown: 0.0,
            range: 320.0,
        }
    }
}

impl Weapon {
    pub(super) fn ranger() -> Self {
        Self {
            damage: 3,
            projectile_speed: 520.,
            fire_interval: 0.60,
            cooldown: 0.,
            range: 440.,
        }
    }
    pub(super) fn upgrade_damage(&mut self) {
        self.damage = self.damage.saturating_add(1);
    }

    pub(super) fn upgrade_attack_speed(&mut self) {
        self.fire_interval = (self.fire_interval * 0.8).max(0.05);
        self.cooldown = self.cooldown.min(self.fire_interval);
    }

    pub fn tick(&mut self, dt: f32) {
        self.cooldown = (self.cooldown - dt).max(0.0);
    }

    pub fn auto_fire(&mut self, origin: Vec2, enemies: &[Box<dyn Enemy>]) -> Option<Projectile> {
        if self.cooldown > 0.0 {
            return None;
        }

        let target = self.nearest_target(origin, enemies.iter().map(|enemy| enemy.position()))?;
        // An enemy already touching the origin can be hit in any direction.
        let aim = if target == origin {
            origin + Vec2::X
        } else {
            target
        };
        self.try_fire(origin, aim)
    }

    fn nearest_target(&self, origin: Vec2, positions: impl Iterator<Item = Vec2>) -> Option<Vec2> {
        positions
            .map(|position| (position, origin.distance_squared(position)))
            .filter(|&(_, distance_squared)| distance_squared <= self.range * self.range)
            .min_by(|(_, a), (_, b)| a.total_cmp(b))
            .map(|(position, _)| position)
    }

    pub(super) fn try_fire(&mut self, origin: Vec2, target: Vec2) -> Option<Projectile> {
        if self.cooldown > 0.0 {
            return None;
        }

        let projectile = Projectile::new(origin, target, self.projectile_speed, self.damage)?;
        self.cooldown = self.fire_interval;
        Some(projectile)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damage_upgrade_stacks_and_increases_projectile_damage() {
        use crate::game::enemy::EnemyField;
        let arena = Vec2::new(800.0, 600.0);
        let mut enemies = EnemyField::default();
        enemies.update(1.5, arena, arena * 0.5);
        let origin = enemies.active()[0].position() + Vec2::new(30.0, 0.0);
        let mut weapon = Weapon::default();
        weapon.upgrade_damage();
        weapon.upgrade_damage();
        assert_eq!(weapon.damage, 3);
        let mut shot = weapon.auto_fire(origin, enemies.active()).unwrap();
        assert_eq!(shot.update(0.125, arena, &mut enemies), (false, true));
        assert!(enemies.active().is_empty());
        assert_eq!(Weapon::default().damage, 1);
    }

    #[test]
    fn attack_speed_upgrade_shortens_interval_with_a_floor() {
        let mut weapon = Weapon::default();
        assert!(weapon.try_fire(Vec2::ZERO, Vec2::X).is_some());
        weapon.upgrade_attack_speed();
        assert!((weapon.fire_interval - 0.2).abs() < 0.001);
        weapon.tick(0.19);
        assert!(weapon.try_fire(Vec2::ZERO, Vec2::X).is_none());
        weapon.tick(0.011);
        assert!(weapon.try_fire(Vec2::ZERO, Vec2::X).is_some());
        for _ in 0..100 {
            weapon.upgrade_attack_speed();
        }
        assert_eq!(weapon.fire_interval, 0.05);
        assert_eq!(Weapon::default().fire_interval, 0.25);
    }

    #[test]
    fn projectile_applies_configured_weapon_damage_and_removes_enemy_on_overkill() {
        use crate::game::enemy::EnemyField;

        let arena = Vec2::new(800.0, 600.0);
        let spawn_target = arena * 0.5;
        let mut enemies = EnemyField::default();
        enemies.update(1.5, arena, spawn_target);
        let origin = enemies.active()[0].position() + Vec2::new(30.0, 0.0);
        let mut weapon = Weapon {
            damage: 2,
            ..Weapon::default()
        };

        let mut first = weapon.auto_fire(origin, enemies.active()).unwrap();
        assert_eq!(first.update(0.125, arena, &mut enemies), (false, false));
        assert_eq!(enemies.active()[0].health().fraction(), 1.0 / 3.0);

        weapon.tick(0.25);
        let mut second = weapon.auto_fire(origin, enemies.active()).unwrap();
        assert_eq!(second.update(0.125, arena, &mut enemies), (false, true));
        assert!(enemies.active().is_empty());
    }

    #[test]
    fn chooses_nearest_enemy_in_range() {
        let weapon = Weapon::default();
        let far = Vec2::new(321.0, 0.0);
        let edge = Vec2::new(320.0, 0.0);
        let near = Vec2::new(0.0, -60.0);
        assert_eq!(weapon.nearest_target(Vec2::ZERO, [far].into_iter()), None);
        assert_eq!(
            weapon.nearest_target(Vec2::ZERO, [far, edge].into_iter()),
            Some(edge)
        );
        assert_eq!(
            weapon.nearest_target(Vec2::ZERO, [edge, far, near].into_iter()),
            Some(near)
        );
    }

    #[test]
    fn cooldown_blocks_early_shots_and_invalid_aim_does_not_spend_it() {
        let mut weapon = Weapon::default();
        assert!(weapon.try_fire(Vec2::ZERO, Vec2::ZERO).is_none());
        assert!(weapon.try_fire(Vec2::ZERO, Vec2::X).is_some());
        weapon.tick(0.125);
        assert!(weapon.try_fire(Vec2::ZERO, Vec2::X).is_none());
        weapon.tick(0.125);
        assert!(weapon.try_fire(Vec2::ZERO, Vec2::X).is_some());
    }
}

#[cfg(test)]
#[test]
fn ranger_has_distinct_starter_weapon() {
    let b = Weapon::default();
    let r = Weapon::ranger();
    assert!(
        r.damage > b.damage
            && r.projectile_speed > b.projectile_speed
            && r.range > b.range
            && r.fire_interval > b.fire_interval
    );
}
