pub mod arsenal;
pub mod audio;
mod collision;
pub mod enemy;
pub mod enemy_attacks;
pub mod environment;
pub(super) mod geography;
pub mod map;
mod player;
mod projectile;
pub mod stage;
mod state;
mod weapon;

use player::Player;
use weapon::Weapon;

use enemy::{Enemy, EnemyField};
use macroquad::prelude::Vec2;

pub use projectile::Projectile;
pub use state::{FrameInput, Screen, Upgrade};

pub const PLAYER_RADIUS: f32 = 13.0;
pub const MAX_DAMAGE_UPGRADES: u8 = 3;
pub const MAX_ATTACK_SPEED_UPGRADES: u8 = 3;

/// One companion per run. None is the internal default for existing headless tests;
/// the actual game menu selects Fox by default.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum CompanionKind {
    #[default]
    None,
    Fox,
    Butch,
    CrimsonHawk,
    CougarCub,
}
impl CompanionKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Fox => "Pullman Fox",
            Self::Butch => "Butch",
            Self::CrimsonHawk => "Crimson Hawk",
            Self::CougarCub => "Cougar Cub",
        }
    }
}
#[derive(Debug, Clone, Copy)]
pub struct CompanionStats {
    pub damage: u16,
    pub cooldown: f32,
    pub radius: f32,
    pub slow: f32,
    pub slow_time: f32,
}
impl CompanionStats {
    pub fn for_level(kind: CompanionKind, level: u32) -> Self {
        let n = level.clamp(1, 15) - 1;
        match kind {
            CompanionKind::Fox => Self {
                damage: 3 + (n / 2) as u16,
                cooldown: (1.65 - n as f32 * 0.045).max(1.0),
                radius: 150.,
                slow: 1.,
                slow_time: 0.,
            },
            CompanionKind::Butch => Self {
                damage: 4 + (n / 3) as u16,
                cooldown: (3.25 - n as f32 * 0.055).max(2.4),
                radius: 75. + n as f32 * 2.5,
                slow: (0.85 - n as f32 * 0.012).max(0.65),
                slow_time: 0.9 + n as f32 * 0.035,
            },
            CompanionKind::CrimsonHawk => Self {
                damage: 5 + (n / 2) as u16,
                cooldown: (2.5 - n as f32 * 0.06).max(1.6),
                radius: 205.,
                slow: 1.,
                slow_time: 0.,
            },
            CompanionKind::CougarCub => Self {
                damage: 5 + (n / 3) as u16,
                cooldown: (3.8 - n as f32 * 0.07).max(2.6),
                radius: 88. + n as f32 * 2.,
                slow: 0.65,
                slow_time: 1.15,
            },
            CompanionKind::None => Self {
                damage: 0,
                cooldown: 1.,
                radius: 0.,
                slow: 1.,
                slow_time: 0.,
            },
        }
    }
}
#[derive(Debug)]
pub struct Companion {
    position: Vec2,
    heading: Vec2,
    stride: f32,
    moving: bool,
    cooldown: f32,
    pounce: Option<(usize, f32)>,
    effect_left: f32,
    effect_center: Vec2,
    effect_heading: Vec2,
}
impl Default for Companion {
    fn default() -> Self {
        Self {
            position: Vec2::ZERO,
            heading: Vec2::X,
            stride: 0.,
            moving: false,
            cooldown: 0.,
            pounce: None,
            effect_left: 0.,
            effect_center: Vec2::ZERO,
            effect_heading: Vec2::X,
        }
    }
}
impl Companion {
    pub fn position(&self) -> Vec2 {
        self.position
    }
    pub fn heading(&self) -> Vec2 {
        self.heading
    }
    pub fn stride(&self) -> f32 {
        self.stride
    }
    pub fn moving(&self) -> bool {
        self.moving
    }
    pub fn attack_effect(&self) -> Option<(Vec2, Vec2, f32)> {
        (self.effect_left > 0.).then_some((
            self.effect_center,
            self.effect_heading,
            (1. - self.effect_left / 0.45).clamp(0., 1.),
        ))
    }
    pub fn pounce_lift(&self) -> f32 {
        self.pounce.map_or(0., |(_, left)| {
            (std::f32::consts::PI * (left / 0.38).clamp(0., 1.))
                .sin()
                .max(0.)
        })
    }
    fn reset(&mut self, p: Vec2) {
        *self = Self {
            position: p,
            effect_center: p,
            ..Self::default()
        };
    }
    fn move_towards(
        &mut self,
        target: Vec2,
        speed: f32,
        dt: f32,
        scenery: &[environment::Scenery],
        arena: Vec2,
    ) {
        let before = self.position;
        let inset = (arena * 0.5).min(Vec2::splat(10.));
        let target = target.clamp(inset, arena - inset);
        // Small bounded steps keep fast pounces from crossing solid scenery.
        let mut left = dt.max(0.).min(0.5);
        while left > 0.00001 {
            let part = left.min(0.025);
            self.position =
                collision::chase_with_scenery(self.position, target, speed * part, 10., scenery);
            left -= part;
        }
        let travel = self.position - before;
        self.moving = travel.length_squared() > 0.0001;
        if self.moving {
            self.heading = travel.normalize_or_zero();
            self.stride = (self.stride + travel.length() * 0.18) % std::f32::consts::TAU;
        }
    }
    fn impact(&mut self) {
        self.effect_center = self.position;
        self.effect_heading = self.heading;
        self.effect_left = 0.45;
    }
    fn tick(
        &mut self,
        kind: CompanionKind,
        level: u32,
        dt: f32,
        player: Vec2,
        arena: Vec2,
        enemies: &mut EnemyField,
        scenery: &[environment::Scenery],
    ) -> u32 {
        if kind == CompanionKind::None {
            return 0;
        }
        let dt = dt.max(0.);
        self.cooldown = (self.cooldown - dt).max(0.);
        self.effect_left = (self.effect_left - dt).max(0.);
        let stats = CompanionStats::for_level(kind, level);
        // Keep the companion within a useful distance of the player; never teleport through walls.
        if self.position.distance(player) > 210. {
            self.pounce = None;
        }
        if let Some((id, left)) = self.pounce {
            let target = enemies
                .active()
                .iter()
                .find(|e| e.identity() == id)
                .map(|e| (e.position(), e.kind().radius()));
            if let Some((p, radius)) = target {
                self.move_towards(p, 540., dt, scenery, arena);
                if self.position.distance(p) <= radius + 15.
                    && !collision::blocked_segment(self.position, p, 0., scenery)
                {
                    self.pounce = None;
                    self.cooldown = stats.cooldown;
                    self.impact();
                    return enemies.companion_strike(id, stats.damage);
                }
                if left > dt {
                    self.pounce = Some((id, left - dt));
                    return 0;
                }
            }
            self.pounce = None;
            self.cooldown = stats.cooldown;
        }
        if self.position.distance(player) > 48. {
            let direction = (player - self.position).normalize_or_zero();
            let offset = player - direction * 40.;
            let target = if collision::blocked_segment(offset, player, 10., scenery) {
                player
            } else {
                offset
            };
            self.move_towards(
                target,
                if kind == CompanionKind::Fox {
                    365.
                } else {
                    345.
                },
                dt,
                scenery,
                arena,
            );
        } else {
            self.moving = false;
        }
        if self.cooldown > 0. || self.position.distance(player) > 155. {
            return 0;
        }
        let target = enemies
            .active()
            .iter()
            .filter(|e| {
                e.position().distance(self.position) <= stats.radius + e.kind().radius()
                    && !collision::blocked_segment(self.position, e.position(), 0., scenery)
            })
            .min_by(|a, b| {
                a.position()
                    .distance_squared(self.position)
                    .total_cmp(&b.position().distance_squared(self.position))
            })
            .map(|e| (e.identity(), e.position()));
        if let Some((id, p)) = target {
            let aim = (p - self.position).normalize_or_zero();
            if aim.length_squared() > 0.1 {
                self.heading = aim;
            }
            if kind == CompanionKind::Fox {
                self.pounce = Some((id, 0.38));
            } else if kind == CompanionKind::CrimsonHawk {
                self.cooldown = stats.cooldown;
                self.effect_center = p;
                self.effect_heading = self.heading;
                self.effect_left = 0.45;
                return enemies.companion_strike(id, stats.damage);
            } else {
                self.cooldown = stats.cooldown;
                self.impact();
                return enemies.palouse_ability_area(
                    self.position,
                    stats.radius,
                    stats.damage,
                    stats.slow,
                    stats.slow_time,
                    0.,
                    false,
                    scenery,
                );
            }
        }
        0
    }
}

#[derive(Debug, Clone, Copy)]
pub struct HealthPack {
    pub position: Vec2,
    pub remaining: f32,
}
#[derive(Debug, Clone, Copy)]
pub struct HealthFeedback {
    pub amount: u16,
    pub healing: bool,
    pub remaining: f32,
}
const PACK_HEAL: u16 = 20;
const PACK_LIFETIME: f32 = 75.;
#[derive(Debug, Default)]
pub struct Game {
    ranger: bool,
    health_packs: Vec<HealthPack>,
    audio_shots: u64,
    regeneration_level: u8,
    regeneration_elapsed: f32,
    health_feedback: Option<HealthFeedback>,
    companion_choice: CompanionKind,
    companion: Companion,
    player_heading: Vec2,
    player_stride: f32,
    player_moving: bool,
    manual_aim: Option<Vec2>,

    palouse_loadout: arsenal::PalouseLoadout,

    // PALOUSE_WEAPON_SLOTS_V016
    palouse_bought_abilities: Vec<Upgrade>,

    // PALOUSE_UPGRADE_CAPS_V014
    palouse_movement_upgrades: u8,

    screen: Screen,
    death_real: f32,
    death_world: f32,
    elapsed: f32,
    enemies: EnemyField,
    defeated: u32,
    experience: u32,
    pending_upgrades: u32,
    damage_upgrades: u8,
    attack_speed_upgrades: u8,
    shake_timer: f32,
    shake_strength: f32,
    projectiles: Vec<Projectile>,
    weapon: Weapon,
    arsenal: arsenal::Arsenal,
    player: Player,
}

impl Game {
    pub fn selected_stage(&self) -> Option<stage::Stage> {
        self.enemies.stage()
    }
    pub fn ranger(&self) -> bool {
        self.ranger
    }
    pub fn select_ranger(&mut self, ranger: bool) {
        if self.screen == Screen::Menu {
            self.ranger = ranger;
        }
    }
    pub fn toggle_shop(&mut self) {
        match self.screen {
            Screen::Playing => self.screen = Screen::UpgradeSelection,
            Screen::UpgradeSelection => self.screen = Screen::Playing,
            _ => {}
        }
    }
    pub fn player_pose(&self) -> (Vec2, f32, bool) {
        (self.player_heading, self.player_stride, self.player_moving)
    }
    pub fn companion_kind(&self) -> CompanionKind {
        self.companion_choice
    }
    pub fn companion(&self) -> &Companion {
        &self.companion
    }
    pub fn companion_level(&self) -> u32 {
        self.level_progress().0.min(15)
    }
    pub fn select_companion(&mut self, kind: CompanionKind) {
        if self.screen == Screen::Menu && kind != CompanionKind::None {
            self.companion_choice = kind;
        }
    }
    pub fn run_seconds(&self) -> f32 {
        if self.screen == Screen::Menu {
            self.enemies.selected_minutes() as f32 * 60.
        } else {
            self.enemies.run_seconds() as f32
        }
    }
    pub fn can_continue(&self) -> bool {
        self.screen == Screen::Victory && self.enemies.can_extend()
    }
    pub fn continue_five_minutes(&mut self) -> bool {
        if !self.can_continue() || !self.enemies.extend_five() {
            return false;
        }
        self.screen = Screen::Playing;
        true
    }
    pub fn healing_enemy(&self, id: usize) -> bool {
        self.enemies.healing_enemy(id)
    }
    pub fn regeneration_level(&self) -> u8 {
        self.regeneration_level
    }
    fn tick_regeneration(&mut self, dt: f32) {
        if self.regeneration_level == 0 || self.player.health() == 0 {
            return;
        }
        if self.player.health() >= Player::MAX_HEALTH {
            self.regeneration_elapsed = 0.;
            return;
        }
        self.regeneration_elapsed += dt.max(0.);
        let interval = match self.regeneration_level {
            1 => 8.,
            2 => 6.,
            _ => 4.,
        };
        while self.regeneration_elapsed >= interval && self.player.health() < Player::MAX_HEALTH {
            self.regeneration_elapsed -= interval;
            let healed = self.player.heal(2);
            if healed > 0 {
                self.health_feedback = Some(HealthFeedback {
                    amount: healed,
                    healing: true,
                    remaining: 0.95,
                });
            }
        }
    }
    pub fn audio_shots(&self) -> u64 {
        self.audio_shots
    }
    pub fn health_packs(&self) -> &[HealthPack] {
        &self.health_packs
    }
    pub fn health_feedback(&self) -> Option<HealthFeedback> {
        self.health_feedback
    }
    fn tick_health_packs(&mut self, dt: f32, arena: Vec2, scenery: &[environment::Scenery]) {
        let dt = dt.max(0.);
        for pack in &mut self.health_packs {
            pack.remaining -= dt;
        }
        self.health_packs.retain(|p| p.remaining > 0.);
        // Full-health players leave supplies for later; fatal damage cannot be reversed.
        if self.player.health() > 0 && self.player.health() < Player::MAX_HEALTH {
            if let Some(i) = self.health_packs.iter().position(|p| {
                p.position.distance(self.player.position) <= PLAYER_RADIUS + 14.
                    && !collision::blocked_segment(self.player.position, p.position, 0., scenery)
            }) {
                self.health_packs.swap_remove(i);
                let healed = self.player.heal(PACK_HEAL);
                if healed > 0 {
                    self.health_feedback = Some(HealthFeedback {
                        amount: healed,
                        healing: true,
                        remaining: 0.95,
                    });
                }
            }
        }
        for position in self.enemies.take_healing_drops() {
            if self.health_packs.is_empty()
                && position.cmpge(Vec2::splat(8.)).all()
                && position.cmple(arena - Vec2::splat(8.)).all()
                && !collision::blocked_segment(position, position, 8., scenery)
            {
                self.health_packs.push(HealthPack {
                    position,
                    remaining: PACK_LIFETIME,
                });
            }
        }
        self.enemies
            .mark_healing_enemies(dt, self.health_packs.len());
    }
    pub fn select_minutes(&mut self, minutes: u32) {
        if self.screen == Screen::Menu {
            self.enemies.set_run_minutes(minutes);
        }
    }
    pub fn set_manual_aim(&mut self, aim: Option<Vec2>) {
        self.manual_aim = aim;
    }
    pub fn pending_bosses(&self) -> usize {
        self.enemies.pending_bosses()
    }
    pub fn poofs(&self) -> &[(Vec2, f32)] {
        self.enemies.poofs()
    }

    pub fn palouse_loadout(&self) -> &arsenal::PalouseLoadout {
        &self.palouse_loadout
    }

    pub fn palouse_ability_count(&self) -> usize {
        self.palouse_bought_abilities.len()
    }
    fn palouse_is_weapon_choice(upgrade: Upgrade) -> bool {
        !matches!(
            upgrade,
            Upgrade::Damage | Upgrade::AttackSpeed | Upgrade::MovementSpeed | Upgrade::Regeneration
        )
    }
    fn weapon_uses_ranged_slot(upgrade: Upgrade) -> bool {
        match upgrade {
            Upgrade::PalouseAbility(id) => arsenal::PalouseLoadout::is_ranged(id as usize),
            Upgrade::UnlockPitchfork | Upgrade::UnlockBoomerang => true,
            _ => false,
        }
    }

    pub fn palouse_weapon_slot_available(&self, upgrade: Upgrade) -> bool {
        if !Self::palouse_is_weapon_choice(upgrade)
            || self.palouse_bought_abilities.contains(&upgrade)
        {
            return true;
        }
        let ranged = Self::weapon_uses_ranged_slot(upgrade);
        self.palouse_bought_abilities
            .iter()
            .filter(|&&owned| Self::weapon_uses_ranged_slot(owned) == ranged)
            .count()
            < if ranged { 2 } else { 1 }
    }

    pub fn palouse_movement_upgrades(&self) -> u8 {
        self.palouse_movement_upgrades
    }
    pub fn palouse_movement_capped(&self) -> bool {
        self.palouse_movement_upgrades >= 3
    }

    pub fn select_stage(&mut self, stage: stage::Stage) {
        if self.screen == Screen::Menu {
            self.enemies.set_stage(Some(stage));
        }
    }
    pub fn death_real(&self) -> f32 {
        self.death_real
    }
    pub fn visual_time(&self) -> f32 {
        self.elapsed + self.death_world
    }
    pub fn death_cinematic(&mut self, dt: f32, scenery: &[environment::Scenery]) {
        if self.screen != Screen::GameOver {
            return;
        }
        let dt = dt.clamp(0., 0.1);
        self.death_real += dt;
        let speed = if self.death_real < 2.4 { 0.18 } else { 0.38 };
        let sim = (dt * speed).min(0.05);
        self.death_world += sim;
        self.shake_timer = (self.shake_timer - sim).max(0.);
        self.enemies
            .death_background(sim, self.player.position, scenery);
    }
    pub fn screen(&self) -> Screen {
        self.screen
    }

    pub fn player_position(&self) -> Vec2 {
        self.player.position
    }

    pub fn player_touching_enemy(&self) -> bool {
        self.enemies
            .overlaps_circle(self.player.position, PLAYER_RADIUS)
    }

    pub fn player_health(&self) -> u16 {
        self.player.health()
    }

    pub fn player_max_health(&self) -> u16 {
        Player::MAX_HEALTH
    }

    pub fn elapsed(&self) -> f32 {
        self.elapsed
    }

    pub fn wave(&self) -> u32 {
        self.enemies.wave()
    }

    pub fn bosses_alive(&self) -> usize {
        self.enemies.bosses_alive()
    }

    pub fn hostile_shots(&self) -> &[enemy_attacks::HostileShot] {
        self.enemies.hostile_shots()
    }
    pub fn current_wave_alive(&self) -> usize {
        self.enemies.current_wave_alive()
    }
    pub fn enemies(&self) -> &[Box<dyn Enemy>] {
        self.enemies.active()
    }

    pub fn projectiles(&self) -> &[Projectile] {
        &self.projectiles
    }

    pub fn experience_gems(&self) -> &[enemy::ExperienceGem] {
        self.enemies.experience_gems()
    }

    pub fn experience(&self) -> u32 {
        self.experience
    }

    pub fn level_progress(&self) -> (u32, u32, u32) {
        let mut level = 1;
        let mut remaining = self.experience;
        while remaining >= level * 5 {
            remaining -= level * 5;
            level += 1;
        }
        (level, remaining, level * 5)
    }

    pub fn damage_upgrades(&self) -> u8 {
        self.damage_upgrades
    }
    pub fn attack_speed_upgrades(&self) -> u8 {
        self.attack_speed_upgrades
    }
    pub fn damage_numbers(&self) -> &[enemy::DamageNumber] {
        self.enemies.damage_numbers()
    }
    pub fn shake_offset(&self) -> Vec2 {
        if self.shake_timer <= 0.0 {
            return Vec2::ZERO;
        }
        let strength = self.shake_strength * (self.shake_timer / 0.24).clamp(0.0, 1.0);
        let t = self.shake_timer * 85.0;
        Vec2::new(t.sin(), (t * 1.37).cos()) * strength
    }
    pub fn pending_upgrades(&self) -> u32 {
        self.pending_upgrades
    }

    pub fn arsenal(&self) -> &arsenal::Arsenal {
        &self.arsenal
    }

    fn gain_experience(&mut self, collected: u32) {
        if collected == 0 {
            return;
        }
        let previous_level = self.level_progress().0;
        self.experience = self.experience.saturating_add(collected);
        let gained_levels = self.level_progress().0 - previous_level;
        if gained_levels > 0 {
            self.pending_upgrades += gained_levels;
            // Bank upgrade points; opening the shop is optional.
        }
    }

    fn choose_upgrade(&mut self, upgrade: Upgrade) {
        if self.pending_upgrades == 0 {
            return;
        }
        // Replacing the equipped melee costs one choice and starts the new weapon at level 1.
        // Its old effects and cooldown are cleared so a swap cannot grant extra attacks.
        if let Upgrade::PalouseAbility(id) = upgrade {
            if let Some(old) = self.palouse_loadout.replace_melee(id as usize) {
                self.palouse_bought_abilities
                    .retain(|u| *u != Upgrade::PalouseAbility(old as u8));
                self.palouse_bought_abilities.push(upgrade);
                self.pending_upgrades -= 1;
                if self.pending_upgrades == 0 {
                    self.screen = Screen::Playing;
                }
                return;
            }
        }
        if !self.palouse_weapon_slot_available(upgrade) {
            return;
        }
        let new_slot = Self::palouse_is_weapon_choice(upgrade)
            && !self.palouse_bought_abilities.contains(&upgrade);
        match upgrade {
            Upgrade::PalouseAbility(id) => {
                if !self.palouse_loadout.buy(id as usize) {
                    return;
                }
            }
            Upgrade::PalouseFrostPulse => {
                if !self.arsenal.palouse_upgrade_frost() {
                    return;
                }
            }
            Upgrade::Regeneration => {
                if self.regeneration_level >= 3 {
                    return;
                }
                self.regeneration_level += 1;
            }
            Upgrade::Damage => {
                if self.damage_upgrades >= MAX_DAMAGE_UPGRADES {
                    return;
                }
                self.damage_upgrades += 1;
                self.weapon.upgrade_damage();
                self.arsenal.upgrade_damage();
            }
            Upgrade::AttackSpeed => {
                if self.attack_speed_upgrades >= MAX_ATTACK_SPEED_UPGRADES {
                    return;
                }
                self.attack_speed_upgrades += 1;
                self.weapon.upgrade_attack_speed();
                // Attack speed upgrades affect the base weapon only.
            }
            Upgrade::MovementSpeed => {
                if self.palouse_movement_capped() {
                    return;
                }
                self.player.upgrade_speed();
                self.palouse_movement_upgrades += 1;
            }
            Upgrade::UnlockPitchfork => {
                if !self.arsenal.unlock(arsenal::ExtraWeapon::Pitchfork) {
                    return;
                }
            }
            Upgrade::UnlockScythe => {
                if !self.arsenal.unlock(arsenal::ExtraWeapon::Scythe) {
                    return;
                }
            }
            Upgrade::UnlockBoomerang => {
                if !self.arsenal.unlock(arsenal::ExtraWeapon::Boomerang) {
                    return;
                }
            }
        }
        if new_slot {
            self.palouse_bought_abilities.push(upgrade);
        }
        self.pending_upgrades -= 1;
        if self.pending_upgrades == 0 {
            self.screen = Screen::Playing;
        }
    }

    pub fn defeated(&self) -> u32 {
        self.defeated
    }

    /// Returns false when the player exits from the menu.
    #[cfg(test)]
    pub fn update(&mut self, input: FrameInput, delta_time: f32, arena_size: Vec2) -> bool {
        self.update_with_scenery(input, delta_time, arena_size, &[])
    }

    pub fn update_with_scenery(
        &mut self,
        input: FrameInput,
        delta_time: f32,
        arena_size: Vec2,
        scenery: &[environment::Scenery],
    ) -> bool {
        match self.screen {
            Screen::Menu | Screen::GameOver | Screen::Victory if input.enter => {
                self.elapsed = 0.0;
                self.death_real = 0.;
                self.death_world = 0.;
                let stage = self.enemies.stage();
                let minutes = self.enemies.selected_minutes();
                self.enemies = EnemyField::default();
                self.enemies.set_run_minutes(minutes);
                self.enemies.set_stage(stage);
                self.defeated = 0;
                self.experience = 0;
                self.pending_upgrades = 0;
                self.damage_upgrades = 0;
                self.attack_speed_upgrades = 0;
                self.palouse_movement_upgrades = 0;
                self.palouse_bought_abilities.clear();
                self.shake_timer = 0.0;
                self.shake_strength = 0.0;
                self.projectiles.clear();
                self.audio_shots = 0;
                self.weapon = if self.ranger {
                    Weapon::ranger()
                } else {
                    Weapon::default()
                };
                self.arsenal = arsenal::Arsenal::default();
                self.palouse_loadout = arsenal::PalouseLoadout::default();
                self.health_packs.clear();
                self.health_feedback = None;
                self.regeneration_level = 0;
                self.regeneration_elapsed = 0.;
                self.player_heading = Vec2::Y;
                self.player_stride = 0.;
                self.player_moving = false;
                self.player = Player::default();
                self.player.position =
                    stage.map_or(arena_size * 0.5, |s| s.spawn_point(arena_size));
                self.companion.reset(self.player.position);
                self.screen = Screen::Playing;
            }
            Screen::Menu if input.escape => return false,
            Screen::Playing if input.escape => self.screen = Screen::Paused,
            Screen::Playing => {
                if let Some(fx) = &mut self.health_feedback {
                    fx.remaining -= delta_time.max(0.);
                }
                if self.health_feedback.is_some_and(|fx| fx.remaining <= 0.) {
                    self.health_feedback = None;
                }
                let hp_before = self.player.health();
                self.shake_timer = (self.shake_timer - delta_time.max(0.0)).max(0.0);
                self.enemies.tick_damage_numbers(delta_time);
                let player_before = self.player.position;
                self.player
                    .move_in_with_scenery(input.movement, delta_time, arena_size, scenery);
                let travel = self.player.position - player_before;
                self.player_moving = travel.length_squared() > 0.001;
                if self.player_moving {
                    self.player_heading = travel.normalize_or_zero();
                    self.player_stride =
                        (self.player_stride + travel.length() * 0.24) % std::f32::consts::TAU;
                }
                let player_position = self.player.position;
                self.enemies
                    .update_with_scenery(delta_time, arena_size, player_position, scenery);
                self.elapsed = self.enemies.elapsed();
                self.enemies.age_experience(delta_time);
                self.projectiles.retain_mut(|shot| {
                    let (keep, defeated) =
                        shot.update_with_cover(delta_time, arena_size, &mut self.enemies, scenery);
                    self.defeated += u32::from(defeated);
                    if !keep {
                        self.enemies.add_poof(shot.position);
                    }
                    keep
                });
                self.player.update_contact(false, delta_time);
                if let Some(hit) = self.enemies.take_special_hit() {
                    self.player.receive_special_hit(hit, arena_size, scenery);
                }
                let touching_enemy = self.player_touching_enemy();
                if touching_enemy
                    && self.enemies.active().iter().any(|enemy| {
                        enemy.kind().is_boss()
                            && enemy.position().distance(self.player.position)
                                <= enemy.kind().radius() + PLAYER_RADIUS
                    })
                {
                    self.player.receive_special_hit(
                        enemy_attacks::EnemyHit {
                            damage: if self.enemies.stage().is_some() {
                                if self.enemies.active().iter().any(|e| {
                                    e.kind().is_boss()
                                        && e.health().fraction() <= 0.5
                                        && e.position().distance(self.player.position)
                                            <= e.kind().radius() + PLAYER_RADIUS
                                }) {
                                    16
                                } else {
                                    10
                                }
                            } else {
                                20
                            },
                            slow: 0.0,
                            knockback: Vec2::ZERO,
                        },
                        arena_size,
                        scenery,
                    );
                }
                let scooter_only = touching_enemy
                    && !self.enemies.active().iter().any(|enemy| {
                        enemy.kind() != enemy::EnemyKind::ScooterRider
                            && enemy.position().distance(self.player.position)
                                <= enemy.kind().radius() + PLAYER_RADIUS
                    });
                if scooter_only {
                    self.player.receive_special_hit(
                        enemy_attacks::EnemyHit {
                            damage: 6,
                            slow: 0.,
                            knockback: Vec2::ZERO,
                        },
                        arena_size,
                        scenery,
                    );
                } else {
                    self.player.update_contact(touching_enemy, 0.);
                }

                let lost = hp_before.saturating_sub(self.player.health());
                if lost > 0 {
                    self.health_feedback = Some(HealthFeedback {
                        amount: lost,
                        healing: false,
                        remaining: 0.85,
                    });
                    self.shake_timer = 0.24;
                    self.shake_strength = (3.0 + f32::from(lost) * 0.22).min(8.0);
                }
                let player_position = self.player.position;
                if self.player.health() == 0 {
                    self.death_real = 0.;
                    self.death_world = 0.;
                    self.screen = Screen::GameOver;
                    return true;
                }
                if self.enemies.victory_ready() && !self.enemies.magnet_pending() {
                    self.screen = Screen::Victory;
                    return true;
                }
                self.tick_health_packs(delta_time, arena_size, scenery);
                self.tick_regeneration(delta_time);
                self.enemies.attract_experience(player_position, delta_time);
                let collected = self
                    .enemies
                    .collect_experience(player_position, PLAYER_RADIUS);
                self.gain_experience(collected);
                if self.screen == Screen::UpgradeSelection {
                    return true;
                }
                self.weapon.tick(delta_time);
                let shot = if let Some(aim) = self.manual_aim {
                    self.weapon.try_fire(player_position, aim)
                } else {
                    self.weapon
                        .auto_fire(player_position, self.enemies.active())
                };
                if let Some(shot) = shot {
                    self.projectiles.push(shot);
                    self.audio_shots = self.audio_shots.wrapping_add(1);
                }
                self.defeated += self
                    .arsenal
                    .tick(delta_time, player_position, &mut self.enemies);
                self.defeated += self.palouse_loadout.tick(
                    delta_time,
                    player_position,
                    &mut self.enemies,
                    self.damage_upgrades,
                    scenery,
                );
                let companion_level = self.companion_level();
                self.defeated += self.companion.tick(
                    self.companion_choice,
                    companion_level,
                    delta_time,
                    player_position,
                    arena_size,
                    &mut self.enemies,
                    scenery,
                );
                if self.enemies.victory_ready() && !self.enemies.magnet_pending() {
                    self.screen = Screen::Victory;
                }
            }
            Screen::UpgradeSelection => {
                if let Some(upgrade) = input.upgrade {
                    self.choose_upgrade(upgrade);
                } else if input.enter || input.escape {
                    self.screen = Screen::Playing;
                }
            }
            Screen::Paused if input.escape => self.screen = Screen::Playing,
            Screen::Paused if input.enter => self.screen = Screen::Menu,
            Screen::GameOver | Screen::Victory if input.escape => self.screen = Screen::Menu,
            _ => {}
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tick(game: &mut Game, input: FrameInput, seconds: f32) -> bool {
        let size = Vec2::new(800.0, 600.0);
        game.update(input, seconds, size)
    }

    const ENTER: FrameInput = FrameInput {
        upgrade: None,
        enter: true,
        escape: false,
        movement: Vec2::ZERO,
    };
    const ESCAPE: FrameInput = FrameInput {
        upgrade: None,
        enter: false,
        escape: true,
        movement: Vec2::ZERO,
    };
    const NO_INPUT: FrameInput = FrameInput {
        upgrade: None,
        enter: false,
        escape: false,
        movement: Vec2::ZERO,
    };

    fn choose(game: &mut Game, upgrade: Upgrade) {
        if game.screen() == Screen::Playing {
            game.toggle_shop();
        }
        tick(
            game,
            FrameInput {
                upgrade: Some(upgrade),
                ..NO_INPUT
            },
            0.0,
        );
    }

    #[test]
    fn xp_magnet_freezes_while_paused_and_choosing_upgrades() {
        let mut game = Game::default();
        let arena = Vec2::new(800.0, 600.0);
        game.update(ENTER, 0.0, arena);
        let target = game.player_position();
        game.enemies.update(1.5, arena, target);
        let gem_position = game.enemies.active()[0].position();
        assert_eq!(
            game.enemies.hit_projectile(gem_position, 4.0, 3),
            enemy::ProjectileImpact::Hit { defeated: true }
        );
        game.player.position = gem_position + Vec2::new(45.0, 0.0);
        tick(&mut game, ESCAPE, 0.0);
        tick(&mut game, NO_INPUT, 1.0);
        assert_eq!(game.experience_gems()[0].position, gem_position);
        tick(&mut game, ESCAPE, 0.0);
        game.gain_experience(5);
        game.toggle_shop();
        tick(&mut game, NO_INPUT, 1.0);
        assert_eq!(game.experience_gems()[0].position, gem_position);
        choose(&mut game, Upgrade::Damage);
        tick(&mut game, NO_INPUT, 0.25);
        assert!(game.experience_gems().is_empty());
        assert_eq!(game.experience(), 6);
    }

    #[test]
    fn victory_requires_ten_minutes_and_defeating_all_bosses() {
        let mut game = Game::default();
        let arena = Vec2::new(800., 600.);
        game.update(ENTER, 0., arena);
        game.enemies.update(600., arena, arena * 0.5);
        for expected in [2, 1, 0] {
            assert_eq!(game.bosses_alive(), 1);
            assert_eq!(game.pending_bosses(), expected);
            game.enemies.damage_area(arena * 0.5, 100000., u16::MAX);
            game.enemies.collect_experience(arena * 0.5, 100000.);
            game.update(NO_INPUT, 0., arena);
            if expected > 0 {
                assert_eq!(game.screen(), Screen::Playing);
            }
        }
        assert_eq!(game.screen(), Screen::Victory);
        game.update(NO_INPUT, 10., arena);
        assert_eq!(game.elapsed(), 600.);
        game.update(ENTER, 0., arena);
        assert_eq!(game.screen(), Screen::Playing);
        assert_eq!(game.elapsed(), 0.);
        assert_eq!(game.bosses_alive(), 0);
    }

    #[test]
    fn repeated_offense_upgrades_are_capped_and_reset() {
        let mut game = Game::default();
        tick(&mut game, ENTER, 0.0);
        game.pending_upgrades = 30;
        game.screen = Screen::UpgradeSelection;
        for _ in 0..20 {
            choose(&mut game, Upgrade::Damage);
        }
        assert_eq!(game.damage_upgrades(), MAX_DAMAGE_UPGRADES);
        assert_eq!(game.pending_upgrades(), 30 - u32::from(MAX_DAMAGE_UPGRADES));
        for _ in 0..20 {
            choose(&mut game, Upgrade::AttackSpeed);
        }
        assert_eq!(game.attack_speed_upgrades(), MAX_ATTACK_SPEED_UPGRADES);
        assert_eq!(
            game.pending_upgrades(),
            30 - u32::from(MAX_DAMAGE_UPGRADES) - u32::from(MAX_ATTACK_SPEED_UPGRADES)
        );
        game.screen = Screen::GameOver;
        tick(&mut game, ENTER, 0.0);
        assert_eq!(game.damage_upgrades(), 0);
        assert_eq!(game.attack_speed_upgrades(), 0);
    }

    #[test]
    fn shake_starts_on_damage_and_expires_while_playing() {
        let mut game = Game::default();
        let size = Vec2::splat(80.0);
        game.update(ENTER, 0.0, size);
        game.update(NO_INPUT, 2.0, size);
        assert!(game.player_health() < 100);
        assert!(game.shake_offset().length() > 0.0);
        game.update(NO_INPUT, 0.3, size);
        assert_eq!(game.shake_offset(), Vec2::ZERO);
    }

    #[test]
    fn gem_lifetime_freezes_on_pause_and_upgrade_selection() {
        let mut game = Game::default();
        let arena = Vec2::new(800.0, 600.0);
        game.update(ENTER, 0.0, arena);
        game.enemies.update(1.0, arena, game.player_position());
        let pos = game.enemies.active()[0].position();
        assert!(matches!(
            game.enemies.hit_projectile(pos, 4.0, 100),
            enemy::ProjectileImpact::Hit { defeated: true }
        ));
        let initial = game.experience_gems()[0].remaining;
        game.update(ESCAPE, 0.0, arena);
        game.update(NO_INPUT, 60.0, arena);
        assert_eq!(game.experience_gems()[0].remaining, initial);
        game.update(ESCAPE, 0.0, arena);
        game.gain_experience(5);
        game.toggle_shop();
        game.update(NO_INPUT, 60.0, arena);
        assert_eq!(game.experience_gems()[0].remaining, initial);
    }

    #[test]
    fn weapons_unlock_once_and_reset_on_new_run() {
        let mut game = Game::default();
        tick(&mut game, ENTER, 0.0);
        game.gain_experience(5);
        choose(&mut game, Upgrade::UnlockPitchfork);
        assert!(game.arsenal().is_unlocked(arsenal::ExtraWeapon::Pitchfork));
        game.gain_experience(10);
        choose(&mut game, Upgrade::UnlockPitchfork);
        assert_eq!(game.pending_upgrades(), 1);
        choose(&mut game, Upgrade::UnlockScythe);
        assert_eq!(game.pending_upgrades(), 0);
        tick(&mut game, ESCAPE, 0.0);
        tick(&mut game, ENTER, 0.0);
        tick(&mut game, ENTER, 0.0);
        assert_eq!(game.arsenal().names(), "Slingshot");
    }

    #[test]
    fn upgrade_selection_freezes_gameplay_and_resumes_after_choice() {
        let mut game = Game::default();
        tick(&mut game, ENTER, 0.0);
        tick(&mut game, NO_INPUT, 1.5);
        game.gain_experience(5);
        assert_eq!(game.screen(), Screen::Playing);
        game.toggle_shop();
        assert_eq!(game.screen(), Screen::UpgradeSelection);
        assert_eq!(game.pending_upgrades(), 1);
        let elapsed = game.elapsed();
        let position = game.player_position();
        let enemy_position = game.enemies()[0].position();
        tick(
            &mut game,
            FrameInput {
                movement: Vec2::X,
                ..NO_INPUT
            },
            10.0,
        );
        assert_eq!(game.elapsed(), elapsed);
        assert_eq!(game.player_position(), position);
        assert_eq!(game.enemies()[0].position(), enemy_position);
        choose(&mut game, Upgrade::MovementSpeed);
        assert_eq!(game.pending_upgrades(), 0);
        assert_eq!(game.screen(), Screen::Playing);
        assert_eq!(game.elapsed(), elapsed);
        tick(
            &mut game,
            FrameInput {
                movement: Vec2::X,
                ..NO_INPUT
            },
            0.5,
        );
        assert!((game.player_position().x - position.x - 121.0).abs() < 0.001);
    }

    #[test]
    fn multiple_levels_queue_choices_and_new_run_resets_upgrades() {
        let mut game = Game::default();
        tick(&mut game, ENTER, 0.0);
        game.gain_experience(15);
        assert_eq!(game.pending_upgrades(), 2);
        choose(&mut game, Upgrade::Damage);
        assert_eq!(game.screen(), Screen::UpgradeSelection);
        assert_eq!(game.pending_upgrades(), 1);
        choose(&mut game, Upgrade::AttackSpeed);
        assert_eq!(game.screen(), Screen::Playing);
        assert_eq!(game.pending_upgrades(), 0);
        game.gain_experience(15);
        choose(&mut game, Upgrade::MovementSpeed);
        tick(&mut game, ESCAPE, 0.0);
        tick(&mut game, ENTER, 0.0);
        tick(&mut game, ENTER, 0.0);
        assert_eq!(game.level_progress(), (1, 0, 5));
        assert_eq!(game.pending_upgrades(), 0);
        let center = game.player_position();
        tick(
            &mut game,
            FrameInput {
                movement: Vec2::X,
                ..NO_INPUT
            },
            0.5,
        );
        assert!((game.player_position().x - center.x - 110.0).abs() < 0.001);
    }

    fn finish_run(game: &mut Game) {
        let arena = Vec2::new(80.0, 80.0);
        game.update(ENTER, 0.0, arena);
        for _ in 0..9 {
            game.player.update_contact(true, 1.0);
        }
        assert_eq!(game.player_health(), 10);
        game.update(NO_INPUT, 2.0, arena);
        assert_eq!(game.player_health(), 0);
        assert_eq!(game.screen(), Screen::GameOver);
    }

    #[test]
    fn fatal_contact_ends_run_and_freezes_gameplay() {
        let mut game = Game::default();
        finish_run(&mut game);
        let elapsed = game.elapsed();
        let defeated = game.defeated();
        let position = game.player_position();
        let enemies: Vec<_> = game
            .enemies()
            .iter()
            .map(|enemy| enemy.position())
            .collect();
        let shots: Vec<_> = game
            .projectiles()
            .iter()
            .map(|shot| shot.position)
            .collect();
        tick(
            &mut game,
            FrameInput {
                movement: Vec2::ONE,
                ..NO_INPUT
            },
            10.0,
        );
        assert_eq!(game.screen(), Screen::GameOver);
        assert_eq!(game.elapsed(), elapsed);
        assert_eq!(game.defeated(), defeated);
        assert_eq!(game.player_position(), position);
        assert_eq!(game.player_health(), 0);
        assert_eq!(
            game.enemies()
                .iter()
                .map(|enemy| enemy.position())
                .collect::<Vec<_>>(),
            enemies
        );
        assert_eq!(
            game.projectiles()
                .iter()
                .map(|shot| shot.position)
                .collect::<Vec<_>>(),
            shots
        );
    }

    #[test]
    fn game_over_enter_restarts_with_fresh_state() {
        let mut game = Game::default();
        finish_run(&mut game);
        game.defeated = 5;
        tick(&mut game, ENTER, 0.0);
        assert_eq!(game.screen(), Screen::Playing);
        assert_eq!(game.player_health(), game.player_max_health());
        assert_eq!(game.elapsed(), 0.0);
        assert_eq!(game.defeated(), 0);
        assert_eq!(game.player_position(), Vec2::new(400.0, 300.0));
        assert!(game.enemies().is_empty());
        assert!(game.projectiles().is_empty());
        game.player.update_contact(true, 0.0);
        assert_eq!(game.player_health(), 90);
    }

    #[test]
    fn game_over_escape_returns_to_menu() {
        let mut game = Game::default();
        finish_run(&mut game);
        assert!(tick(&mut game, ESCAPE, 0.0));
        assert_eq!(game.screen(), Screen::Menu);
        assert!(tick(&mut game, ENTER, 0.0));
        assert_eq!(game.screen(), Screen::Playing);
        assert_eq!(game.player_health(), game.player_max_health());
    }

    #[test]
    fn contact_damages_player_and_new_run_resets_health() {
        let mut game = Game::default();
        let arena = Vec2::new(80.0, 80.0);
        game.update(ENTER, 0.0, arena);
        assert_eq!(game.player_health(), game.player_max_health());
        game.update(NO_INPUT, 2.0, arena);
        assert!(game.player_touching_enemy());
        assert_eq!(game.player_health(), 90);
        game.update(ESCAPE, 0.0, arena);
        game.update(NO_INPUT, 10.0, arena);
        assert_eq!(game.player_health(), 90);
        game.update(ESCAPE, 0.0, arena);
        game.update(NO_INPUT, 0.0, arena);
        assert_eq!(game.player_health(), 90);
        game.update(ESCAPE, 0.0, arena);
        game.update(ENTER, 0.0, arena);
        game.update(ENTER, 0.0, arena);
        assert_eq!(game.player_health(), 100);
        assert!(!game.player_touching_enemy());
    }

    #[test]
    fn movement_normalizes_diagonals_and_clamps_to_arena() {
        let mut game = Game::default();
        tick(&mut game, ENTER, 0.0);
        let center = game.player_position();
        let diagonal = || FrameInput {
            movement: Vec2::ONE,
            ..NO_INPUT
        };

        tick(&mut game, diagonal(), 0.5);
        assert!((game.player_position().distance(center) - 110.0).abs() < 0.001);
        tick(&mut game, diagonal(), 4.0);
        assert_eq!(game.player_position(), Vec2::new(787.0, 587.0));

        tick(&mut game, ESCAPE, 0.0);
        tick(
            &mut game,
            FrameInput {
                movement: -Vec2::ONE,
                ..NO_INPUT
            },
            1.0,
        );
        assert_eq!(game.player_position(), Vec2::new(787.0, 587.0));
        tick(&mut game, ENTER, 0.0);
        tick(&mut game, ENTER, 0.0);
        assert_eq!(game.player_position(), center);
    }

    #[test]
    fn timer_advances_only_during_play() {
        let mut game = Game::default();
        assert_eq!(game.screen(), Screen::Menu);
        tick(&mut game, NO_INPUT, 2.0);
        assert_eq!(game.elapsed(), 0.0);

        tick(&mut game, ENTER, 3.0);
        assert_eq!(game.screen(), Screen::Playing);
        tick(&mut game, NO_INPUT, 4.0);
        assert_eq!(game.elapsed(), 4.0);

        tick(&mut game, ESCAPE, 1.0);
        tick(&mut game, NO_INPUT, 10.0);
        assert_eq!(game.screen(), Screen::Paused);
        assert_eq!(game.elapsed(), 4.0);

        tick(&mut game, ESCAPE, 10.0);
        tick(&mut game, NO_INPUT, 1.0);
        assert_eq!(game.screen(), Screen::Playing);
        assert_eq!(game.elapsed(), 5.0);
    }

    #[test]
    fn leaving_a_run_starts_a_fresh_timer_and_menu_can_exit() {
        let mut game = Game::default();
        tick(&mut game, ENTER, 0.0);
        tick(&mut game, NO_INPUT, 5.0);
        tick(&mut game, ESCAPE, 0.0);
        tick(&mut game, ENTER, 0.0);
        assert_eq!(game.screen(), Screen::Menu);

        tick(&mut game, ENTER, 0.0);
        assert_eq!(game.screen(), Screen::Playing);
        assert_eq!(game.elapsed(), 0.0);
        tick(&mut game, ESCAPE, 0.0);
        tick(&mut game, ENTER, 0.0);
        assert!(!tick(&mut game, ESCAPE, 0.0));
    }

    #[test]
    fn pausing_freezes_enemies_and_new_runs_reset_the_spawn_clock() {
        let mut game = Game::default();
        tick(&mut game, ENTER, 0.0);
        tick(&mut game, NO_INPUT, 1.5);
        assert_eq!(game.enemies().len(), 1);
        let position = game.enemies()[0].position();

        tick(&mut game, ESCAPE, 0.0);
        tick(&mut game, NO_INPUT, 30.0);
        assert_eq!(game.enemies().len(), 1);
        assert_eq!(game.enemies()[0].position(), position);

        tick(&mut game, ESCAPE, 0.0);
        tick(&mut game, NO_INPUT, 0.5);
        assert_eq!(game.enemies().len(), 2);
        assert_ne!(game.enemies()[0].position(), position);

        tick(&mut game, ESCAPE, 0.0);
        tick(&mut game, ENTER, 0.0);
        tick(&mut game, ENTER, 0.0);
        assert!(game.enemies().is_empty());
        tick(&mut game, NO_INPUT, 0.75);
        assert!(game.enemies().is_empty());
        tick(&mut game, NO_INPUT, 0.25);
        assert_eq!(game.enemies().len(), 1);
    }

    #[test]
    fn automatic_shots_defeat_an_enemy_without_input() {
        let mut game = Game::default();
        tick(&mut game, ENTER, 0.0);
        tick(&mut game, NO_INPUT, 1.0);
        assert_eq!(game.enemies().len(), 1);
        assert!(game.projectiles().is_empty()); // First enemy is still out of range.

        for _ in 0..80 {
            tick(&mut game, NO_INPUT, 0.0625);
        }
        assert!(game.defeated() > 0);
    }

    #[test]
    fn leveling_uses_increasing_thresholds_and_carries_extra_experience() {
        let mut game = Game::default();
        for (total, expected) in [
            (0, (1, 0, 5)),
            (4, (1, 4, 5)),
            (5, (2, 0, 10)),
            (12, (2, 7, 10)),
            (15, (3, 0, 15)),
            (34, (4, 4, 20)),
            (50, (5, 0, 25)),
        ] {
            game.experience = total;
            assert_eq!(game.level_progress(), expected);
        }
    }

    #[test]
    fn collecting_a_gem_can_level_up_and_restart_resets_level() {
        let mut game = Game::default();
        let arena = Vec2::new(800.0, 600.0);
        tick(&mut game, ENTER, 0.0);
        game.experience = 4;
        game.enemies.update(2.0, arena, game.player.position);
        let position = game.enemies.active()[0].position();
        assert_eq!(
            game.enemies.hit_projectile(position, 4.0, 3),
            enemy::ProjectileImpact::Hit { defeated: true }
        );
        game.player.position = position;
        tick(&mut game, NO_INPUT, 0.0);
        assert_eq!(game.experience(), 5);
        assert_eq!(game.level_progress(), (2, 0, 10));
        assert_eq!(game.screen(), Screen::Playing);
        choose(&mut game, Upgrade::Damage);
        tick(&mut game, ESCAPE, 0.0);
        tick(&mut game, ENTER, 0.0);
        tick(&mut game, ENTER, 0.0);
        assert_eq!(game.level_progress(), (1, 0, 5));
    }

    #[test]
    fn leveling_handles_maximum_total_experience() {
        let mut game = Game::default();
        game.experience = u32::MAX;
        let (level, progress, required) = game.level_progress();
        assert!(progress < required);
        assert_eq!(required, level * 5);
        assert_eq!(
            5 * u64::from(level - 1) * u64::from(level) / 2 + u64::from(progress),
            u64::from(u32::MAX)
        );
    }

    #[test]
    fn walking_over_gem_collects_once_and_restart_clears_experience() {
        let mut game = Game::default();
        let arena = Vec2::new(800.0, 600.0);
        tick(&mut game, ENTER, 0.0);
        assert_eq!(game.experience(), 0);
        game.enemies.update(2.0, arena, game.player.position);
        let position = game.enemies.active()[0].position();
        assert_eq!(
            game.enemies.hit_projectile(position, 4.0, 3),
            enemy::ProjectileImpact::Hit { defeated: true }
        );
        game.player.position = position;
        tick(&mut game, ESCAPE, 0.0);
        tick(&mut game, NO_INPUT, 1.0);
        assert_eq!(game.experience(), 0);
        assert_eq!(game.experience_gems().len(), 1);
        tick(&mut game, ESCAPE, 0.0);
        tick(&mut game, NO_INPUT, 0.0);
        assert_eq!(game.experience(), 1);
        assert!(game.experience_gems().is_empty());
        tick(&mut game, NO_INPUT, 0.0);
        assert_eq!(game.experience(), 1);
        tick(&mut game, ESCAPE, 0.0);
        tick(&mut game, ENTER, 0.0);
        tick(&mut game, ENTER, 0.0);
        assert_eq!(game.experience(), 0);
    }

    #[test]
    fn defeated_enemies_drop_gems_and_new_runs_clear_them() {
        let mut game = Game::default();
        tick(&mut game, ENTER, 0.0);
        assert!(game.experience_gems().is_empty());
        for _ in 0..96 {
            tick(&mut game, NO_INPUT, 0.0625);
        }
        assert!(game.defeated() > 0);
        assert_eq!(
            game.experience_gems().len() + game.experience() as usize,
            game.defeated() as usize
        );
        if game.pending_upgrades() > 0 {
            game.toggle_shop();
            game.toggle_shop();
        }
        let gems = game.experience_gems().to_vec();
        tick(&mut game, ESCAPE, 0.0);
        tick(&mut game, NO_INPUT, 10.0);
        assert_eq!(game.experience_gems(), gems.as_slice());
        tick(&mut game, ENTER, 0.0);
        tick(&mut game, ENTER, 0.0);
        assert!(game.experience_gems().is_empty());
    }

    #[test]
    fn pausing_freezes_shots_and_starting_over_clears_them() {
        let mut game = Game::default();
        tick(&mut game, ENTER, 0.0);
        tick(&mut game, NO_INPUT, 3.0);
        let initial = game.projectiles()[0].position;
        tick(&mut game, NO_INPUT, 0.125);
        let moved = game.projectiles()[0].position;
        assert_ne!(moved, initial);
        tick(&mut game, ESCAPE, 0.0);
        tick(&mut game, NO_INPUT, 3.0);
        assert_eq!(game.projectiles().len(), 1);
        assert_eq!(game.projectiles()[0].position, moved);
        tick(&mut game, ENTER, 0.0);
        tick(&mut game, ENTER, 0.0);
        assert!(game.projectiles().is_empty());
    }
}

#[cfg(test)]
mod palouse_upgrade_caps_v014_tests {
    use super::*;
    #[test]
    fn repeatable_general_upgrades_are_capped_at_three_and_do_not_spend_extra_choices() {
        let mut game = Game::default();
        game.pending_upgrades = 30;
        game.screen = Screen::UpgradeSelection;
        for _ in 0..10 {
            game.choose_upgrade(Upgrade::Damage);
        }
        for _ in 0..10 {
            game.choose_upgrade(Upgrade::AttackSpeed);
        }
        for _ in 0..10 {
            game.choose_upgrade(Upgrade::MovementSpeed);
        }
        assert_eq!(game.damage_upgrades(), 3);
        assert_eq!(game.attack_speed_upgrades(), 3);
        assert_eq!(game.palouse_movement_upgrades(), 3);
        assert_eq!(game.pending_upgrades(), 21);
        assert_eq!(Game::default().palouse_movement_upgrades(), 0);
    }
}

#[cfg(test)]
mod palouse_weapon_slots_v016_tests {
    use super::*;
    #[test]
    fn legacy_weapons_follow_the_same_ranged_and_melee_limits() {
        let mut game = Game {
            pending_upgrades: 20,
            screen: Screen::UpgradeSelection,
            ..Game::default()
        };
        for upgrade in [
            Upgrade::UnlockPitchfork,
            Upgrade::UnlockBoomerang,
            Upgrade::PalouseFrostPulse,
        ] {
            game.choose_upgrade(upgrade);
        }
        assert_eq!(game.palouse_ability_count(), 3);
        let before = game.pending_upgrades();
        game.choose_upgrade(Upgrade::UnlockScythe);
        game.choose_upgrade(Upgrade::PalouseAbility(16));
        assert_eq!(game.pending_upgrades(), before);
        assert!(!game.arsenal().is_unlocked(arsenal::ExtraWeapon::Scythe));
        game.choose_upgrade(Upgrade::PalouseFrostPulse);
        assert_eq!(game.arsenal().palouse_frost_level(), 2);
        assert_eq!(game.palouse_ability_count(), 3);
        game.choose_upgrade(Upgrade::MovementSpeed);
        assert_eq!(game.palouse_ability_count(), 3);
        assert_eq!(Game::default().palouse_ability_count(), 0);
    }
}

#[cfg(test)]
mod companion_tests {
    use super::*;
    const START: FrameInput = FrameInput {
        upgrade: None,
        enter: true,
        escape: false,
        movement: Vec2::ZERO,
    };
    #[test]
    fn companion_scaling_has_bounded_damage_and_cooldowns() {
        for kind in [
            CompanionKind::Fox,
            CompanionKind::Butch,
            CompanionKind::CrimsonHawk,
            CompanionKind::CougarCub,
        ] {
            let low = CompanionStats::for_level(kind, 1);
            let high = CompanionStats::for_level(kind, 15);
            let capped = CompanionStats::for_level(kind, u32::MAX);
            assert!(high.damage > low.damage && high.cooldown < low.cooldown);
            assert_eq!(high.damage, capped.damage);
            assert_eq!(high.cooldown, capped.cooldown);
        }
    }
    #[test]
    fn companion_choice_is_exclusive_and_locked_during_run() {
        let mut g = Game::default();
        g.select_companion(CompanionKind::Fox);
        g.select_companion(CompanionKind::Butch);
        let arena = Vec2::splat(800.);
        g.update(START, 0., arena);
        assert_eq!(g.companion_kind(), CompanionKind::Butch);
        assert_eq!(g.companion().position(), arena * 0.5);
        g.select_companion(CompanionKind::Fox);
        assert_eq!(g.companion_kind(), CompanionKind::Butch);
        g.gain_experience(15);
        assert_eq!(g.companion_level(), 3);
        assert_eq!(g.palouse_loadout().count(), 0);
        g.screen = Screen::GameOver;
        g.update(START, 0., arena);
        assert_eq!(g.companion_level(), 1);
        assert_eq!(g.companion_kind(), CompanionKind::Butch);
    }
    #[test]
    fn companion_does_not_advance_during_pause() {
        let mut g = Game::default();
        g.select_companion(CompanionKind::Fox);
        let arena = Vec2::splat(800.);
        g.update(START, 0., arena);
        g.companion.cooldown = 1.;
        g.screen = Screen::Paused;
        let before = g.companion.position();
        g.update(
            FrameInput {
                upgrade: None,
                enter: false,
                escape: false,
                movement: Vec2::X,
            },
            2.,
            arena,
        );
        assert_eq!(g.companion.position(), before);
        assert_eq!(g.companion.cooldown, 1.);
    }
}

#[cfg(test)]
mod palouse_v021_death_tests {
    use super::*;
    #[test]
    fn cinematic_advances_visual_time_without_changing_final_stats() {
        let mut g = Game::default();
        g.screen = Screen::GameOver;
        g.elapsed = 42.;
        g.defeated = 8;
        g.experience = 19;
        g.death_cinematic(0.1, &[]);
        assert!(g.visual_time() > 42.);
        assert!(g.visual_time() < 42.1);
        assert_eq!(g.elapsed(), 42.);
        assert_eq!(g.defeated(), 8);
        assert_eq!(g.experience(), 19);
    }
}

#[cfg(test)]
mod palouse_v023_tests {
    use super::*;
    #[test]
    fn extension_preserves_run_state_and_restarts_waves() {
        let mut g = Game::default();
        let arena = Vec2::new(800., 600.);
        g.select_minutes(5);
        g.update(
            FrameInput {
                upgrade: None,
                enter: true,
                escape: false,
                movement: Vec2::ZERO,
            },
            0.,
            arena,
        );
        g.enemies.update(300., arena, arena * 0.5);
        for _ in 0..3 {
            g.enemies.damage_area(arena * 0.5, 100000., u16::MAX);
            g.enemies.collect_experience(arena * 0.5, 100000.);
            g.enemies.update(0., arena, arena * 0.5);
        }
        assert!(g.enemies.victory_ready());
        g.screen = Screen::Victory;
        g.elapsed = 300.;
        g.experience = 75;
        g.defeated = 42;
        assert!(g.palouse_loadout.buy(10));
        g.player.update_contact(true, 0.);
        assert!(g.continue_five_minutes());
        assert_eq!(g.screen, Screen::Playing);
        assert_eq!(g.run_seconds(), 600.);
        assert_eq!(g.elapsed(), 300.);
        assert_eq!(g.experience(), 75);
        assert_eq!(g.defeated(), 42);
        assert_eq!(g.player_health(), 90);
        assert_eq!(g.palouse_loadout.level(10), 1);
        assert!(!g.continue_five_minutes());
        g.enemies.update(2., arena, arena * 0.5);
        assert!(!g.enemies.active().is_empty());
    }
    #[test]
    fn health_pickups_heal_once_and_never_overheal() {
        let mut g = Game::default();
        let arena = Vec2::splat(800.);
        g.player.position = arena * 0.5;
        g.player.update_contact(true, 0.);
        g.health_packs.push(HealthPack {
            position: g.player.position,
            remaining: 60.,
        });
        g.tick_health_packs(0., arena, &[]);
        assert_eq!(g.player_health(), 100);
        assert!(g.health_packs().is_empty());
        assert_eq!(g.health_feedback().unwrap().amount, 10);
        g.health_packs.push(HealthPack {
            position: g.player.position,
            remaining: 60.,
        });
        g.tick_health_packs(0., arena, &[]);
        assert_eq!(g.health_packs().len(), 1);
        g.tick_health_packs(61., arena, &[]);
        assert!(g.health_packs().is_empty());
    }
    #[test]
    fn regeneration_is_capped_and_uses_no_weapon_slots() {
        let mut g = Game::default();
        g.pending_upgrades = 5;
        for _ in 0..4 {
            g.choose_upgrade(Upgrade::Regeneration);
        }
        assert_eq!(g.regeneration_level(), 3);
        assert_eq!(g.pending_upgrades, 2);
        assert_eq!(g.palouse_ability_count(), 0);
        g.player.update_contact(true, 0.);
        g.tick_regeneration(4.);
        assert_eq!(g.player_health(), 92);
    }
}

#[cfg(test)]
#[test]
fn palouse_v024_shop_melee_swap_costs_one_choice() {
    let mut g = Game::default();
    g.pending_upgrades = 5;
    for id in [0, 6, 10, 9] {
        g.choose_upgrade(Upgrade::PalouseAbility(id));
    }
    assert_eq!(g.palouse_ability_count(), 3);
    assert_eq!(g.pending_upgrades, 1);
    assert_eq!(g.palouse_loadout.level(9), 1);
    assert_eq!(g.palouse_loadout.level(10), 0);
    g.choose_upgrade(Upgrade::PalouseAbility(2));
    assert_eq!(g.pending_upgrades, 1);
}

#[cfg(test)]
#[test]
fn palouse_v026_banked_shop_and_full_loadout() {
    let mut g = Game::default();
    g.screen = Screen::Playing;
    g.gain_experience(150);
    let points = g.pending_upgrades();
    assert!(points >= 6);
    assert_eq!(g.screen(), Screen::Playing);
    g.toggle_shop();
    assert_eq!(g.screen(), Screen::UpgradeSelection);
    for id in [0, 1, 8, 0, 1, 8] {
        g.choose_upgrade(Upgrade::PalouseAbility(id));
    }
    assert_eq!(g.palouse_ability_count(), 3);
    for id in [0, 1, 8] {
        assert_eq!(g.palouse_loadout.level(id), 2);
    }
    let remaining = g.pending_upgrades();
    if g.screen() == Screen::UpgradeSelection {
        g.toggle_shop();
    }
    assert_eq!(g.screen(), Screen::Playing);
    assert_eq!(g.pending_upgrades(), remaining);
}

#[cfg(test)]
#[test]
fn inspect_abilities_with_no_points_without_spending_or_losing_run() {
    let mut game = Game {
        screen: Screen::Playing,
        ..Game::default()
    };
    game.toggle_shop();
    assert_eq!(game.screen(), Screen::UpgradeSelection);
    game.choose_upgrade(Upgrade::PalouseAbility(17));
    assert_eq!(game.palouse_loadout().level(17), 0);
    game.toggle_shop();
    assert_eq!(game.screen(), Screen::Playing);
}
