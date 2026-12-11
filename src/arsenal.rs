use super::enemy::{EnemyField, ProjectileImpact};
use macroquad::prelude::Vec2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtraWeapon {
    Pitchfork,
    Scythe,
    Boomerang,
}

impl ExtraWeapon {
    fn index(self) -> usize {
        match self {
            Self::Pitchfork => 0,
            Self::Scythe => 1,
            Self::Boomerang => 2,
        }
    }
}

#[derive(Debug)]
pub struct Arsenal {
    palouse_frost_level: u8,
    palouse_frost_cd: f32,
    palouse_frost_fx: Option<(Vec2, f32, f32)>,

    unlocked: [bool; 3],
    cooldown: [f32; 3],
    damage_bonus: u16,
    interval_scale: f32,
    pitchfork: Vec<ThrownPitchfork>,
    scythe: Option<(Vec2, f32)>,
    boomerang: Option<Boomerang>,
}

impl Default for Arsenal {
    fn default() -> Self {
        Self {
            palouse_frost_level: 0,
            palouse_frost_cd: 0.0,
            palouse_frost_fx: None,

            unlocked: [false; 3],
            cooldown: [0.0; 3],
            damage_bonus: 0,
            interval_scale: 1.0,
            pitchfork: Vec::new(),
            scythe: None,
            boomerang: None,
        }
    }
}

impl Arsenal {
    pub fn palouse_frost_level(&self) -> u8 {
        self.palouse_frost_level
    }
    pub(super) fn palouse_upgrade_frost(&mut self) -> bool {
        if self.palouse_frost_level >= 3 {
            return false;
        }
        self.palouse_frost_level += 1;
        self.palouse_frost_cd = 0.0;
        true
    }
    pub fn palouse_frost_fx(&self) -> Option<(Vec2, f32, f32)> {
        self.palouse_frost_fx
    }

    const SCYTHE_FX_TIME: f32 = 0.42;
    const INTERVALS: [f32; 3] = [1.25, 0.95, 1.6];

    pub fn is_unlocked(&self, weapon: ExtraWeapon) -> bool {
        self.unlocked[weapon.index()]
    }

    pub(super) fn unlock(&mut self, weapon: ExtraWeapon) -> bool {
        let index = weapon.index();
        if self.unlocked[index] {
            return false;
        }
        self.unlocked[index] = true;
        true
    }

    pub(super) fn upgrade_damage(&mut self) {
        self.damage_bonus = self.damage_bonus.saturating_add(1);
    }

    pub(super) fn upgrade_attack_speed(&mut self) {
        self.interval_scale = (self.interval_scale * 0.8).max(0.05);
        for index in 0..3 {
            self.cooldown[index] = self.cooldown[index].min(self.interval(index));
        }
    }

    fn interval(&self, index: usize) -> f32 {
        (Self::INTERVALS[index] * self.interval_scale).max(0.05)
    }

    fn ready(&self, index: usize) -> bool {
        self.unlocked[index] && self.cooldown[index] <= 0.0
    }

    pub fn names(&self) -> String {
        let mut names = vec!["Slingshot"];
        for (weapon, name) in [
            (ExtraWeapon::Pitchfork, "Pitchfork"),
            (ExtraWeapon::Scythe, "Scythe"),
            (ExtraWeapon::Boomerang, "Boomerang"),
        ] {
            if self.is_unlocked(weapon) {
                names.push(name);
            }
        }
        if self.palouse_frost_level > 0 {
            names.push("Frost Pulse".into());
        }
        names.join(", ")
    }

    pub fn pitchfork_effects(&self) -> impl Iterator<Item = (Vec2, Vec2, f32)> + '_ {
        self.pitchfork.iter().map(|p| {
            (
                p.position - p.direction * p.distance.min(65.0).max(0.001),
                p.position,
                1.0 - p.remaining / ThrownPitchfork::LIFETIME,
            )
        })
    }

    pub fn scythe_effect(&self) -> Option<(Vec2, f32)> {
        self.scythe
            .map(|(center, left)| (center, (1.0 - left / Self::SCYTHE_FX_TIME).clamp(0.0, 1.0)))
    }

    pub fn boomerang_effect(&self) -> Option<(Vec2, Vec2, f32)> {
        self.boomerang.as_ref().map(|shot| {
            (
                shot.position,
                shot.direction,
                (Boomerang::RANGE - shot.distance_left).clamp(0.0, 42.0),
            )
        })
    }

    pub(super) fn tick(&mut self, dt: f32, origin: Vec2, enemies: &mut EnemyField) -> u32 {
        let dt = dt.max(0.0);
        let mut defeated = 0;
        self.palouse_frost_cd = (self.palouse_frost_cd - dt).max(0.0);
        self.palouse_frost_fx = self
            .palouse_frost_fx
            .and_then(|(p, r, left)| (left > dt).then_some((p, r, left - dt)));
        if self.palouse_frost_level > 0 && self.palouse_frost_cd <= 0.0 {
            let i = self.palouse_frost_level as usize - 1;
            let radius = [105.0, 125.0, 145.0][i];
            if enemies.overlaps_circle(origin, radius) {
                enemies.palouse_slow_area(
                    origin,
                    radius,
                    [0.65, 0.50, 0.40][i],
                    [1.5, 2.0, 2.5][i],
                );
                defeated += enemies.damage_area(
                    origin,
                    radius,
                    (2 + self.palouse_frost_level as u16).saturating_add(self.damage_bonus),
                );
                self.palouse_frost_fx = Some((origin, radius, 0.45));
                self.palouse_frost_cd = [3.4, 3.0, 2.6][i] * self.interval_scale;
            }
        }
        for cooldown in &mut self.cooldown {
            *cooldown = (*cooldown - dt).max(0.0);
        }
        self.pitchfork.retain_mut(|shot| {
            let (keep, kills) = shot.advance(dt, enemies);
            defeated += kills;
            keep
        });
        self.scythe = self
            .scythe
            .and_then(|(a, t)| (t > dt).then_some((a, t - dt)));
        if let Some(shot) = &mut self.boomerang {
            let (keep, kills) = shot.advance(dt, enemies);
            defeated += kills;
            if !keep {
                self.boomerang = None;
            }
        }
        if self.ready(0) && self.pitchfork.len() < 8 {
            if let Some(target) = nearest(enemies, origin, 340.0) {
                self.pitchfork.push(ThrownPitchfork::new(
                    origin,
                    target,
                    2u16.saturating_add(self.damage_bonus),
                ));
                self.cooldown[0] = self.interval(0);
            }
        }
        if self.ready(1) && enemies.overlaps_circle(origin, 90.0) {
            defeated += enemies.damage_area(
                origin,
                90.0,
                6u16.saturating_add(self.damage_bonus.saturating_mul(2)),
            );
            self.scythe = Some((origin, Self::SCYTHE_FX_TIME));
            self.cooldown[1] = self.interval(1);
        }
        if self.ready(2) && self.boomerang.is_none() {
            if let Some(target) = nearest(enemies, origin, Boomerang::RANGE) {
                self.boomerang = Some(Boomerang::new(
                    origin,
                    target,
                    1u16.saturating_add(self.damage_bonus),
                ));
                self.cooldown[2] = self.interval(2);
            }
        }
        defeated
    }
}

fn nearest(enemies: &EnemyField, origin: Vec2, range: f32) -> Option<Vec2> {
    enemies
        .active()
        .iter()
        .map(|enemy| enemy.position())
        .filter(|position| position.distance_squared(origin) <= range * range)
        .min_by(|a, b| {
            a.distance_squared(origin)
                .total_cmp(&b.distance_squared(origin))
        })
}

#[derive(Debug)]
struct ThrownPitchfork {
    position: Vec2,
    direction: Vec2,
    remaining: f32,
    distance: f32,
    damage: u16,
    hit_ids: Vec<usize>,
}
impl ThrownPitchfork {
    const LIFETIME: f32 = 2.5;
    const SPEED: f32 = 340.0;
    fn new(origin: Vec2, target: Vec2, damage: u16) -> Self {
        Self {
            position: origin,
            direction: (target - origin).try_normalize().unwrap_or(Vec2::X),
            remaining: Self::LIFETIME,
            distance: 0.0,
            damage,
            hit_ids: Vec::new(),
        }
    }
    fn advance(&mut self, dt: f32, enemies: &mut EnemyField) -> (bool, u32) {
        let time = dt.max(0.0).min(self.remaining);
        self.remaining -= time;
        let before = self.position;
        let travel = time * Self::SPEED;
        self.position += self.direction * travel;
        self.distance += travel;
        let kills =
            enemies.hit_piercing(before, self.position, 7.0, self.damage, &mut self.hit_ids);
        (self.remaining > 0.0 && self.hit_ids.len() < 3, kills)
    }
}

#[derive(Debug)]
struct Boomerang {
    origin: Vec2,
    position: Vec2,
    direction: Vec2,
    distance_left: f32,
    returning: bool,
    hit_this_leg: bool,
    damage: u16,
}

impl Boomerang {
    const RANGE: f32 = 180.0;
    const SPEED: f32 = 300.0;
    const RADIUS: f32 = 7.0;

    fn new(origin: Vec2, target: Vec2, damage: u16) -> Self {
        Self {
            origin,
            position: origin,
            direction: (target - origin).try_normalize().unwrap_or(Vec2::X),
            distance_left: Self::RANGE,
            returning: false,
            hit_this_leg: false,
            damage,
        }
    }

    fn advance(&mut self, dt: f32, enemies: &mut EnemyField) -> (bool, u32) {
        let mut travel = dt.max(0.0) * Self::SPEED;
        let mut defeated = 0;
        while travel > 0.0 {
            let step = travel.min(self.distance_left).min(4.0);
            self.position += self.direction * step;
            self.distance_left -= step;
            travel -= step;
            if !self.hit_this_leg {
                if let ProjectileImpact::Hit { defeated: killed } =
                    enemies.hit_projectile(self.position, Self::RADIUS, self.damage)
                {
                    defeated += u32::from(killed);
                    self.hit_this_leg = true;
                }
            }
            if self.distance_left <= 0.0001 {
                if self.returning {
                    self.position = self.origin;
                    return (false, defeated);
                }
                self.returning = true;
                self.direction = -self.direction;
                self.distance_left = Self::RANGE;
                self.hit_this_leg = false;
            }
        }
        (true, defeated)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weapon_effects_progress_and_expire() {
        let mut a = Arsenal::default();
        a.pitchfork
            .push(ThrownPitchfork::new(Vec2::ZERO, Vec2::X, 2));
        a.scythe = Some((Vec2::ZERO, Arsenal::SCYTHE_FX_TIME));
        assert_eq!(a.pitchfork_effects().next().unwrap().2, 0.0);
        assert_eq!(a.scythe_effect().unwrap().1, 0.0);
        a.tick(0.1, Vec2::ZERO, &mut EnemyField::default());
        assert!(a.pitchfork_effects().next().unwrap().2 > 0.0);
        assert!(a.scythe_effect().unwrap().1 > 0.0);
        a.tick(2.5, Vec2::ZERO, &mut EnemyField::default());
        assert!(a.pitchfork_effects().next().is_none());
        assert!(a.scythe_effect().is_none());
    }

    #[test]
    fn unlocks_are_unique_and_default_is_empty() {
        let mut arsenal = Arsenal::default();
        assert_eq!(arsenal.names(), "Slingshot");
        assert!(arsenal.unlock(ExtraWeapon::Pitchfork));
        assert!(!arsenal.unlock(ExtraWeapon::Pitchfork));
        assert!(arsenal.unlock(ExtraWeapon::Scythe));
        assert!(arsenal.unlock(ExtraWeapon::Boomerang));
        assert_eq!(arsenal.names(), "Slingshot, Pitchfork, Scythe, Boomerang");
    }

    #[test]
    fn pitchfork_hits_nearby_enemy_and_respects_cooldown() {
        let mut enemies = EnemyField::default();
        let arena = Vec2::new(800.0, 600.0);
        enemies.update(1.5, arena, arena * 0.5);
        let origin = enemies.active()[0].position() + Vec2::X * 30.0;
        let mut arsenal = Arsenal::default();
        arsenal.unlock(ExtraWeapon::Pitchfork);
        assert_eq!(arsenal.tick(0.0, origin, &mut enemies), 0);
        assert_eq!(enemies.active()[0].health().fraction(), 1.0);
        arsenal.tick(0.1, origin, &mut enemies);
        assert!((enemies.active()[0].health().fraction() - 1.0 / 3.0).abs() < 0.001);
        arsenal.tick(0.1, origin, &mut enemies);
        assert!((enemies.active()[0].health().fraction() - 1.0 / 3.0).abs() < 0.001);
    }

    #[test]
    fn scythe_hits_multiple_enemies_and_drops_experience() {
        let mut enemies = EnemyField::default();
        let arena = Vec2::splat(100.0);
        let center = arena * 0.5;
        enemies.update(3.0, arena, center);
        assert_eq!(enemies.active().len(), 3);
        let mut arsenal = Arsenal::default();
        arsenal.unlock(ExtraWeapon::Scythe);
        arsenal.upgrade_damage();
        assert_eq!(arsenal.tick(0.0, center, &mut enemies), 3);
        assert_eq!(enemies.experience_gems().len(), 3);
    }

    #[test]
    fn boomerang_travels_outward_then_returns_to_launch_point() {
        let mut enemies = EnemyField::default();
        let origin = Vec2::splat(100.0);
        let mut shot = Boomerang::new(origin, origin + Vec2::X, 1);
        assert_eq!(shot.advance(0.6, &mut enemies), (true, 0));
        assert!(shot.returning);
        assert!(shot.position.distance(origin + Vec2::new(180.0, 0.0)) < 0.001);
        assert_eq!(shot.advance(0.7, &mut enemies), (false, 0));
        assert_eq!(shot.position, origin);
    }

    #[test]
    fn global_upgrades_apply_to_extra_weapons() {
        let mut arsenal = Arsenal::default();
        arsenal.upgrade_damage();
        arsenal.upgrade_attack_speed();
        assert_eq!(arsenal.damage_bonus, 1);
        assert!((arsenal.interval(0) - 1.0).abs() < 0.001);
        for _ in 0..100 {
            arsenal.upgrade_attack_speed();
        }
        assert!(arsenal.interval(0) >= 0.05);
    }
}

#[cfg(test)]
mod palouse_frost_tests {
    use super::*;
    #[test]
    fn frost_has_three_levels() {
        let mut a = Arsenal::default();
        for _ in 0..3 {
            assert!(a.palouse_upgrade_frost());
        }
        assert!(!a.palouse_upgrade_frost());
        assert_eq!(a.palouse_frost_level(), 3);
    }
}

// Purchased abilities have independent cooldowns and share ranged or melee slots.
#[derive(Clone, Copy, Debug)]
pub struct PalouseAbilitySpec {
    pub name: &'static str,
    pub key: &'static str,
    pub detail: &'static str,
    pub range: f32,
    pub radius: f32,
    pub cooldown: f32,
    pub damage: u16,
}
pub const PALOUSE_ABILITIES: [PalouseAbilitySpec; 18] = [
    PalouseAbilitySpec {
        name: "Seed Mortar",
        key: "4",
        detail: "Explosive seed shell",
        range: 530.,
        radius: 100.,
        cooldown: 3.6,
        damage: 15,
    },
    PalouseAbilitySpec {
        name: "Storm Coil",
        key: "5",
        detail: "Electrical area burst",
        range: 460.,
        radius: 108.,
        cooldown: 3.3,
        damage: 13,
    },
    PalouseAbilitySpec {
        name: "Hawk Bow",
        key: "6",
        detail: "Exploding arrow volley",
        range: 620.,
        radius: 85.,
        cooldown: 2.7,
        damage: 11,
    },
    PalouseAbilitySpec {
        name: "Twin Comets",
        key: "7",
        detail: "Twin impact clusters",
        range: 550.,
        radius: 100.,
        cooldown: 4.2,
        damage: 13,
    },
    PalouseAbilitySpec {
        name: "Skyburst",
        key: "8",
        detail: "Rain of sparks",
        range: 610.,
        radius: 125.,
        cooldown: 4.8,
        damage: 19,
    },
    PalouseAbilitySpec {
        name: "Pitchfork",
        key: "9",
        detail: "Thrown spear shockwave",
        range: 490.,
        radius: 90.,
        cooldown: 2.9,
        damage: 13,
    },
    PalouseAbilitySpec {
        name: "Goo Bomb",
        key: "0",
        detail: "Sticky slowing puddle",
        range: 470.,
        radius: 150.,
        cooldown: 5.8,
        damage: 9,
    },
    PalouseAbilitySpec {
        name: "Wire Trap",
        key: "Q",
        detail: "Electric stun trap",
        range: 380.,
        radius: 125.,
        cooldown: 10.0,
        damage: 12,
    },
    PalouseAbilitySpec {
        name: "Scythe",
        key: "E",
        detail: "Wide sweeping strike",
        range: 155.,
        radius: 155.,
        cooldown: 1.15,
        damage: 8,
    },
    PalouseAbilitySpec {
        name: "Haymaker",
        key: "Z",
        detail: "Heavy ground smash",
        range: 170.,
        radius: 170.,
        cooldown: 1.9,
        damage: 15,
    },
    PalouseAbilitySpec {
        name: "Frost Bell",
        key: "X",
        detail: "Moving frost aura",
        range: 220.,
        radius: 220.,
        cooldown: 4.6,
        damage: 5,
    },
    PalouseAbilitySpec {
        name: "Cougar Claws",
        key: "C",
        detail: "Rapid close-range swipe",
        range: 140.,
        radius: 140.,
        cooldown: 0.95,
        damage: 6,
    },
    PalouseAbilitySpec {
        name: "Crimson Hammer",
        key: "V",
        detail: "Heavy radial shockwave",
        range: 185.,
        radius: 185.,
        cooldown: 2.9,
        damage: 19,
    },
    PalouseAbilitySpec {
        name: "Static Ring",
        key: "T",
        detail: "Electric pulse and slow",
        range: 190.,
        radius: 190.,
        cooldown: 3.6,
        damage: 9,
    },
    PalouseAbilitySpec {
        name: "Wheat Whirl",
        key: "Y",
        detail: "Spinning harvest slash",
        range: 170.,
        radius: 170.,
        cooldown: 1.6,
        damage: 10,
    },
    PalouseAbilitySpec {
        name: "Ember Burst",
        key: "U",
        detail: "Expanding fire ring",
        range: 200.,
        radius: 200.,
        cooldown: 3.1,
        damage: 15,
    },
    PalouseAbilitySpec {
        name: "Orchard Volley",
        key: "F",
        detail: "Three staggered impacts",
        range: 690.,
        radius: 71.,
        cooldown: 4.5,
        damage: 10,
    },
    PalouseAbilitySpec {
        name: "Frost Javelin",
        key: "G",
        detail: "Long-range slowing burst",
        range: 760.,
        radius: 65.,
        cooldown: 4.1,
        damage: 12,
    },
];
#[derive(Debug, Clone, Copy)]
pub struct PalouseAbilityFx {
    pub id: usize,
    pub from: Vec2,
    pub center: Vec2,
    pub radius: f32,
    pub age: f32,
    pub life: f32,
    pub phase: u8,
    pub level: u8,
    pub damage: u16,
}
impl PalouseAbilityFx {
    pub fn progress(&self) -> f32 {
        (self.age / self.life.max(0.001)).clamp(0., 1.)
    }
    pub fn position(&self) -> Vec2 {
        if self.phase != 0 {
            return self.center;
        }
        let t = self.progress();
        self.from.lerp(self.center, 1. - (1. - t) * (1. - t))
    }
}
#[derive(Debug, Default)]
pub struct PalouseLoadout {
    levels: [u8; PALOUSE_ABILITIES.len()],
    cooldown: [f32; PALOUSE_ABILITIES.len()],
    effects: Vec<PalouseAbilityFx>,
}
impl PalouseLoadout {
    pub fn count(&self) -> usize {
        self.levels.iter().filter(|&&n| n > 0).count()
    }
    pub fn level(&self, id: usize) -> u8 {
        self.levels.get(id).copied().unwrap_or(0)
    }
    pub fn ready_in(&self, id: usize) -> f32 {
        self.cooldown.get(id).copied().unwrap_or(0.)
    }
    pub fn is_ranged(id: usize) -> bool {
        id < 8 || (16..PALOUSE_ABILITIES.len()).contains(&id)
    }
    pub fn ranged_count(&self) -> usize {
        self.levels
            .iter()
            .enumerate()
            .filter(|&(id, &level)| level > 0 && Self::is_ranged(id))
            .count()
    }
    pub fn melee_count(&self) -> usize {
        self.count() - self.ranged_count()
    }
    pub fn can_buy(&self, id: usize) -> bool {
        id < PALOUSE_ABILITIES.len()
            && self.level(id) < 3
            && (self.level(id) > 0
                || if Self::is_ranged(id) {
                    self.ranged_count() < 2
                } else {
                    self.melee_count() < 1
                })
    }
    pub fn can_replace_melee(&self, id: usize) -> bool {
        (8..16).contains(&id) && self.level(id) == 0 && self.melee_count() == 1
    }
    pub fn can_choose(&self, id: usize) -> bool {
        self.can_buy(id) || self.can_replace_melee(id)
    }
    pub(super) fn replace_melee(&mut self, id: usize) -> Option<usize> {
        if !self.can_replace_melee(id) {
            return None;
        }
        let old = (8..16).find(|&i| self.level(i) > 0)?;
        self.levels[old] = 0;
        self.cooldown[old] = 0.;
        self.effects.retain(|fx| fx.id != old);
        self.levels[id] = 1;
        self.cooldown[id] = PALOUSE_ABILITIES[id].cooldown;
        Some(old)
    }
    pub(super) fn buy(&mut self, id: usize) -> bool {
        if !self.can_buy(id) {
            return false;
        }
        self.levels[id] += 1;
        true
    }
    pub fn effects(&self) -> &[PalouseAbilityFx] {
        &self.effects
    }
    pub fn summary(&self) -> String {
        let mut s = String::from("Slingshot");
        for (i, w) in PALOUSE_ABILITIES.iter().enumerate() {
            if self.level(i) > 0 {
                s.push_str(&format!(" / {} L{}", w.name, self.level(i)));
            }
        }
        s
    }
    fn target(
        enemies: &EnemyField,
        origin: Vec2,
        range: f32,
        radius: f32,
        scenery: &[super::environment::Scenery],
    ) -> Option<Vec2> {
        // Prefer clusters, but give priority to bosses and nearby threats. Reject targets behind cover.
        let active = enemies.active();
        active
            .iter()
            .filter_map(|e| {
                let p = e.position();
                let d = p.distance(origin);
                if d > range || super::collision::blocked_segment(origin, p, 2., scenery) {
                    return None;
                }
                let crowd = active
                    .iter()
                    .filter(|other| other.position().distance_squared(p) <= radius * radius)
                    .count() as f32;
                let score = crowd.min(10.) * 1.7
                    + if e.kind().is_boss() { 12. } else { 0. }
                    + (1. - d / range) * 3.;
                Some((p, score))
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(p, _)| p)
    }
    fn impact(
        fx: &mut PalouseAbilityFx,
        enemies: &mut EnemyField,
        scenery: &[super::environment::Scenery],
    ) -> u32 {
        fx.age = 0.;
        fx.phase = 2;
        fx.life = 0.65;
        if fx.id == 6 {
            fx.phase = 3;
            fx.life = 2.2;
        }
        if fx.id == 7 {
            fx.phase = 1;
            fx.life = 6.;
            return 0;
        }
        if fx.id == 10 {
            fx.phase = 3;
            fx.life = 2.0 + 0.15 * (fx.level - 1) as f32;
        }
        let slow = if fx.id == 6 {
            0.53 - 0.06 * (fx.level - 1) as f32
        } else if fx.id == 10 {
            0.45 - 0.075 * (fx.level - 1) as f32
        } else if fx.id == 13 || fx.id == 17 {
            0.62 - 0.06 * (fx.level - 1) as f32
        } else {
            1.
        };
        let dur = if matches!(fx.id, 6 | 10 | 13 | 17) {
            1.4 + 0.25 * (fx.level - 1) as f32
        } else {
            0.
        };
        let mut kills = enemies.palouse_ability_area(
            fx.center,
            fx.radius,
            fx.damage,
            slow,
            dur,
            0.,
            fx.id == 6,
            scenery,
        );
        // Frost is a ground-level cold aura, not a line-of-sight projectile.
        // Every enemy inside the displayed radius receives its slowdown.
        if fx.id == 10 {
            enemies.palouse_slow_area(
                fx.center,
                fx.radius,
                slow,
                1.25 + 0.20 * (fx.level - 1) as f32,
            );
        }
        if fx.id == 3 {
            // Two distinct nearby impact clusters, lower damage per secondary blast.
            let d = (fx.center - fx.from).normalize_or_zero();
            let side = macroquad::prelude::vec2(-d.y, d.x);
            kills += enemies.palouse_ability_area(
                fx.center + side * fx.radius * 0.85,
                fx.radius * 0.7,
                fx.damage / 2,
                1.,
                0.,
                0.,
                false,
                scenery,
            );
        }
        kills
    }
    pub(super) fn tick(
        &mut self,
        dt: f32,
        origin: Vec2,
        enemies: &mut EnemyField,
        damage_bonus: u8,
        scenery: &[super::environment::Scenery],
    ) -> u32 {
        let dt = dt.max(0.);
        let mut kills = 0;
        for c in &mut self.cooldown {
            *c = (*c - dt).max(0.);
        }
        for fx in &mut self.effects {
            let before = fx.position();
            fx.age += dt;
            if fx.phase == 0 {
                let after = fx.position();
                if super::collision::blocked_segment(before, after, 2., scenery) {
                    fx.center = before;
                    fx.age = fx.life;
                }
                if fx.age >= fx.life {
                    kills += Self::impact(fx, enemies, scenery);
                }
            } else if fx.phase == 1
                && fx.age < fx.life
                && enemies.active().iter().any(|e| {
                    e.position().distance(fx.center) <= fx.radius + e.kind().radius()
                        && !super::collision::blocked_segment(fx.center, e.position(), 0., scenery)
                })
            {
                fx.phase = 4;
                fx.age = 0.;
                fx.life = 1.6 + 0.2 * (fx.level - 1) as f32;
                kills += enemies.palouse_ability_area(
                    fx.center, fx.radius, fx.damage, 1., 0., fx.life, false, scenery,
                );
            } else if fx.phase == 3 && fx.age < fx.life {
                if fx.id == 10 {
                    fx.center = origin;
                }
                let slow = if fx.id == 6 {
                    0.53 - 0.06 * (fx.level - 1) as f32
                } else {
                    0.45 - 0.075 * (fx.level - 1) as f32
                };
                // A lingering field reapplies a brief slow, not repeated damage.
                if fx.id == 10 {
                    enemies.palouse_slow_area(
                        fx.center,
                        fx.radius,
                        slow,
                        1.25 + 0.20 * (fx.level - 1) as f32,
                    );
                } else {
                    enemies.palouse_ability_area(
                        fx.center, fx.radius, 0, slow, 0.85, 0., true, scenery,
                    );
                }
            }
        }
        self.effects.retain(|fx| fx.age < fx.life);
        for (id, w) in PALOUSE_ABILITIES.iter().enumerate() {
            let level = self.levels[id];
            if level == 0 || self.cooldown[id] > 0. {
                continue;
            }
            let radius = w.radius * (1. + 0.12 * (level - 1) as f32);
            let target = if Self::is_ranged(id) {
                Self::target(enemies, origin, w.range, radius, scenery)
            } else if enemies.active().iter().any(|e| {
                e.position().distance(origin) <= radius + e.kind().radius()
                    && (id == 10
                        || !super::collision::blocked_segment(origin, e.position(), 0., scenery))
            }) {
                Some(origin)
            } else {
                None
            };
            if let Some(center) = target {
                let damage = w
                    .damage
                    .saturating_add((level as u16 - 1) * 3)
                    .saturating_add(damage_bonus as u16);
                let mut fx = PalouseAbilityFx {
                    id,
                    from: origin,
                    center,
                    radius,
                    age: 0.,
                    life: (origin.distance(center) / 640.).clamp(0.35, 1.05),
                    phase: 0,
                    level,
                    damage,
                };
                if !Self::is_ranged(id) {
                    kills += Self::impact(&mut fx, enemies, scenery);
                }
                if id == 16 {
                    let direction = (center - origin).normalize_or_zero();
                    let across = macroquad::prelude::vec2(-direction.y, direction.x);
                    for sign in [-1., 1.] {
                        let follow = center + across * radius * 0.8 * sign;
                        self.effects.push(PalouseAbilityFx {
                            center: follow,
                            damage: damage / 2,
                            radius: radius * 0.75,
                            life: fx.life + if sign < 0. { 0.16 } else { 0.27 },
                            ..fx
                        });
                    }
                }
                if id == 17 {
                    fx.life *= 0.72;
                }
                self.effects.push(fx);
                self.cooldown[id] = w.cooldown; // independent of base attack speed
            }
        }
        kills
    }
}
#[cfg(test)]
mod palouse_loadout_v017_tests {
    use super::*;
    #[test]
    fn exact_catalog_and_three_slots() {
        let mut a = PalouseLoadout::default();
        assert_eq!(
            PALOUSE_ABILITIES
                .iter()
                .enumerate()
                .filter(|(id, _)| PalouseLoadout::is_ranged(*id))
                .count(),
            10
        );
        for i in [0, 6, 10] {
            assert!(a.buy(i));
        }
        assert_eq!(a.count(), 3);
        assert!(!a.buy(3));
        assert!(a.buy(10));
        assert!(a.buy(10));
        assert!(!a.buy(10));
        assert_eq!(a.count(), 3);
        assert_eq!(a.ranged_count(), 2);
        assert_eq!(a.melee_count(), 1);
        let mut b = PalouseLoadout::default();
        assert!(b.buy(8));
        assert!(!b.buy(9));
        assert!(b.buy(0));
        assert!(b.buy(1));
        assert!(!b.buy(2));
        assert!(b.buy(1));
        assert!(PALOUSE_ABILITIES[..8].iter().all(|w| w.range >= 380.));
        assert!(PALOUSE_ABILITIES[8..16].iter().all(|w| w.range <= 220.));
        assert!(PALOUSE_ABILITIES[7].cooldown > PALOUSE_ABILITIES[6].cooldown);
    }
    #[test]
    fn flight_starts_fast_and_finishes_slow() {
        let mut f = PalouseAbilityFx {
            id: 0,
            from: Vec2::ZERO,
            center: Vec2::X * 100.,
            radius: 20.,
            age: 0.25,
            life: 1.,
            phase: 0,
            level: 1,
            damage: 1,
        };
        let a = f.position().x;
        f.age = 0.5;
        let b = f.position().x;
        f.age = 0.75;
        let c = f.position().x;
        assert!(b - a > c - b);
        f.age = 1.;
        assert!((f.position().x - 100.).abs() < 0.001);
    }
}

#[cfg(test)]
#[test]
fn palouse_v024_melee_replacement_keeps_ranged_and_removes_old_effects() {
    let mut a = PalouseLoadout::default();
    for id in [0, 6, 10, 10] {
        assert!(a.buy(id));
    }
    assert!(a.can_choose(9));
    assert!(!a.can_choose(2));
    assert_eq!(a.replace_melee(9), Some(10));
    assert_eq!(a.level(10), 0);
    assert_eq!(a.level(9), 1);
    assert_eq!(a.ranged_count(), 2);
    assert_eq!(a.melee_count(), 1);
    assert!(a.ready_in(9) > 0.);
}

#[cfg(test)]
#[test]
fn palouse_v024_new_melees_share_the_same_slot() {
    let mut a = PalouseLoadout::default();
    assert!(a.buy(12));
    for id in 13..16 {
        assert!(!a.buy(id));
        assert!(a.replace_melee(id).is_some());
        assert_eq!(a.melee_count(), 1);
    }
    assert_eq!(a.level(15), 1);
}

#[cfg(test)]
#[test]
fn added_ranged_choices_share_the_existing_two_slots() {
    let mut loadout = PalouseLoadout::default();
    assert!(loadout.buy(16));
    assert!(loadout.buy(17));
    assert!(!loadout.buy(0));
    assert!(loadout.buy(8));
    assert!(loadout.buy(17));
    assert!(!loadout.can_replace_melee(17));
    assert_eq!((loadout.ranged_count(), loadout.melee_count()), (2, 1));
}
