use macroquad::prelude::{Vec2, vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyKind {
    Crawler,
    Jackrabbit,
}

impl EnemyKind {
    pub fn radius(self) -> f32 {
        match self {
            Self::Crawler => 11.0,
            Self::Jackrabbit => 7.0,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ProjectileImpact {
    Miss,
    Hit { defeated: bool },
}

#[derive(Debug)]
pub struct Health {
    current: u16,
    max: u16,
}

impl Health {
    fn new(max: u16) -> Self {
        Self { current: max, max }
    }

    fn take_damage(&mut self, amount: u16) {
        self.current = self.current.saturating_sub(amount);
    }

    pub fn fraction(&self) -> f32 {
        f32::from(self.current) / f32::from(self.max)
    }

    fn is_dead(&self) -> bool {
        self.current == 0
    }
}

pub trait Enemy: std::fmt::Debug {
    fn kind(&self) -> EnemyKind;
    fn position(&self) -> Vec2;
    fn health(&self) -> &Health;
    fn take_damage(&mut self, amount: u16);
    fn advance(&mut self, player_position: Vec2, seconds: f32);
}

#[derive(Debug)]
struct Crawler {
    position: Vec2,
    health: Health,
}

impl Crawler {
    fn new(position: Vec2) -> Self {
        Self {
            position,
            health: Health::new(3),
        }
    }
}

impl Enemy for Crawler {
    fn kind(&self) -> EnemyKind {
        EnemyKind::Crawler
    }

    fn position(&self) -> Vec2 {
        self.position
    }

    fn health(&self) -> &Health {
        &self.health
    }

    fn take_damage(&mut self, amount: u16) {
        self.health.take_damage(amount);
    }

    fn advance(&mut self, player_position: Vec2, seconds: f32) {
        chase(&mut self.position, player_position, 58.0 * seconds);
    }
}

#[derive(Debug)]
struct Jackrabbit {
    position: Vec2,
    health: Health,
}

impl Jackrabbit {
    fn new(position: Vec2) -> Self {
        Self {
            position,
            health: Health::new(2),
        }
    }
}

impl Enemy for Jackrabbit {
    fn kind(&self) -> EnemyKind {
        EnemyKind::Jackrabbit
    }

    fn position(&self) -> Vec2 {
        self.position
    }

    fn health(&self) -> &Health {
        &self.health
    }

    fn take_damage(&mut self, amount: u16) {
        self.health.take_damage(amount);
    }

    fn advance(&mut self, player_position: Vec2, seconds: f32) {
        chase(&mut self.position, player_position, 105.0 * seconds);
    }
}

fn chase(position: &mut Vec2, target: Vec2, step: f32) {
    let offset = target - *position;
    let distance = offset.length();
    if distance <= step {
        *position = target;
    } else {
        *position += offset * (step / distance);
    }
}

const SPAWNS_PER_TIER: usize = 10;
const SPAWN_INTERVALS: [f32; 4] = [1.0, 0.75, 0.5, 0.25];
const SPAWN_PADDING: f32 = 18.0;
const MAX_ENEMIES: usize = 120;

#[derive(Debug, Default)]
pub struct EnemyField {
    active: Vec<Box<dyn Enemy>>,
    spawn_clock: f32,
    spawn_count: usize,
}

impl EnemyField {
    pub fn active(&self) -> &[Box<dyn Enemy>] {
        &self.active
    }

    pub fn overlaps_circle(&self, position: Vec2, radius: f32) -> bool {
        self.active.iter().any(|enemy| {
            let reach = radius + enemy.kind().radius();
            position.distance_squared(enemy.position()) <= reach * reach
        })
    }

    /// Applies a non-piercing hit to the closest overlapping enemy at a
    /// projectile's current position. A projectile system should discard the
    /// projectile on Hit and keep it on Miss.
    pub fn hit_projectile(&mut self, position: Vec2, radius: f32, damage: u16) -> ProjectileImpact {
        let target = self
            .active
            .iter()
            .enumerate()
            .filter_map(|(index, enemy)| {
                let distance_squared = position.distance_squared(enemy.position());
                let reach = radius + enemy.kind().radius();
                (distance_squared <= reach * reach).then_some((index, distance_squared))
            })
            .min_by(|(_, a), (_, b)| a.total_cmp(b));
        match target {
            Some((index, _)) => ProjectileImpact::Hit {
                defeated: self.damage_enemy(index, damage),
            },
            None => ProjectileImpact::Miss,
        }
    }

    /// Damages the indexed enemy and removes it if its health reaches zero.
    fn damage_enemy(&mut self, index: usize, amount: u16) -> bool {
        let enemy = &mut self.active[index];
        enemy.take_damage(amount);
        if enemy.health().is_dead() {
            self.active.remove(index);
            true
        } else {
            false
        }
    }

    fn spawn_interval(&self) -> f32 {
        let tier = (self.spawn_count / SPAWNS_PER_TIER).min(SPAWN_INTERVALS.len() - 1);
        SPAWN_INTERVALS[tier]
    }

    pub fn update(&mut self, mut seconds: f32, arena_size: Vec2, player_position: Vec2) {
        // Split at spawn times so each new enemy moves only for the time it existed.
        while self.active.len() < MAX_ENEMIES {
            let until_spawn = self.spawn_interval() - self.spawn_clock;
            if seconds < until_spawn {
                self.spawn_clock += seconds;
                self.advance_all(player_position, seconds);
                return;
            }
            self.advance_all(player_position, until_spawn);
            seconds -= until_spawn;
            self.spawn_clock = 0.0;
            self.spawn(arena_size);
        }

        // Keep the normal spawn cadence once space becomes available.
        self.spawn_clock = (self.spawn_clock + seconds) % self.spawn_interval();
        self.advance_all(player_position, seconds);
    }

    fn advance_all(&mut self, player_position: Vec2, seconds: f32) {
        for enemy in &mut self.active {
            enemy.advance(player_position, seconds);
        }
    }

    fn spawn(&mut self, arena_size: Vec2) {
        let n = self.spawn_count;
        let lane = [0.50, 0.25, 0.75][(n / 4) % 3];
        let position = match n % 4 {
            0 => vec2(-SPAWN_PADDING, arena_size.y * lane),
            1 => vec2(arena_size.x * lane, -SPAWN_PADDING),
            2 => vec2(arena_size.x + SPAWN_PADDING, arena_size.y * lane),
            _ => vec2(arena_size.x * lane, arena_size.y + SPAWN_PADDING),
        };
        if n % 3 == 2 {
            self.active.push(Box::new(Jackrabbit::new(position)));
        } else {
            self.active.push(Box::new(Crawler::new(position)));
        }
        self.spawn_count += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn player_collision_handles_empty_field_and_crawler_contact() {
        let mut field = EnemyField::default();
        let radius = crate::game::PLAYER_RADIUS;
        assert!(!field.overlaps_circle(Vec2::ZERO, radius));
        field.active.push(Box::new(Crawler::new(Vec2::ZERO)));
        assert!(field.overlaps_circle(Vec2::ZERO, radius));
        assert!(field.overlaps_circle(vec2(24.0, 0.0), radius));
        assert!(!field.overlaps_circle(vec2(24.1, 0.0), radius));
    }

    #[test]
    fn player_collision_uses_each_enemy_radius_and_checks_all_enemies() {
        let mut field = EnemyField::default();
        let radius = crate::game::PLAYER_RADIUS;
        field.active.push(Box::new(Crawler::new(vec2(100.0, 0.0))));
        field.active.push(Box::new(Jackrabbit::new(Vec2::ZERO)));
        assert!(field.overlaps_circle(vec2(20.0, 0.0), radius));
        assert!(!field.overlaps_circle(vec2(20.1, 0.0), radius));
        assert!(field.overlaps_circle(vec2(100.0, 0.0), radius));
    }

    #[test]
    fn spawns_at_intervals_outside_each_edge() {
        let size = vec2(800.0, 600.0);
        let mut field = EnemyField::default();

        field.update(0.75, size, size / 2.0);
        assert!(field.active().is_empty());
        field.update(0.25, size, size / 2.0);
        assert_eq!(field.active().len(), 1);
        assert!(field.active()[0].position().x < 0.0);
        field.update(1.0, size, size / 2.0);
        assert_eq!(field.active().len(), 2);
        assert!(field.active()[1].position().y < 0.0);
        field.update(1.0, size, size / 2.0);
        assert_eq!(field.active()[2].kind(), EnemyKind::Jackrabbit);
        assert!(field.active()[2].position().x > size.x);
        field.update(1.0, size, size / 2.0);
        assert_eq!(field.active().len(), 4);
        assert!(field.active()[3].position().y > size.y);
    }

    #[test]
    fn movement_scales_with_time_and_tracks_latest_player_position() {
        let mut enemy = Crawler::new(Vec2::ZERO);
        enemy.advance(vec2(100.0, 0.0), 0.5);
        assert_eq!(enemy.position(), vec2(29.0, 0.0));
        enemy.advance(vec2(29.0, 100.0), 0.25);
        assert_eq!(enemy.position(), vec2(29.0, 14.5));
    }

    #[test]
    fn enemy_types_move_at_different_speeds_and_stop_at_target() {
        let mut enemies: Vec<Box<dyn Enemy>> = vec![
            Box::new(Crawler::new(Vec2::ZERO)),
            Box::new(Jackrabbit::new(Vec2::ZERO)),
        ];
        let target = vec2(100.0, 0.0);
        for enemy in &mut enemies {
            enemy.advance(target, 0.5);
        }
        assert!(enemies[1].position().x > enemies[0].position().x);
        for enemy in &mut enemies {
            enemy.advance(target, 2.0);
            enemy.advance(target, 0.0);
            assert_eq!(enemy.position(), target);
        }
    }

    #[test]
    fn catch_up_moves_new_enemies_only_after_their_spawn_time() {
        let size = vec2(800.0, 600.0);
        let mut field = EnemyField::default();
        field.update(1.5, size, size / 2.0);
        assert_eq!(field.active().len(), 1);
        assert_eq!(field.active()[0].position(), vec2(11.0, 300.0));
        field.update(0.5, size, size / 2.0);
        assert_eq!(field.active().len(), 2);
    }

    #[test]
    fn spawns_speed_up_in_tiers_and_reset_with_a_new_field() {
        let size = vec2(800.0, 600.0);
        let center = size / 2.0;
        let mut field = EnemyField::default();

        field.update(10.0, size, center);
        assert_eq!(field.active().len(), 10);
        field.update(0.5, size, center);
        assert_eq!(field.active().len(), 10);
        field.update(0.25, size, center);
        assert_eq!(field.active().len(), 11);

        field.update(11.75, size, center);
        assert_eq!(field.active().len(), 30);
        field.update(5.0, size, center);
        assert_eq!(field.active().len(), 50); // The interval stays at 0.25 s.

        let mut fresh = EnemyField::default();
        fresh.update(0.75, size, center);
        assert!(fresh.active().is_empty());
        fresh.update(0.25, size, center);
        assert_eq!(fresh.active().len(), 1);
    }

    #[test]
    fn caps_active_enemies_after_a_long_run() {
        let size = vec2(800.0, 600.0);
        let mut field = EnemyField::default();
        field.update(300.0, size, size / 2.0);
        assert_eq!(field.active().len(), MAX_ENEMIES);
    }

    #[test]
    fn projectile_miss_leaves_health_unchanged_and_edge_contact_hits() {
        let mut field = EnemyField::default();
        field.active.push(Box::new(Crawler::new(Vec2::ZERO)));
        assert_eq!(
            field.hit_projectile(vec2(14.0, 0.0), 2.0, 1),
            ProjectileImpact::Miss
        );
        assert_eq!(field.active()[0].health().fraction(), 1.0);
        assert_eq!(
            field.hit_projectile(vec2(13.0, 0.0), 2.0, 1),
            ProjectileImpact::Hit { defeated: false }
        );
        assert_eq!(field.active()[0].health().fraction(), 2.0 / 3.0);
    }

    #[test]
    fn one_projectile_damages_only_the_closest_enemy_and_removes_it_on_death() {
        let mut field = EnemyField::default();
        field.active.push(Box::new(Crawler::new(vec2(5.0, 0.0))));
        field.active.push(Box::new(Jackrabbit::new(Vec2::ZERO)));
        assert_eq!(
            field.hit_projectile(Vec2::ZERO, 2.0, 2),
            ProjectileImpact::Hit { defeated: true }
        );
        assert_eq!(field.active().len(), 1);
        assert_eq!(field.active()[0].kind(), EnemyKind::Crawler);
        assert_eq!(field.active()[0].health().fraction(), 1.0);
    }
}
