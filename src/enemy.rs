use macroquad::prelude::{Vec2, vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyKind {
    FratGuy,
    WsuPolice,
    Squirrel,
    Husky,
    ScooterRider,
    Police,
    BeerCan,
    Moose,
    Bear,
    Coyote,
    Raven,
    Tumbleweed,
    Scarecrow,
    WildBoar,
    RivalMascot,
    StreetPigeon,
    RunawayCart,
    MooseBoss,
    BearBoss,
    HarvestReaper,
    HuskyBoss,
    ScooterBoss,
    MascotBoss,
    PoliceBoss,
    CartBoss,
    KegKing,
}
impl EnemyKind {
    pub fn radius(self) -> f32 {
        use EnemyKind::*;
        match self {
            Squirrel => 11.0,
            Husky => 7.0,
            WsuPolice | FratGuy | ScooterRider | Police | Coyote => 14.0,
            BeerCan => 20.0,
            Moose => 23.0,
            Bear => 24.0,
            Raven | StreetPigeon => 10.0,
            Tumbleweed => 14.0,
            Scarecrow | RivalMascot => 16.0,
            WildBoar | RunawayCart => 19.0,
            _ => 30.0,
        }
    }
    pub fn is_boss(self) -> bool {
        use EnemyKind::*;
        matches!(
            self,
            MooseBoss
                | BearBoss
                | HarvestReaper
                | HuskyBoss
                | ScooterBoss
                | MascotBoss
                | PoliceBoss
                | CartBoss
                | KegKing
        )
    }
    pub fn name(self) -> &'static str {
        use EnemyKind::*;
        match self {
            Squirrel => "Squirrel",
            Husky => "Husky Mascot",
            ScooterRider => "Scooter rider",
            Police => "Police",
            FratGuy => "Frat guy",
            WsuPolice => "WSU Police",
            BeerCan => "Giant beer can",
            Moose => "Moose",
            Bear => "Bear",
            Coyote => "Coyote",
            Raven => "Raven",
            Tumbleweed => "Tumbleweed",
            Scarecrow => "Possessed scarecrow",
            WildBoar => "Wild boar",
            RivalMascot => "Rival mascot",
            StreetPigeon => "Street pigeon",
            RunawayCart => "Runaway cart",
            MooseBoss => "Stampeding Moose",
            BearBoss => "The Grizzly",
            HarvestReaper => "Corrupted Harvester",
            HuskyBoss => "Alpha Husky Mascot",
            ScooterBoss => "Scooter King",
            MascotBoss => "Rival Mascot",
            PoliceBoss => "Chief of Police",
            CartBoss => "Runaway Cart King",
            KegKing => "Keg King",
        }
    }
    fn experience_value(self) -> u32 {
        use EnemyKind::*;
        match self {
            Squirrel | StreetPigeon => 1,
            Husky | ScooterRider | Coyote | Raven | Tumbleweed => 3,
            WsuPolice | FratGuy | Police | BeerCan | Scarecrow | RivalMascot | RunawayCart => 5,
            Moose | WildBoar => 8,
            Bear => 10,
            MooseBoss | HuskyBoss | PoliceBoss => 25,
            BearBoss | ScooterBoss | CartBoss => 50,
            HarvestReaper | MascotBoss | KegKing => 100,
        }
    }
    fn stats(self) -> (u16, f32) {
        use EnemyKind::*;
        match self {
            Squirrel => (3, 58.0),
            Husky => (4, 105.0),
            ScooterRider => (6, 135.0),
            Police => (9, 75.0),
            FratGuy => (10, 165.0),
            WsuPolice => (12, 105.0),
            BeerCan => (14, 85.0),
            Moose => (22, 100.0),
            Bear => (30, 92.0),
            Coyote => (7, 122.0),
            Raven => (5, 125.0),
            Tumbleweed => (5, 110.0),
            Scarecrow => (11, 60.0),
            WildBoar => (19, 110.0),
            RivalMascot => (13, 90.0),
            StreetPigeon => (3, 92.0),
            RunawayCart => (14, 105.0),
            MooseBoss | HuskyBoss | PoliceBoss => (600, 105.0),
            BearBoss | ScooterBoss | CartBoss => (1200, 115.0),
            HarvestReaper | MascotBoss | KegKing => (2000, 120.0),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExperienceGem {
    pub position: Vec2,
    pub value: u32,
    pub remaining: f32,
}

impl ExperienceGem {
    pub const REGULAR_LIFETIME: f32 = 45.0;
    pub const BOSS_LIFETIME: f32 = 90.0;
    pub fn new(position: Vec2, value: u32) -> Self {
        let remaining = if value >= 25 {
            Self::BOSS_LIFETIME
        } else {
            Self::REGULAR_LIFETIME
        };
        Self {
            position,
            value,
            remaining,
        }
    }
    pub const RADIUS: f32 = 5.0;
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

use super::enemy_attacks::{AttackCue, Brain, EnemyHit, HostileShot};

#[derive(Debug, Clone, Copy)]
pub struct EnemyVisual {
    pub facing: f32,
    pub stride: f32,
    pub moving: bool,
    pub lift: f32,
}

impl Default for EnemyVisual {
    fn default() -> Self {
        Self {
            facing: 1.0,
            stride: 0.0,
            moving: false,
            lift: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct DamageNumber {
    pub position: Vec2,
    pub value: u16,
    pub remaining: f32,
    pub boss: bool,
}

impl DamageNumber {
    pub const DURATION: f32 = 0.65;
}

pub trait Enemy: std::fmt::Debug {
    fn palouse_stun(&mut self, _duration: f32) {}
    fn palouse_stunned(&self) -> bool {
        false
    }
    fn palouse_goo(&mut self, _duration: f32) {}
    fn palouse_gooed(&self) -> bool {
        false
    }
    fn palouse_heading(&self) -> Vec2 {
        Vec2::X
    }

    fn palouse_takeoff(&self) -> Option<(Vec2, f32)> {
        None
    }

    fn palouse_slow(&mut self, _factor: f32, _duration: f32) {}
    fn palouse_slowed(&self) -> bool {
        false
    }

    fn palouse_impact(&self) -> Option<(Vec2, f32, f32)> {
        None
    }

    fn throw_pose(&self) -> Option<(Vec2, f32, super::enemy_attacks::ShotKind)> {
        None
    }
    fn spawn_wave(&self) -> u32 {
        1
    }
    fn visual(&self) -> EnemyVisual {
        EnemyVisual::default()
    }
    fn warning_progress(&self) -> f32 {
        0.0
    }

    fn attack_cue(&self) -> Option<AttackCue> {
        None
    }
    fn combat_step(
        &mut self,
        player: Vec2,
        seconds: f32,
        scenery: &[super::environment::Scenery],
        _shots: &mut Vec<HostileShot>,
        _hit: &mut Option<EnemyHit>,
    ) {
        self.advance_with_scenery(player, seconds, scenery);
    }
    fn kind(&self) -> EnemyKind;
    fn identity(&self) -> usize {
        self.position().x.to_bits() as usize
            ^ (self.position().y.to_bits() as usize).rotate_left(13)
    }
    fn experience_value(&self) -> u32 {
        self.kind().experience_value()
    }
    fn position(&self) -> Vec2;
    fn health(&self) -> &Health;
    fn take_damage(&mut self, amount: u16);
    #[cfg(test)]
    fn advance(&mut self, player_position: Vec2, seconds: f32) {
        self.advance_with_scenery(player_position, seconds, &[]);
    }
    fn advance_with_scenery(
        &mut self,
        player_position: Vec2,
        seconds: f32,
        scenery: &[super::environment::Scenery],
    );
}

#[cfg(test)]
#[derive(Debug)]
struct Crawler {
    position: Vec2,
    health: Health,
}

#[cfg(test)]
impl Crawler {
    fn new(position: Vec2) -> Self {
        Self {
            position,
            health: Health::new(3),
        }
    }
}

#[cfg(test)]
impl Enemy for Crawler {
    fn kind(&self) -> EnemyKind {
        EnemyKind::Squirrel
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

    fn advance_with_scenery(
        &mut self,
        player_position: Vec2,
        seconds: f32,
        scenery: &[super::environment::Scenery],
    ) {
        self.position = super::collision::chase_with_scenery(
            self.position,
            player_position,
            58.0 * seconds,
            self.kind().radius(),
            scenery,
        );
    }
}

#[cfg(test)]
#[derive(Debug)]
struct Jackrabbit {
    position: Vec2,
    health: Health,
}

#[cfg(test)]
impl Jackrabbit {
    fn new(position: Vec2) -> Self {
        Self {
            position,
            health: Health::new(2),
        }
    }
}

#[cfg(test)]
impl Enemy for Jackrabbit {
    fn kind(&self) -> EnemyKind {
        EnemyKind::Husky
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

    fn advance_with_scenery(
        &mut self,
        player_position: Vec2,
        seconds: f32,
        scenery: &[super::environment::Scenery],
    ) {
        self.position = super::collision::chase_with_scenery(
            self.position,
            player_position,
            105.0 * seconds,
            self.kind().radius(),
            scenery,
        );
    }
}

#[derive(Debug)]
struct WaveEnemy {
    palouse_stun_left: f32,
    palouse_goo_left: f32,
    palouse_heading: Vec2,

    palouse_slow_factor: f32,
    palouse_slow_left: f32,

    spawn_wave: u32,
    kind: EnemyKind,
    position: Vec2,
    health: Health,
    speed: f32,
    experience_value: u32,
    brain: Brain,
    identity: usize,
    visual: EnemyVisual,
}

impl WaveEnemy {
    fn new(kind: EnemyKind, position: Vec2, health: u16, speed: f32) -> Self {
        Self {
            palouse_stun_left: 0.,
            palouse_goo_left: 0.,
            palouse_heading: Vec2::X,

            palouse_slow_factor: 1.0,
            palouse_slow_left: 0.0,

            kind,
            spawn_wave: 1,
            position,
            health: Health::new(health),
            speed,
            experience_value: kind.experience_value(),
            brain: Brain::new(kind),
            identity: 0,
            visual: EnemyVisual::default(),
        }
    }
}

impl Enemy for WaveEnemy {
    fn palouse_stun(&mut self, duration: f32) {
        if self.kind.is_boss() {
            self.palouse_slow(0.8, duration);
        } else {
            self.palouse_stun_left = self.palouse_stun_left.max(duration);
        }
    }
    fn palouse_stunned(&self) -> bool {
        self.palouse_stun_left > 0.
    }
    fn palouse_goo(&mut self, duration: f32) {
        self.palouse_goo_left = self.palouse_goo_left.max(duration);
    }
    fn palouse_gooed(&self) -> bool {
        self.palouse_goo_left > 0.
    }
    fn palouse_heading(&self) -> Vec2 {
        self.palouse_heading
    }

    fn palouse_takeoff(&self) -> Option<(Vec2, f32)> {
        self.brain.palouse_takeoff()
    }

    fn palouse_slow(&mut self, factor: f32, duration: f32) {
        let factor = if self.kind.is_boss() {
            0.20 + 0.80 * factor.clamp(0., 1.)
        } else {
            factor.clamp(0., 1.)
        };
        self.palouse_slow_factor = if self.palouse_slow_left > 0.0 {
            self.palouse_slow_factor.min(factor)
        } else {
            factor
        };
        self.palouse_slow_left = self.palouse_slow_left.max(duration);
    }
    fn palouse_slowed(&self) -> bool {
        self.palouse_slow_left > 0.0
    }

    fn palouse_impact(&self) -> Option<(Vec2, f32, f32)> {
        self.brain.palouse_impact()
    }

    fn throw_pose(&self) -> Option<(Vec2, f32, super::enemy_attacks::ShotKind)> {
        self.brain.throw_pose(self.position)
    }
    fn spawn_wave(&self) -> u32 {
        self.spawn_wave
    }
    fn identity(&self) -> usize {
        self.identity
    }
    fn visual(&self) -> EnemyVisual {
        self.visual
    }
    fn warning_progress(&self) -> f32 {
        self.brain.warning_progress()
    }

    fn attack_cue(&self) -> Option<AttackCue> {
        self.brain.cue(self.position)
    }
    fn combat_step(
        &mut self,
        player: Vec2,
        seconds: f32,
        scenery: &[super::environment::Scenery],
        shots: &mut Vec<HostileShot>,
        hit: &mut Option<EnemyHit>,
    ) {
        let before = self.position;
        let stunned = self.palouse_stun_left.min(seconds.max(0.));
        self.palouse_stun_left = (self.palouse_stun_left - seconds.max(0.)).max(0.);
        self.palouse_goo_left = (self.palouse_goo_left - seconds.max(0.)).max(0.);
        let slowed = self.palouse_slow_left.min(seconds.max(0.0));
        self.palouse_slow_left = (self.palouse_slow_left - seconds.max(0.0)).max(0.0);
        let seconds = seconds - slowed * (1.0 - self.palouse_slow_factor);
        let seconds = (seconds - stunned).max(0.);
        self.brain.step(
            self.kind,
            &mut self.position,
            self.speed,
            self.health.fraction(),
            player,
            seconds,
            scenery,
            shots,
            hit,
        );
        let travel = self.position - before;
        if travel.length_squared() > 0.0001 {
            self.palouse_heading = travel.normalize_or_zero();
        }
        self.visual.moving = travel.length_squared() > 0.0001;
        if travel.x.abs() > 0.02 {
            self.visual.facing = travel.x.signum();
        }
        self.visual.stride = (self.visual.stride + travel.length() * 0.20) % std::f32::consts::TAU;
        self.visual.lift = self.brain.jump_lift(self.kind);
    }
    fn kind(&self) -> EnemyKind {
        self.kind
    }
    fn experience_value(&self) -> u32 {
        self.experience_value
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
    fn advance_with_scenery(
        &mut self,
        player_position: Vec2,
        seconds: f32,
        scenery: &[super::environment::Scenery],
    ) {
        self.position = super::collision::chase_with_scenery(
            self.position,
            player_position,
            self.speed * seconds,
            self.kind.radius(),
            scenery,
        );
    }
}

const SPAWN_PADDING: f32 = 18.0;
const MAX_ENEMIES: usize = 120;
const WAVE_SECONDS: f64 = 60.0;
pub const RUN_SECONDS: f64 = 600.0;

fn wave_number(elapsed: f64) -> u32 {
    ((elapsed / WAVE_SECONDS).floor() as u32 + 1).min(RUN_SECONDS as u32 / 60)
}

fn spawn_interval(elapsed: f64) -> f64 {
    match wave_number(elapsed) {
        1 => 1.0,
        2 => 0.75,
        3..=5 => 0.5,
        6..=9 => 0.375,
        _ => 0.25,
    }
}

fn regular_kind(elapsed: f64, n: usize) -> EnemyKind {
    use EnemyKind::*;
    let pool: &[EnemyKind] = match wave_number(elapsed) {
        1 => &[Squirrel],
        2 => &[Squirrel, Husky],
        3 => &[Squirrel, Husky, ScooterRider],
        4 => &[Squirrel, Husky, ScooterRider, Police],
        5..=6 => &[Squirrel, Husky, ScooterRider, BeerCan, Police],
        7..=8 => &[Squirrel, Husky, ScooterRider, BeerCan, Police, Moose],
        9..=10 => &[Squirrel, Husky, ScooterRider, BeerCan, Police, Moose, Bear],
        _ => &[
            Husky,
            ScooterRider,
            Police,
            BeerCan,
            Moose,
            Bear,
            Moose,
            Bear,
        ],
    };
    pool[n % pool.len()]
}

#[derive(Debug)]
pub struct EnemyField {
    run_seconds: f64,
    extended_run: bool,
    poofs: Vec<(Vec2, f32)>,
    healing_ids: Vec<usize>,
    healing_drops: Vec<Vec2>,
    healing_cooldown: f32,
    global_magnet: bool,

    palouse_pending_bosses: std::collections::VecDeque<(Vec2, u32)>,
    palouse_requested_bosses: Vec<u32>,

    active: Vec<Box<dyn Enemy>>,
    experience_gems: Vec<ExperienceGem>,
    elapsed: f64,
    next_spawn: f64,
    spawn_count: usize,
    stage: Option<super::stage::Stage>,
    spawn_focus: Vec2,
    hostile_shots: Vec<HostileShot>,
    pending_hit: Option<EnemyHit>,
    damage_numbers: Vec<DamageNumber>,
}

impl Default for EnemyField {
    fn default() -> Self {
        Self {
            run_seconds: RUN_SECONDS,
            extended_run: false,
            poofs: Vec::new(),
            healing_ids: Vec::new(),
            healing_drops: Vec::new(),
            healing_cooldown: 12.,
            global_magnet: false,

            palouse_pending_bosses: std::collections::VecDeque::new(),
            palouse_requested_bosses: Vec::new(),

            active: Vec::new(),
            experience_gems: Vec::new(),
            elapsed: 0.0,
            next_spawn: 1.0,
            spawn_count: 0,
            stage: None,
            spawn_focus: Vec2::ZERO,
            hostile_shots: Vec::new(),
            pending_hit: None,
            damage_numbers: Vec::new(),
        }
    }
}

impl EnemyField {
    pub(super) fn run_seconds(&self) -> f64 {
        self.run_seconds
    }
    pub(super) fn set_run_minutes(&mut self, minutes: u32) {
        if matches!(minutes, 5 | 10 | 15) {
            self.run_seconds = minutes as f64 * 60.;
            self.extended_run = false;
        }
    }
    pub(super) fn selected_minutes(&self) -> u32 {
        if self.extended_run {
            5
        } else {
            (self.run_seconds / 60.) as u32
        }
    }
    pub(super) fn can_extend(&self) -> bool {
        !self.extended_run && self.run_seconds == 300. && self.victory_ready()
    }
    pub(super) fn extend_five(&mut self) -> bool {
        if !self.can_extend() {
            return false;
        }
        self.run_seconds = 600.;
        self.extended_run = true;
        self.palouse_requested_bosses.clear();
        self.next_spawn = self.elapsed + spawn_interval(self.elapsed);
        self.hostile_shots.clear();
        self.pending_hit = None;
        true
    }
    pub(super) fn healing_enemy(&self, id: usize) -> bool {
        self.healing_ids.contains(&id)
    }
    pub(super) fn take_healing_drops(&mut self) -> Vec<Vec2> {
        std::mem::take(&mut self.healing_drops)
    }
    pub(super) fn mark_healing_enemies(&mut self, dt: f32, existing_packs: usize) {
        self.healing_ids
            .retain(|id| self.active.iter().any(|e| e.identity() == *id));
        self.healing_cooldown = (self.healing_cooldown - dt.max(0.)).max(0.);
        if self.stage.is_none()
            || self.healing_cooldown > 0.
            || self.elapsed >= self.run_seconds
            || existing_packs
                .saturating_add(self.healing_ids.len())
                .saturating_add(self.healing_drops.len())
                >= 1
        {
            return;
        }
        let mut choices: Vec<_> = self
            .active
            .iter()
            .filter(|e| !e.kind().is_boss() && !self.healing_ids.contains(&e.identity()))
            .map(|e| e.identity())
            .collect();
        if !choices.is_empty() {
            let i = macroquad::rand::gen_range(0, choices.len());
            self.healing_ids.push(choices.swap_remove(i));
            self.healing_cooldown = macroquad::rand::gen_range(12., 38.);
        }
    }
    pub(super) fn magnet_pending(&self) -> bool {
        self.global_magnet && !self.experience_gems.is_empty()
    }
    pub(super) fn pending_bosses(&self) -> usize {
        self.palouse_pending_bosses.len()
    }
    pub(super) fn poofs(&self) -> &[(Vec2, f32)] {
        &self.poofs
    }
    pub(super) fn add_poof(&mut self, p: Vec2) {
        if self.poofs.len() >= 160 {
            self.poofs.remove(0);
        }
        self.poofs.push((p, 0.34));
    }
    pub(super) fn intercept(&mut self, p: Vec2, radius: f32) -> bool {
        if let Some(i) = self
            .hostile_shots
            .iter()
            .position(|s| s.position.distance(p) <= s.radius() + radius)
        {
            let s = self.hostile_shots.swap_remove(i);
            self.add_poof(s.position);
            true
        } else {
            false
        }
    }

    pub(super) fn palouse_ability_area(
        &mut self,
        origin: Vec2,
        radius: f32,
        damage: u16,
        slow: f32,
        duration: f32,
        stun: f32,
        goo: bool,
        scenery: &[super::environment::Scenery],
    ) -> u32 {
        let mut kills = 0;
        for index in (0..self.active.len()).rev() {
            let enemy = &mut self.active[index];
            let p = enemy.position();
            if p.distance(origin) > radius + enemy.kind().radius()
                || super::collision::blocked_segment(origin, p, 0., scenery)
            {
                continue;
            }
            if duration > 0. && slow < 1. {
                enemy.palouse_slow(slow, duration);
            }
            if stun > 0. {
                enemy.palouse_stun(stun);
            }
            if goo {
                enemy.palouse_goo(duration);
            }
            if damage > 0 {
                kills += u32::from(self.damage_enemy(index, damage));
            }
        }
        kills
    }

    pub(super) fn palouse_slow_area(
        &mut self,
        origin: Vec2,
        radius: f32,
        factor: f32,
        duration: f32,
    ) {
        for enemy in &mut self.active {
            if enemy.position().distance(origin) <= radius + enemy.kind().radius() {
                enemy.palouse_slow(factor, duration);
            }
        }
    }

    pub(super) fn elapsed(&self) -> f32 {
        self.elapsed as f32
    }

    pub(super) fn wave(&self) -> u32 {
        ((self.elapsed / WAVE_SECONDS).floor() as u32 + 1)
            .min((self.run_seconds / WAVE_SECONDS) as u32)
    }

    pub(super) fn bosses_alive(&self) -> usize {
        self.active
            .iter()
            .filter(|enemy| enemy.kind().is_boss())
            .count()
    }

    pub(super) fn victory_ready(&self) -> bool {
        if !self.palouse_pending_bosses.is_empty() || !self.active.is_empty() {
            return false;
        }

        self.elapsed >= self.run_seconds
            && self.bosses_alive() == 0
            && self.palouse_requested_bosses.len() == 3
    }

    pub fn hostile_shots(&self) -> &[HostileShot] {
        &self.hostile_shots
    }
    pub(super) fn take_special_hit(&mut self) -> Option<EnemyHit> {
        self.pending_hit.take()
    }
    pub fn damage_numbers(&self) -> &[DamageNumber] {
        &self.damage_numbers
    }
    pub(super) fn tick_damage_numbers(&mut self, dt: f32) {
        let dt = dt.max(0.0);
        for number in &mut self.damage_numbers {
            number.remaining -= dt;
            number.position.y -= 30.0 * dt;
        }
        self.damage_numbers.retain(|number| number.remaining > 0.0);
    }
    pub(super) fn stage(&self) -> Option<super::stage::Stage> {
        self.stage
    }
    pub(super) fn set_stage(&mut self, stage: Option<super::stage::Stage>) {
        self.stage = stage;
    }
    pub(super) fn hit_piercing(
        &mut self,
        from: Vec2,
        to: Vec2,
        radius: f32,
        damage: u16,
        hit_ids: &mut Vec<usize>,
    ) -> u32 {
        let v = to - from;
        let mut hits: Vec<_> = self
            .active
            .iter()
            .filter_map(|e| {
                let id = e.identity();
                if hit_ids.contains(&id) {
                    return None;
                }
                let d = e.position() - from;
                let t = (d.dot(v) / v.length_squared().max(0.0001)).clamp(0.0, 1.0);
                let reach = radius + e.kind().radius();
                (e.position().distance_squared(from + v * t) <= reach * reach).then_some((id, t))
            })
            .collect();
        hits.sort_by(|a, b| a.1.total_cmp(&b.1));
        let mut defeated = 0;
        for (id, _) in hits {
            if hit_ids.len() >= 3 {
                break;
            }
            if let Some(i) = self.active.iter().position(|e| e.identity() == id) {
                hit_ids.push(id);
                defeated += u32::from(self.damage_enemy(i, damage));
            }
        }
        defeated
    }
    pub(super) fn current_wave_alive(&self) -> usize {
        let wave = self.wave();
        self.active
            .iter()
            .filter(|enemy| enemy.spawn_wave() == wave)
            .count()
    }
    pub fn active(&self) -> &[Box<dyn Enemy>] {
        &self.active
    }

    pub fn experience_gems(&self) -> &[ExperienceGem] {
        &self.experience_gems
    }

    pub(super) fn age_experience(&mut self, dt: f32) {
        if self.global_magnet {
            return;
        }
        let dt = dt.max(0.0);
        for gem in &mut self.experience_gems {
            gem.remaining -= dt;
        }
        self.experience_gems.retain(|gem| gem.remaining > 0.0);
    }
    pub(super) fn attract_experience(&mut self, position: Vec2, seconds: f32) {
        const MAGNET_RADIUS: f32 = 55.0;
        const MAGNET_SPEED: f32 = 260.0;
        let max_step = (if self.global_magnet {
            1250.
        } else {
            MAGNET_SPEED
        }) * seconds.max(0.0);
        for gem in &mut self.experience_gems {
            let offset = position - gem.position;
            let distance = offset.length();
            if distance > 0.0 && (self.global_magnet || distance <= MAGNET_RADIUS) {
                gem.position += offset * (max_step.min(distance) / distance);
            }
        }
    }

    pub fn collect_experience(&mut self, position: Vec2, radius: f32) -> u32 {
        let reach = radius + ExperienceGem::RADIUS;
        let mut collected = 0u32;
        self.experience_gems.retain(|gem| {
            if position.distance_squared(gem.position) <= reach * reach {
                collected = collected.saturating_add(gem.value);
                false
            } else {
                true
            }
        });
        if self.experience_gems.is_empty() {
            self.global_magnet = false;
        }
        collected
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

    pub(super) fn damage_area(&mut self, origin: Vec2, radius: f32, damage: u16) -> u32 {
        let mut defeated = 0;
        for index in (0..self.active.len()).rev() {
            let enemy = &self.active[index];
            let reach = radius + enemy.kind().radius();
            if origin.distance_squared(enemy.position()) <= reach * reach {
                defeated += u32::from(self.damage_enemy(index, damage));
            }
        }
        defeated
    }

    /// Damages the indexed enemy and removes it if its health reaches zero.
    pub(super) fn companion_strike(&mut self, id: usize, amount: u16) -> u32 {
        if let Some(i) = self.active.iter().position(|e| e.identity() == id) {
            u32::from(self.damage_enemy(i, amount))
        } else {
            0
        }
    }
    fn damage_enemy(&mut self, index: usize, amount: u16) -> bool {
        let enemy = &mut self.active[index];
        let boss = enemy.kind().is_boss();
        // Armor is rounded up so low-level weapons always make progress.
        let effective = if boss {
            ((u32::from(amount) * 3 + 3) / 4) as u16
        } else {
            amount
        };
        let before = enemy.health().current;
        enemy.take_damage(effective);
        let dealt = before - enemy.health().current;
        let position = enemy.position();
        let defeated = enemy.health().is_dead();
        let value = enemy.experience_value();
        if dealt > 0 {
            if self.damage_numbers.len() >= 96 {
                self.damage_numbers.remove(0);
            }
            let spread = (self.damage_numbers.len() % 5) as f32 * 5.0 - 10.0;
            self.damage_numbers.push(DamageNumber {
                position: position + vec2(spread, -enemy.kind().radius() - 7.0),
                value: dealt,
                remaining: DamageNumber::DURATION,
                boss,
            });
        }
        if defeated {
            let id = enemy.identity();
            if let Some(i) = self.healing_ids.iter().position(|x| *x == id) {
                self.healing_ids.swap_remove(i);
                self.healing_drops.push(position);
                self.healing_cooldown = self
                    .healing_cooldown
                    .max(macroquad::rand::gen_range(8., 25.));
            }
            if boss && self.stage.is_some() {
                self.global_magnet = true;
            }
            self.active.remove(index);
            self.experience_gems
                .push(ExperienceGem::new(position, value));
        }
        defeated
    }

    #[cfg(test)]
    pub fn update(&mut self, seconds: f32, arena_size: Vec2, player_position: Vec2) {
        self.update_with_scenery(seconds, arena_size, player_position, &[]);
    }

    pub fn update_with_scenery(
        &mut self,
        seconds: f32,
        arena_size: Vec2,
        player_position: Vec2,
        scenery: &[super::environment::Scenery],
    ) {
        self.spawn_focus = player_position;
        self.palouse_release_next_boss();
        let dt = seconds.max(0.0);
        for (_, left) in &mut self.poofs {
            *left -= dt;
        }
        self.poofs.retain(|(_, left)| *left > 0.0);
        let clock_rate = if self.stage.is_some() { 1.10 } else { 1.0 };
        let raw_end = self.elapsed + f64::from(dt) * clock_rate;
        let end = raw_end.min(self.run_seconds);
        // Milestones scale with the selected duration, but retain the boss roster IDs.
        let start = if self.extended_run { 300. } else { 0. };
        let duration = self.run_seconds - start;
        let schedule = [
            (start + duration * 0.30, 3u32),
            (start + duration * 0.60, 6u32),
            (self.run_seconds, 10u32),
        ];
        while self.elapsed < end {
            let boundary = ((self.elapsed / WAVE_SECONDS).floor() + 1.0) * WAVE_SECONDS;
            let boss_at = schedule
                .iter()
                .filter(|(at, id)| {
                    *at > self.elapsed && !self.palouse_requested_bosses.contains(id)
                })
                .map(|(at, _)| *at)
                .fold(f64::INFINITY, f64::min);
            let next = end.min(self.next_spawn).min(boundary).min(boss_at);
            self.advance_all(
                player_position,
                ((next - self.elapsed) / clock_rate) as f32,
                scenery,
            );
            self.elapsed = next;
            if next == self.next_spawn {
                let regular = self.active.len() - self.bosses_alive();
                if next < self.run_seconds && regular < MAX_ENEMIES {
                    self.spawn(arena_size);
                }
                self.next_spawn = next + spawn_interval(next);
            }
            for (at, id) in schedule {
                if next >= at && !self.palouse_requested_bosses.contains(&id) {
                    self.spawn_boss(arena_size, id);
                }
            }
        }
        if raw_end > self.run_seconds {
            self.advance_all(
                player_position,
                ((raw_end - self.run_seconds) / clock_rate) as f32,
                scenery,
            );
        }
    }

    // Presentation-only simulation after death: no spawning, timer, XP, or damage accounting.
    pub(super) fn death_background(
        &mut self,
        dt: f32,
        player: Vec2,
        scenery: &[super::environment::Scenery],
    ) {
        let dt = dt.clamp(0., 0.05);
        self.advance_all(player, dt, scenery);
        self.pending_hit = None;
        for (_, left) in &mut self.poofs {
            *left -= dt;
        }
        self.poofs.retain(|(_, left)| *left > 0.);
        self.tick_damage_numbers(dt);
    }

    fn advance_all(
        &mut self,
        player_position: Vec2,
        seconds: f32,
        scenery: &[super::environment::Scenery],
    ) {
        // Bound simulation steps for stable collision and projectile timing.
        let mut remaining = seconds.max(0.0);
        while remaining > 0.00001 {
            let dt = if remaining > 0.5 { 0.1 } else { remaining };
            let hit = &mut self.pending_hit;
            let mut expired = Vec::new();
            self.hostile_shots.retain_mut(|shot| {
                let keep = shot.advance_with_cover(dt, player_position, hit, scenery);
                if !keep {
                    expired.push(shot.position);
                }
                keep
            });
            // Keep effects bounded, even when processing a long simulation step.
            for p in expired {
                if self.poofs.len() >= 160 {
                    self.poofs.remove(0);
                }
                self.poofs.push((p, 0.34));
            }
            for enemy in &mut self.active {
                enemy.combat_step(player_position, dt, scenery, &mut self.hostile_shots, hit);
            }
            remaining -= dt;
        }
    }

    fn spawn(&mut self, arena_size: Vec2) {
        let n = self.spawn_count;
        let kind = if let Some(s) = self.stage {
            s.regular(self.wave(), n)
        } else {
            regular_kind(self.elapsed, n)
        };
        let lane = [0.50, 0.25, 0.75][(n / 4) % 3];
        let position = if let Some(s) = self.stage {
            let Some(p) = s.spawn_near(self.spawn_focus, arena_size, n, kind.radius()) else {
                self.spawn_count += 1;
                return;
            };
            p
        } else {
            match n % 4 {
                0 => vec2(-SPAWN_PADDING, arena_size.y * lane),
                1 => vec2(arena_size.x * lane, -SPAWN_PADDING),
                2 => vec2(arena_size.x + SPAWN_PADDING, arena_size.y * lane),
                _ => vec2(arena_size.x * lane, arena_size.y + SPAWN_PADDING),
            }
        };
        let (health, speed) = kind.stats();
        let late = wave_number(self.elapsed).saturating_sub(5) as f32;
        let health = (health as f32 * (1.0 + late * 0.055)).ceil() as u16;
        let speed = speed * (1.0 + late * 0.012);
        let mut enemy = WaveEnemy::new(
            kind,
            position,
            health,
            speed * if self.stage.is_some() { 1.15 } else { 1.0 },
        );
        if self.stage.is_some() {
            enemy
                .brain
                .palouse_role(macroquad::rand::gen_range(0, 100) < 35);
            if kind == EnemyKind::ScooterRider {
                enemy.speed = 185.0;
            }
        }
        enemy.identity = n + 1;
        enemy.spawn_wave = self.wave();
        self.active.push(Box::new(enemy));
        self.spawn_count += 1;
    }

    // PALOUSE_CUMULATIVE_V013: scheduled boss encounters are serialized, including overdue ones.
    fn spawn_boss(&mut self, arena_size: Vec2, minute: u32) {
        if self.palouse_requested_bosses.contains(&minute) {
            return;
        }
        self.palouse_requested_bosses.push(minute);
        self.palouse_pending_bosses.push_back((arena_size, minute));
        self.palouse_release_next_boss();
    }
    fn palouse_release_next_boss(&mut self) {
        if self.bosses_alive() != 0 {
            return;
        }
        if let Some((arena, ordinal)) = self.palouse_pending_bosses.pop_front() {
            self.spawn_boss_now(arena, ordinal);
        }
    }
    fn spawn_boss_now(&mut self, arena_size: Vec2, minute: u32) {
        let (fallback, position) = match minute {
            3 => (EnemyKind::MooseBoss, vec2(-40.0, arena_size.y * 0.5)),
            6 => (
                EnemyKind::BearBoss,
                vec2(arena_size.x + 40.0, arena_size.y * 0.5),
            ),
            10 => (EnemyKind::KegKing, vec2(arena_size.x * 0.5, -40.0)),
            _ => return,
        };
        let kind = self.stage.and_then(|s| s.boss(minute)).unwrap_or(fallback);
        let position = self
            .stage
            .and_then(|s| {
                s.spawn_near(
                    self.spawn_focus,
                    arena_size,
                    minute as usize + 83,
                    kind.radius(),
                )
            })
            .unwrap_or(position);
        let (health, speed) = kind.stats();
        let mut enemy = WaveEnemy::new(
            kind,
            position,
            health,
            speed * if self.stage.is_some() { 1.15 } else { 1.0 },
        );
        if self.stage.is_some() {
            enemy.brain.palouse_role(false);
        }
        enemy.identity = usize::MAX - minute as usize;
        enemy.spawn_wave = self.wave();
        self.active.push(Box::new(enemy));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn magnet_pulls_only_gems_within_55_units() {
        let mut field = EnemyField::default();
        field.experience_gems.extend([
            ExperienceGem::new(vec2(55.0, 0.0), 1),
            ExperienceGem::new(vec2(55.1, 0.0), 3),
        ]);
        field.attract_experience(Vec2::ZERO, 0.1);
        assert!((field.experience_gems()[0].position.x - 29.0).abs() < 0.001);
        assert_eq!(field.experience_gems()[1].position, vec2(55.1, 0.0));
        assert_eq!(field.collect_experience(Vec2::ZERO, 13.0), 0);
    }

    #[test]
    fn magnet_does_not_overshoot_and_collects_once() {
        let mut field = EnemyField::default();
        field
            .experience_gems
            .push(ExperienceGem::new(vec2(40.0, 0.0), 5));
        field.attract_experience(Vec2::ZERO, 0.0);
        assert_eq!(field.experience_gems()[0].position, vec2(40.0, 0.0));
        field.attract_experience(Vec2::ZERO, 1.0);
        assert_eq!(field.experience_gems()[0].position, Vec2::ZERO);
        assert_eq!(field.collect_experience(Vec2::ZERO, 13.0), 5);
        assert_eq!(field.collect_experience(Vec2::ZERO, 13.0), 0);
    }

    #[test]
    fn tougher_enemies_and_each_boss_drop_scaled_xp() {
        let mut field = EnemyField::default();
        let size = vec2(800.0, 600.0);
        for (kind, reward) in [(EnemyKind::ScooterRider, 3), (EnemyKind::BeerCan, 5)] {
            field
                .active
                .push(Box::new(WaveEnemy::new(kind, Vec2::ZERO, 6, 100.0)));
            assert!(field.damage_enemy(0, u16::MAX));
            assert_eq!(field.experience_gems().last().unwrap().value, reward);
        }
        for (minute, reward) in [(3, 25), (6, 50), (10, 100)] {
            field.spawn_boss(size, minute);
            assert_eq!(
                field.active().len(),
                1,
                "boss must spawn at scheduled minute {}",
                minute
            );
            assert!(field.damage_enemy(0, u16::MAX));
            assert_eq!(field.experience_gems().last().unwrap().value, reward);
        }
    }

    #[test]
    fn gem_lifetime_expires_regular_before_boss_rewards() {
        let mut field = EnemyField::default();
        field
            .experience_gems
            .push(ExperienceGem::new(Vec2::ZERO, 1));
        field
            .experience_gems
            .push(ExperienceGem::new(Vec2::X * 100.0, 25));
        field.age_experience(44.0);
        assert_eq!(field.experience_gems().len(), 2);
        assert_eq!(field.experience_gems()[0].remaining, 1.0);
        field.age_experience(1.0);
        assert_eq!(field.experience_gems().len(), 1);
        assert_eq!(field.collect_experience(Vec2::ZERO, 13.0), 0);
        field.age_experience(45.0);
        assert!(field.experience_gems().is_empty());
    }

    #[test]
    fn thrown_pitchfork_pierces_three_distinct_targets_once() {
        let mut field = EnemyField::default();
        for i in 1..=4 {
            let mut enemy = WaveEnemy::new(EnemyKind::Squirrel, vec2(i as f32 * 40.0, 0.0), 3, 0.0);
            enemy.identity = i;
            field.active.push(Box::new(enemy));
        }
        let mut hits = vec![];
        assert_eq!(
            field.hit_piercing(Vec2::ZERO, vec2(170.0, 0.0), 7.0, 1, &mut hits),
            0
        );
        assert_eq!(hits.len(), 3);
        assert_eq!(field.active()[0].health().current, 2);
        assert_eq!(field.active()[3].health().current, 3);
        assert_eq!(
            field.hit_piercing(Vec2::ZERO, vec2(170.0, 0.0), 7.0, 3, &mut hits),
            0
        );
        assert_eq!(field.active().len(), 4);
    }
    #[test]
    fn experience_collection_removes_only_overlapping_gems() {
        let mut field = EnemyField::default();
        field.experience_gems.extend([
            ExperienceGem::new(Vec2::ZERO, 1),
            ExperienceGem::new(vec2(18.0, 0.0), 2),
            ExperienceGem::new(vec2(18.1, 0.0), 1),
        ]);
        assert_eq!(field.collect_experience(Vec2::ZERO, 13.0), 3);
        assert_eq!(field.experience_gems().len(), 1);
        assert_eq!(field.collect_experience(Vec2::ZERO, 13.0), 0);
        assert_eq!(field.collect_experience(vec2(18.1, 0.0), 13.0), 1);
        assert!(field.experience_gems().is_empty());
    }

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
        assert_eq!(field.active()[2].kind(), EnemyKind::Squirrel);
        assert!(field.active()[2].position().x > size.x);
        field.update(1.0, size, size / 2.0);
        assert_eq!(field.active().len(), 4);
        assert!(field.active()[3].position().y > size.y);
    }

    #[test]
    fn campus_roster_introduces_all_seven_enemies_on_schedule() {
        assert_eq!(regular_kind(0.0, 0), EnemyKind::Squirrel);
        assert_eq!(regular_kind(60.0, 1), EnemyKind::Husky);
        assert_eq!(regular_kind(120.0, 2), EnemyKind::ScooterRider);
        assert_eq!(regular_kind(180.0, 3), EnemyKind::Police);
        assert_eq!(regular_kind(240.0, 3), EnemyKind::BeerCan);
        assert_eq!(regular_kind(360.0, 5), EnemyKind::Moose);
        assert_eq!(regular_kind(480.0, 6), EnemyKind::Bear);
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
        field.update(59.0, size, center);
        assert_eq!(field.wave(), 1);
        assert_eq!(field.active().len(), 59);
        assert!(
            field
                .active()
                .iter()
                .all(|e| e.kind() == EnemyKind::Squirrel)
        );
        field.update(1.0, size, center);
        assert_eq!(field.wave(), 2);
        assert_eq!(field.active().len(), 60);
        assert_eq!(field.active()[59].kind(), EnemyKind::Husky);
        field.update(0.5, size, center);
        assert_eq!(field.active().len(), 60);
        field.update(0.25, size, center);
        assert_eq!(field.active().len(), 61);
        assert_eq!(regular_kind(120.0, 2), EnemyKind::ScooterRider);
        assert_eq!(regular_kind(300.0, 3), EnemyKind::BeerCan);
        assert_eq!(spawn_interval(600.0), 0.25);
        let mut fresh = EnemyField::default();
        fresh.update(0.75, size, center);
        assert!(fresh.active().is_empty());
        fresh.update(0.25, size, center);
        assert_eq!(fresh.active().len(), 1);
        assert_eq!(fresh.wave(), 1);
    }

    #[test]
    fn caps_active_enemies_after_a_long_run() {
        let size = vec2(800.0, 600.0);
        let mut field = EnemyField::default();
        field.update(300.0, size, size / 2.0);
        assert_eq!(field.active().len() - field.bosses_alive(), MAX_ENEMIES);
        assert_eq!(field.bosses_alive(), 1);
    }

    #[test]
    fn bosses_spawn_once_at_exact_milestones() {
        let size = vec2(800.0, 600.0);
        let center = size * 0.5;
        let mut field = EnemyField::default();
        field.update(179.0, size, center);
        assert_eq!(field.bosses_alive(), 0);
        field.update(1.0, size, center);
        assert_eq!(field.bosses_alive(), 1);
        field.update(180.0, size, center);
        assert_eq!(field.bosses_alive(), 1);
        assert_eq!(field.palouse_pending_bosses.len(), 1);
        field.update(240.0, size, center);
        assert_eq!(field.bosses_alive(), 1);
        assert_eq!(field.palouse_pending_bosses.len(), 2);
        for expected in [1, 0] {
            field.damage_area(center, 100000.0, u16::MAX);
            assert!(!field.victory_ready());
            field.update(0.0, size, center);
            assert_eq!(field.bosses_alive(), 1);
            assert_eq!(field.palouse_pending_bosses.len(), expected);
        }
        field.damage_area(center, 100000.0, u16::MAX);
        assert!(field.victory_ready());
        assert_eq!(field.bosses_alive(), 0);
    }

    #[test]
    fn bosses_have_more_health_and_drop_bonus_experience() {
        let mut field = EnemyField::default();
        field.spawn_boss(vec2(800.0, 600.0), 3);
        let position = field.active()[0].position();
        assert_eq!(field.active()[0].health().current, 600);
        assert_eq!(
            field.hit_projectile(position, 4.0, 100),
            ProjectileImpact::Hit { defeated: false }
        );
        assert_eq!(field.active()[0].health().current, 525);
        assert_eq!(field.damage_numbers()[0].value, 75);
        assert_eq!(
            field.hit_projectile(position, 4.0, 700),
            ProjectileImpact::Hit { defeated: true }
        );
        assert_eq!(field.experience_gems()[0].value, 25);
        assert!(!field.victory_ready());
    }

    #[test]
    fn damage_numbers_show_actual_damage_and_expire() {
        let mut field = EnemyField::default();
        field.active.push(Box::new(Crawler::new(Vec2::ZERO)));
        assert!(field.damage_enemy(0, 100));
        assert_eq!(field.damage_numbers()[0].value, 3);
        let start = field.damage_numbers()[0].position;
        field.tick_damage_numbers(0.2);
        assert!(field.damage_numbers()[0].position.y < start.y);
        field.tick_damage_numbers(1.0);
        assert!(field.damage_numbers().is_empty());
    }

    #[test]
    fn experience_drops_only_on_death_at_enemy_position() {
        let mut field = EnemyField::default();
        let position = vec2(40.0, 50.0);
        field.active.push(Box::new(Crawler::new(position)));
        assert_eq!(
            field.hit_projectile(Vec2::ZERO, 2.0, 1),
            ProjectileImpact::Miss
        );
        assert!(field.experience_gems().is_empty());
        assert_eq!(
            field.hit_projectile(position, 2.0, 1),
            ProjectileImpact::Hit { defeated: false }
        );
        assert!(field.experience_gems().is_empty());
        assert_eq!(
            field.hit_projectile(position, 2.0, 2),
            ProjectileImpact::Hit { defeated: true }
        );
        assert_eq!(field.experience_gems(), &[ExperienceGem::new(position, 1)]);
        assert_eq!(
            field.hit_projectile(position, 2.0, 5),
            ProjectileImpact::Miss
        );
        assert_eq!(field.experience_gems().len(), 1);
        field
            .active
            .push(Box::new(Jackrabbit::new(position + Vec2::X)));
        assert_eq!(
            field.hit_projectile(position + Vec2::X, 2.0, 2),
            ProjectileImpact::Hit { defeated: true }
        );
        assert_eq!(field.experience_gems().len(), 2);
        assert_eq!(field.experience_gems()[1].position, position + Vec2::X);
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
        assert_eq!(field.active()[0].kind(), EnemyKind::Squirrel);
        assert_eq!(field.active()[0].health().fraction(), 1.0);
    }
}

#[cfg(test)]
mod wave_counter_regression {
    use super::*;
    #[test]
    fn current_wave_counter_excludes_older_enemies_and_counts_survivors() {
        let mut f = EnemyField::default();
        let mut old = WaveEnemy::new(EnemyKind::Squirrel, vec2(50.0, 50.0), 3, 0.0);
        old.spawn_wave = 1;
        let mut new = WaveEnemy::new(EnemyKind::Squirrel, vec2(100.0, 100.0), 3, 0.0);
        new.spawn_wave = 2;
        f.elapsed = 60.0;
        f.active.push(Box::new(old));
        f.active.push(Box::new(new));
        assert_eq!(f.current_wave_alive(), 1);
        f.damage_area(vec2(100.0, 100.0), 1.0, 100);
        assert_eq!(f.current_wave_alive(), 0);
        assert_eq!(f.active.len(), 1);
    }
}

#[cfg(test)]
mod palouse_sequential_boss_tests {
    use super::*;
    #[test]
    fn queued_bosses_are_ordered_and_never_overlap() {
        let mut f = EnemyField::default();
        let size = vec2(800.0, 600.0);
        f.spawn_boss(size, 3);
        f.spawn_boss(size, 6);
        f.spawn_boss(size, 10);
        f.spawn_boss(size, 6);
        assert_eq!(f.bosses_alive(), 1);
        assert_eq!(f.palouse_pending_bosses.len(), 2);
        for expected in [1, 0] {
            f.damage_area(size * 0.5, 100000.0, u16::MAX);
            assert!(!f.victory_ready());
            f.palouse_release_next_boss();
            assert_eq!(f.bosses_alive(), 1);
            assert_eq!(f.palouse_pending_bosses.len(), expected);
        }
        f.damage_area(size * 0.5, 100000.0, u16::MAX);
        f.palouse_release_next_boss();
        assert_eq!(f.bosses_alive(), 0);
        assert!(EnemyField::default().palouse_requested_bosses.is_empty());
    }
}

#[cfg(test)]
mod duration_regression_v018 {
    use super::*;
    #[test]
    fn all_durations_stop_spawning_and_queue_only_one_boss() {
        for minutes in [5, 10, 15] {
            let mut f = EnemyField::default();
            let size = vec2(800., 600.);
            let center = size * 0.5;
            f.set_run_minutes(minutes);
            f.update(minutes as f32 * 60., size, center);
            assert_eq!(f.bosses_alive(), 1);
            assert_eq!(f.pending_bosses(), 2);
            assert_eq!(f.elapsed(), minutes as f32 * 60.);
            f.damage_area(center, 100000., u16::MAX);
            assert!(!f.victory_ready());
            f.update(1., size, center);
            assert_eq!(f.active().len(), 1);
            f.damage_area(center, 100000., u16::MAX);
            f.update(0., size, center);
            assert_eq!(f.bosses_alive(), 1);
            f.damage_area(center, 100000., u16::MAX);
            assert!(f.victory_ready());
            f.update(30., size, center);
            assert!(f.active().is_empty());
        }
    }
}

#[cfg(test)]
mod palouse_v021_status_tests {
    use super::*;
    #[test]
    fn frost_slow_measurably_reduces_enemy_displacement_and_expires() {
        let mut regular = WaveEnemy::new(EnemyKind::Squirrel, Vec2::ZERO, 100, 80.);
        let mut chilled = WaveEnemy::new(EnemyKind::Squirrel, Vec2::ZERO, 100, 80.);
        let target = vec2(1200., 0.);
        let mut shots = Vec::new();
        let mut hit = None;
        chilled.palouse_slow(0.35, 1.0);
        regular.combat_step(target, 0.5, &[], &mut shots, &mut hit);
        chilled.combat_step(target, 0.5, &[], &mut shots, &mut hit);
        assert!(chilled.position().x < regular.position().x * 0.40);
        chilled.combat_step(target, 0.5, &[], &mut shots, &mut hit);
        assert!(!chilled.palouse_slowed());
        let before = chilled.position().x;
        chilled.combat_step(target, 0.5, &[], &mut shots, &mut hit);
        assert!((chilled.position().x - before - 40.).abs() < 0.01);
    }
    #[test]
    fn frost_field_refreshes_slow_and_bosses_resist() {
        let mut field = EnemyField::default();
        field.active.push(Box::new(WaveEnemy::new(
            EnemyKind::Squirrel,
            vec2(40., 0.),
            100,
            80.,
        )));
        field.active.push(Box::new(WaveEnemy::new(
            EnemyKind::HuskyBoss,
            vec2(60., 0.),
            600,
            100.,
        )));
        field.active.push(Box::new(WaveEnemy::new(
            EnemyKind::Squirrel,
            vec2(700., 0.),
            100,
            80.,
        )));
        field.palouse_slow_area(Vec2::ZERO, 220., 0.35, 1.5);
        assert!(field.active[0].palouse_slowed() && field.active[1].palouse_slowed());
        assert!(!field.active[2].palouse_slowed());
        let boss = vec2(60., 0.);
        let before = field.active[1].position();
        field.advance_all(vec2(1600., 0.), 0.2, &[]);
        assert!((field.active[1].position().distance(before) - 9.6).abs() < 0.15);
        assert!(field.active[0].position().x < 46.0);
        assert!(boss.x == 60.);
    }
}

#[cfg(test)]
mod palouse_v024_rewards_tests {
    use super::*;
    #[test]
    fn marked_enemy_drops_health_only_on_death() {
        let mut f = EnemyField::default();
        f.stage = Some(super::super::stage::Stage::Fields);
        for i in 1..=3 {
            let mut e = WaveEnemy::new(EnemyKind::Squirrel, vec2(i as f32 * 100., 0.), 100, 80.);
            e.identity = i;
            f.active.push(Box::new(e));
        }
        f.mark_healing_enemies(60., 0);
        assert_eq!(f.healing_ids.len(), 1);
        f.mark_healing_enemies(60., 0);
        assert_eq!(f.healing_ids.len(), 1);
        f.mark_healing_enemies(60., 0);
        assert_eq!(f.healing_ids.len(), 1);
        let id = f.healing_ids[0];
        assert_eq!(f.companion_strike(id, 1), 0);
        assert!(f.take_healing_drops().is_empty());
        assert_eq!(f.companion_strike(id, u16::MAX), 1);
        assert_eq!(f.take_healing_drops().len(), 1);
        assert!(!f.healing_enemy(id));
    }
    #[test]
    fn global_magnet_reaches_distant_gems() {
        let mut f = EnemyField::default();
        f.experience_gems
            .push(ExperienceGem::new(vec2(2000., 0.), 5));
        f.global_magnet = true;
        f.age_experience(100.);
        f.attract_experience(Vec2::ZERO, 2.);
        assert_eq!(f.collect_experience(Vec2::ZERO, 13.), 5);
        assert!(!f.magnet_pending());
    }
}

#[cfg(test)]
mod palouse_v024_boss_frost_tests {
    use super::*;
    #[test]
    fn frost_reduces_pursuit_for_every_boss() {
        for stage in [
            super::super::stage::Stage::Campus,
            super::super::stage::Stage::Downtown,
            super::super::stage::Stage::Fields,
        ] {
            for minute in [3, 6, 10] {
                let k = stage.boss(minute).unwrap();
                let mut normal = WaveEnemy::new(k, Vec2::ZERO, 1000, 100.);
                let mut chilled = WaveEnemy::new(k, Vec2::ZERO, 1000, 100.);
                let mut shots = Vec::new();
                let mut hit = None;
                chilled.palouse_slow(0.30, 1.5);
                normal.combat_step(vec2(2000., 0.), 0.25, &[], &mut shots, &mut hit);
                chilled.combat_step(vec2(2000., 0.), 0.25, &[], &mut shots, &mut hit);
                assert!(chilled.position().x < normal.position().x * 0.55, "{:?}", k);
            }
        }
    }
}

#[cfg(test)]
mod palouse_v025_healing_cap_tests {
    use super::*;
    #[test]
    fn existing_packs_reserve_slots_and_random_marks_arrive_one_at_a_time() {
        let mut f = EnemyField::default();
        f.stage = Some(super::super::stage::Stage::Fields);
        for i in 1..=8 {
            let mut e = WaveEnemy::new(EnemyKind::Squirrel, vec2(i as f32 * 100., 0.), 100, 80.);
            e.identity = i;
            f.active.push(Box::new(e));
        }
        f.mark_healing_enemies(100., 2);
        assert!(f.healing_ids.is_empty());
        f.mark_healing_enemies(100., 1);
        assert!(f.healing_ids.is_empty());
        f.mark_healing_enemies(100., 1);
        assert!(f.healing_ids.is_empty());
        f.mark_healing_enemies(100., 0);
        assert_eq!(f.healing_ids.len(), 1);
        let id = f.healing_ids[0];
        f.companion_strike(id, u16::MAX);
        f.mark_healing_enemies(100., 0);
        assert_eq!(f.healing_ids.len() + f.healing_drops.len(), 1);
    }
}
