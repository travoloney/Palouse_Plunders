use super::{PLAYER_RADIUS, enemy::EnemyKind, environment::Scenery};
use macroquad::prelude::{Vec2, vec2};

const MAX_SHOTS: usize = 160;

#[derive(Debug, Clone, Copy)]
pub struct EnemyHit {
    pub damage: u16,
    pub slow: f32,
    pub knockback: Vec2,
}

impl EnemyHit {
    fn new(damage: u16, slow: f32, from: Vec2, player: Vec2, push: f32) -> Self {
        Self {
            damage,
            slow,
            knockback: (player - from).normalize_or_zero() * push,
        }
    }
}

pub(super) fn record_hit(slot: &mut Option<EnemyHit>, hit: EnemyHit) {
    if slot.as_ref().is_none_or(|old| hit.damage > old.damage) {
        *slot = Some(hit);
    }
}

#[derive(Debug, Clone, Copy)]
pub enum AttackCue {
    Line { from: Vec2, to: Vec2 },
    Ring { center: Vec2, radius: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShotKind {
    Acorn,
    Foam,
    Wheat,
    BappleCan,
    MascotBall,
    CartWheel,
    PoliceRound,
}

#[derive(Debug)]
pub struct HostileShot {
    pub position: Vec2,
    pub kind: ShotKind,
    velocity: Vec2,
    remaining: f32,
    damage: u16,
    slow: f32,
}

impl HostileShot {
    pub fn radius(&self) -> f32 {
        match self.kind {
            ShotKind::Acorn => 4.5,
            ShotKind::Foam => 7.0,
            ShotKind::Wheat => 5.0,
            ShotKind::BappleCan => 6.0,
            ShotKind::MascotBall => 6.0,
            ShotKind::CartWheel => 7.0,
            ShotKind::PoliceRound => 3.0,
        }
    }
    pub(super) fn advance(&mut self, dt: f32, player: Vec2, hit: &mut Option<EnemyHit>) -> bool {
        self.advance_with_cover(dt, player, hit, &[])
    }
    pub(super) fn advance_with_cover(
        &mut self,
        dt: f32,
        player: Vec2,
        hit: &mut Option<EnemyHit>,
        scenery: &[Scenery],
    ) -> bool {
        let mut left = dt.max(0.0).min(self.remaining.max(0.0));
        while left > 0.000001 {
            let step = left.min(1.0 / 120.0);
            let before = self.position;
            let speed = self.velocity.length();
            if let (Some(d), Some(target)) = (
                self.velocity.try_normalize(),
                (player - before).try_normalize(),
            ) {
                let cross = d.x * target.y - d.y * target.x;
                let max_turn = 4.0 * step;
                let turn = cross.atan2(d.dot(target)).clamp(-max_turn, max_turn);
                let (sin, cos) = turn.sin_cos();
                self.velocity = vec2(d.x * cos - d.y * sin, d.x * sin + d.y * cos) * speed;
            }
            let next = before
                + self.velocity * step * (0.35 + 0.65 * (self.remaining / 2.0).clamp(0.0, 1.0));
            if super::collision::blocked_segment(before, next, self.radius(), scenery) {
                return false;
            }
            self.position = next;
            self.remaining = (self.remaining - step).max(0.0);
            left = (left - step).max(0.0);
            if segment_distance(player, before, next) <= self.radius() + PLAYER_RADIUS
                && !super::collision::blocked_segment(next, player, 0.0, scenery)
            {
                record_hit(
                    hit,
                    EnemyHit::new(self.damage, self.slow, before, player, 0.0),
                );
                return false;
            }
        }
        if self.remaining > 0.0
            && self.position.distance(player) <= self.radius() + PLAYER_RADIUS
            && !super::collision::blocked_segment(self.position, player, 0.0, scenery)
        {
            record_hit(
                hit,
                EnemyHit::new(self.damage, self.slow, self.position, player, 0.0),
            );
            return false;
        }
        self.remaining > 0.00001
    }

    pub fn heading(&self) -> Vec2 {
        self.velocity.try_normalize().unwrap_or(Vec2::X)
    }
}

fn segment_distance(point: Vec2, start: Vec2, end: Vec2) -> f32 {
    let edge = end - start;
    let len = edge.length_squared();
    if len <= f32::EPSILON {
        return point.distance(start);
    }
    let t = ((point - start).dot(edge) / len).clamp(0.0, 1.0);
    point.distance(start + edge * t)
}

#[derive(Debug, Clone, Copy)]
enum Move {
    Leap {
        distance: f32,
        speed: f32,
        radius: f32,
    },
    Dash {
        distance: f32,
        speed: f32,
    },
    Burst {
        count: usize,
        spread: f32,
        kind: ShotKind,
        speed: f32,
    },
    Slam {
        radius: f32,
    },
}
#[derive(Debug, Clone, Copy)]
struct Pattern {
    range: f32,
    windup: f32,
    cooldown: f32,
    damage: u16,
    slow: f32,
    push: f32,
    action: Move,
}

fn pattern(kind: EnemyKind, alternate: bool, enraged: bool) -> Pattern {
    use EnemyKind::*;
    use Move::*;
    let mut p = match kind {
        Coyote => Pattern {
            range: 195.0,
            windup: 0.40,
            cooldown: 2.7,
            damage: 14,
            slow: 0.0,
            push: 14.0,
            action: Dash {
                distance: 220.0,
                speed: 460.0,
            },
        },
        Raven | StreetPigeon => Pattern {
            range: 250.0,
            windup: 0.48,
            cooldown: 3.0,
            damage: if kind == Raven { 13 } else { 7 },
            slow: 0.0,
            push: 8.0,
            action: Dash {
                distance: 285.0,
                speed: 510.0,
            },
        },
        Tumbleweed => Pattern {
            range: 185.0,
            windup: 0.5,
            cooldown: 2.4,
            damage: 9,
            slow: 0.0,
            push: 18.0,
            action: Dash {
                distance: 245.0,
                speed: 350.0,
            },
        },
        Scarecrow => Pattern {
            range: 270.0,
            windup: 0.6,
            cooldown: 2.5,
            damage: 9,
            slow: 0.0,
            push: 0.0,
            action: Burst {
                count: 3,
                spread: 0.28,
                kind: ShotKind::Wheat,
                speed: 205.0,
            },
        },
        WildBoar => Pattern {
            range: 200.0,
            windup: 0.55,
            cooldown: 3.0,
            damage: 18,
            slow: 0.0,
            push: 35.0,
            action: Dash {
                distance: 245.0,
                speed: 420.0,
            },
        },
        RivalMascot => Pattern {
            range: 120.0,
            windup: 0.6,
            cooldown: 2.5,
            damage: 12,
            slow: 0.6,
            push: 18.0,
            action: Slam { radius: 105.0 },
        },
        RunawayCart => Pattern {
            range: 240.0,
            windup: 0.65,
            cooldown: 2.9,
            damage: 17,
            slow: 0.0,
            push: 40.0,
            action: Dash {
                distance: 290.0,
                speed: 485.0,
            },
        },
        HarvestReaper => Pattern {
            range: 390.0,
            windup: 0.72,
            cooldown: 1.7,
            damage: 25,
            slow: 0.0,
            push: 45.0,
            action: if alternate {
                Burst {
                    count: 12,
                    spread: std::f32::consts::TAU / 12.0,
                    kind: ShotKind::Wheat,
                    speed: 240.0,
                }
            } else {
                Dash {
                    distance: 375.0,
                    speed: 460.0,
                }
            },
        },
        HuskyBoss => Pattern {
            range: 320.0,
            windup: 0.55,
            cooldown: 1.8,
            damage: 25,
            slow: 0.0,
            push: 40.0,
            action: if alternate {
                Slam { radius: 125.0 }
            } else {
                Dash {
                    distance: 365.0,
                    speed: 530.0,
                }
            },
        },
        ScooterBoss => Pattern {
            range: 390.0,
            windup: 0.62,
            cooldown: 1.7,
            damage: 28,
            slow: 0.0,
            push: 50.0,
            action: if alternate {
                Slam { radius: 150.0 }
            } else {
                Dash {
                    distance: 460.0,
                    speed: 640.0,
                }
            },
        },
        MascotBoss => Pattern {
            range: 340.0,
            windup: 0.72,
            cooldown: 1.8,
            damage: 30,
            slow: 0.5,
            push: 65.0,
            action: if alternate {
                Burst {
                    count: 8,
                    spread: std::f32::consts::TAU / 8.0,
                    kind: ShotKind::MascotBall,
                    speed: 220.0,
                }
            } else {
                Slam { radius: 190.0 }
            },
        },
        PoliceBoss => Pattern {
            range: 340.0,
            windup: 0.65,
            cooldown: 1.9,
            damage: 21,
            slow: 1.5,
            push: 30.0,
            action: if alternate {
                Slam { radius: 170.0 }
            } else {
                Dash {
                    distance: 315.0,
                    speed: 440.0,
                }
            },
        },
        CartBoss => Pattern {
            range: 390.0,
            windup: 0.70,
            cooldown: 1.7,
            damage: 27,
            slow: 0.0,
            push: 65.0,
            action: if alternate {
                Burst {
                    count: 7,
                    spread: 0.35,
                    kind: ShotKind::CartWheel,
                    speed: 225.0,
                }
            } else {
                Dash {
                    distance: 435.0,
                    speed: 575.0,
                }
            },
        },

        Squirrel => Pattern {
            range: 180.0,
            windup: 0.45,
            cooldown: 4.0,
            damage: 5,
            slow: 0.0,
            push: 0.0,
            action: Burst {
                count: 1,
                spread: 0.0,
                kind: ShotKind::Acorn,
                speed: 160.0,
            },
        },
        Husky => Pattern {
            range: 155.0,
            windup: 0.42,
            cooldown: 2.6,
            damage: 13,
            slow: 0.0,
            push: 12.0,
            action: Dash {
                distance: 175.0,
                speed: 420.0,
            },
        },
        ScooterRider => Pattern {
            range: 260.0,
            windup: 0.5,
            cooldown: 2.8,
            damage: 16,
            slow: 0.0,
            push: 24.0,
            action: Dash {
                distance: 320.0,
                speed: 570.0,
            },
        },
        WsuPolice => Pattern {
            range: 300.0,
            windup: 0.45,
            cooldown: 2.25,
            damage: 12,
            slow: 0.0,
            push: 0.0,
            action: Burst {
                count: 1,
                spread: 0.0,
                kind: ShotKind::PoliceRound,
                speed: 310.0,
            },
        },
        FratGuy => Pattern {
            range: 285.0,
            windup: 0.38,
            cooldown: 1.9,
            damage: 11,
            slow: 0.0,
            push: 0.0,
            action: Burst {
                count: 1,
                spread: 0.0,
                kind: ShotKind::BappleCan,
                speed: 255.0,
            },
        },
        Police => Pattern {
            range: 125.0,
            windup: 0.65,
            cooldown: 3.5,
            damage: 8,
            slow: 1.4,
            push: 0.0,
            action: Slam { radius: 110.0 },
        },
        BeerCan => Pattern {
            range: 210.0,
            windup: 0.5,
            cooldown: 3.0,
            damage: 10,
            slow: 0.0,
            push: 15.0,
            action: if alternate {
                Burst {
                    count: 5,
                    spread: 0.27,
                    kind: ShotKind::Foam,
                    speed: 175.0,
                }
            } else {
                Dash {
                    distance: 225.0,
                    speed: 330.0,
                }
            },
        },
        Moose => Pattern {
            range: 240.0,
            windup: 0.65,
            cooldown: 3.1,
            damage: 22,
            slow: 0.0,
            push: 65.0,
            action: Dash {
                distance: 285.0,
                speed: 460.0,
            },
        },
        Bear => Pattern {
            range: 95.0,
            windup: 0.55,
            cooldown: 2.8,
            damage: 20,
            slow: 0.0,
            push: 35.0,
            action: Slam {
                radius: if alternate { 100.0 } else { 65.0 },
            },
        },
        MooseBoss => Pattern {
            range: 350.0,
            windup: 0.65,
            cooldown: 1.7,
            damage: 28,
            slow: 0.0,
            push: 85.0,
            action: if alternate {
                Slam { radius: 145.0 }
            } else {
                Dash {
                    distance: 420.0,
                    speed: 550.0,
                }
            },
        },
        BearBoss => Pattern {
            range: 285.0,
            windup: 0.55,
            cooldown: 1.5,
            damage: 30,
            slow: 0.5,
            push: 60.0,
            action: if alternate {
                Slam { radius: 165.0 }
            } else {
                Dash {
                    distance: 310.0,
                    speed: 500.0,
                }
            },
        },
        KegKing => Pattern {
            range: 410.0,
            windup: 0.7,
            cooldown: 1.7,
            damage: 24,
            slow: 0.0,
            push: 50.0,
            action: if alternate {
                Burst {
                    count: 12,
                    spread: std::f32::consts::TAU / 12.0,
                    kind: ShotKind::Foam,
                    speed: 220.0,
                }
            } else {
                Dash {
                    distance: 430.0,
                    speed: 480.0,
                }
            },
        },
    };
    if let Move::Slam { radius } = p.action {
        p.range = p.range.min(radius + PLAYER_RADIUS);
    }
    if enraged && kind.is_boss() {
        p.cooldown *= 0.65;
        p.windup *= 0.85;
    }
    p
}

#[derive(Debug, Clone, Copy)]
enum Phase {
    Chase,
    Windup {
        left: f32,
        target: Vec2,
        pattern: Pattern,
    },
    Dash {
        left: f32,
        direction: Vec2,
        pattern: Pattern,
        hit: bool,
    },
    Recover {
        left: f32,
    },
}

#[derive(Debug)]
pub(super) struct Brain {
    palouse_heading: Vec2,
    palouse_waypoint: Option<Vec2>,
    palouse_route_target: Vec2,
    palouse_route_wait: f32,
    palouse_takeoff: Option<(Vec2, f32)>,

    palouse_stage_combat: bool,
    palouse_ranged: bool,
    palouse_attack_index: u32,
    palouse_impact: Option<(Vec2, f32, f32)>,

    last_throw: Option<(Vec2, ShotKind)>,
    throw_left: f32,
    phase: Phase,
    cooldown: f32,
    alternate: bool,
    age: f32,
}
impl Default for Brain {
    fn default() -> Self {
        Self {
            palouse_heading: Vec2::ZERO,
            palouse_waypoint: None,
            palouse_route_target: Vec2::ZERO,
            palouse_route_wait: 0.0,
            palouse_takeoff: None,

            palouse_stage_combat: false,
            palouse_ranged: true,
            palouse_attack_index: 0,
            palouse_impact: None,

            last_throw: None,
            throw_left: 0.0,
            phase: Phase::Chase,
            cooldown: 6.0,
            alternate: false,
            age: 0.0,
        }
    }
}
impl Brain {
    pub(super) fn palouse_takeoff(&self) -> Option<(Vec2, f32)> {
        self.palouse_takeoff
    }
    fn palouse_chase(
        &mut self,
        kind: EnemyKind,
        start: Vec2,
        target: Vec2,
        distance: f32,
        radius: f32,
        scenery: &[Scenery],
    ) -> Vec2 {
        use super::collision::{blocked_segment, chase_with_scenery, slide};
        if scenery.is_empty() || !blocked_segment(start, target, radius, scenery) {
            self.palouse_waypoint = None;
            if self.palouse_stage_combat
                && kind.is_boss()
                && distance > 0.
                && start.distance(target) > radius + 15.
            {
                let desired = (target - start).normalize_or_zero();
                let turn = (distance / 28.).clamp(0.12, 1.);
                let heading = if self.palouse_heading.dot(desired) < 0.2 {
                    desired
                } else {
                    self.palouse_heading.lerp(desired, turn).normalize_or_zero()
                };
                let next = start + heading * distance.min(start.distance(target));
                if !blocked_segment(start, next, radius, scenery) {
                    self.palouse_heading = heading;
                    return slide(start, next - start, radius, scenery);
                }
            }
            self.palouse_heading = (target - start).normalize_or_zero();
            return chase_with_scenery(start, target, distance, radius, scenery);
        }
        if let Some(terrain) = super::geography::Terrain::from_scenery(scenery) {
            let invalid = self
                .palouse_waypoint
                .is_none_or(|p| start.distance(p) < 8. || terrain.blocked(start, p, radius));
            if self.palouse_route_wait <= 0.
                && (invalid || self.palouse_route_target.distance(target) > 85.)
            {
                self.palouse_waypoint = terrain.route(start, target, radius);
                self.palouse_route_target = target;
                self.palouse_route_wait = if self.palouse_waypoint.is_some() {
                    0.10
                } else {
                    0.6
                };
            }
            let goal = self
                .palouse_waypoint
                .filter(|p| !terrain.blocked(start, *p, radius));
            let d = goal.unwrap_or(target) - start;
            return terrain.slide(
                start,
                d.normalize_or_zero() * distance.min(d.length()),
                radius,
            );
        }
        // Most regular enemies retain cheap navigation. Use graph recovery if stuck; bosses route early.
        let ordinary = chase_with_scenery(start, target, distance, radius, scenery);
        if !kind.is_boss()
            && self.palouse_waypoint.is_none()
            && ordinary.distance(start) > distance * 0.35
        {
            return ordinary;
        }
        let invalid = self
            .palouse_waypoint
            .is_none_or(|p| start.distance(p) < 8.0 || blocked_segment(start, p, radius, scenery));
        if self.palouse_route_wait <= 0.0
            && (invalid || self.palouse_route_target.distance(target) > 100.0)
        {
            self.palouse_waypoint = palouse_route(start, target, radius, scenery);
            self.palouse_route_target = target;
            self.palouse_route_wait = if kind.is_boss() { 0.25 } else { 0.9 };
        }
        if let Some(p) = self.palouse_waypoint {
            if !blocked_segment(start, p, radius, scenery) {
                let d = p - start;
                return slide(
                    start,
                    d.normalize_or_zero() * distance.min(d.length()),
                    radius,
                    scenery,
                );
            }
        }
        ordinary
    }

    pub(super) fn palouse_role(&mut self, ranged: bool) {
        self.palouse_stage_combat = true;
        self.palouse_ranged = ranged;
    }
    pub(super) fn palouse_impact(&self) -> Option<(Vec2, f32, f32)> {
        self.palouse_impact
    }
    fn palouse_landed(&mut self, kind: EnemyKind, p: Vec2, radius: f32) {
        self.palouse_impact = Some((p, radius, if kind.is_boss() { 0.85 } else { 0.32 }));
    }

    pub(super) fn throw_pose(&self, position: Vec2) -> Option<(Vec2, f32, ShotKind)> {
        if let Phase::Windup {
            left,
            target,
            pattern,
            ..
        } = self.phase
        {
            if let Move::Burst { kind, .. } = pattern.action {
                return Some((
                    direction(position, target),
                    (1.0 - left / pattern.windup.max(0.001)).clamp(0.0, 1.0),
                    kind,
                ));
            }
        }
        if self.throw_left > 0.0 {
            if let Some((aim, kind)) = self.last_throw {
                return Some((
                    aim,
                    1.0 + (1.0 - self.throw_left / 0.20).clamp(0.0, 1.0),
                    kind,
                ));
            }
        }
        None
    }
    pub(super) fn new(kind: EnemyKind) -> Self {
        Self {
            cooldown: if kind == EnemyKind::Squirrel {
                6.0
            } else {
                0.6
            },
            ..Self::default()
        }
    }
    pub(super) fn cue(&self, position: Vec2) -> Option<AttackCue> {
        match self.phase {
            Phase::Windup {
                target, pattern, ..
            } => Some(match pattern.action {
                Move::Slam { radius } => AttackCue::Ring {
                    center: position,
                    radius,
                },
                Move::Dash { distance, .. } | Move::Leap { distance, .. } => AttackCue::Line {
                    from: position,
                    to: position + direction(position, target) * distance,
                },
                Move::Burst { .. } => AttackCue::Line {
                    from: position,
                    to: target,
                },
            }),
            _ => None,
        }
    }
    pub(super) fn warning_progress(&self) -> f32 {
        match self.phase {
            Phase::Windup { left, pattern, .. } => (1.0 - left / pattern.windup).clamp(0.0, 1.0),
            _ => 0.0,
        }
    }
    pub(super) fn jump_lift(&self, kind: EnemyKind) -> f32 {
        if !kind.is_boss()
            && !matches!(
                kind,
                EnemyKind::Husky
                    | EnemyKind::BearBoss
                    | EnemyKind::Coyote
                    | EnemyKind::Raven
                    | EnemyKind::StreetPigeon
                    | EnemyKind::HuskyBoss
            )
        {
            return 0.0;
        }
        if let Phase::Dash { left, pattern, .. } = self.phase {
            if let Move::Dash { distance, .. } | Move::Leap { distance, .. } = pattern.action {
                let arc = (std::f32::consts::PI * (1.0 - left / distance).clamp(0., 1.))
                    .sin()
                    .max(0.);
                return if self.palouse_stage_combat
                    && kind.is_boss()
                    && matches!(pattern.action, Move::Dash { .. })
                {
                    0.0
                } else {
                    arc
                };
            }
        }
        0.0
    }
    pub(super) fn step(
        &mut self,
        kind: EnemyKind,
        position: &mut Vec2,
        speed: f32,
        health: f32,
        player: Vec2,
        seconds: f32,
        scenery: &[Scenery],
        shots: &mut Vec<HostileShot>,
        hit: &mut Option<EnemyHit>,
    ) {
        self.palouse_route_wait = (self.palouse_route_wait - seconds.max(0.0)).max(0.0);
        self.palouse_takeoff = self
            .palouse_takeoff
            .and_then(|(p, t)| (t > seconds.max(0.0)).then_some((p, t - seconds.max(0.0))));

        self.palouse_impact = self.palouse_impact.and_then(|(p, r, t)| {
            let t = t - seconds.max(0.0);
            (t > 0.0).then_some((p, r, t))
        });
        let speed = if rage_active(kind, health) {
            speed * if health <= 0.25 { 1.85 } else { 1.60 }
        } else if kind.is_boss() && health <= 0.25 {
            speed * 1.48
        } else if kind.is_boss() && health <= 0.5 {
            speed * 1.28
        } else {
            speed
        };

        self.throw_left = (self.throw_left - seconds.max(0.0)).max(0.0);
        let mut dt = seconds.max(0.0);
        // Ordinary scooters never stomp, explode, or enter attack recovery. They pursue
        // continuously and briefly accelerate, with obstacle-aware steering throughout.
        if kind == EnemyKind::ScooterRider {
            self.phase = Phase::Chase;
            while dt > 0.00001 {
                let part = dt.min(0.035);
                let boost =
                    (self.age + 0.37).rem_euclid(3.4) < 0.32 && position.distance(player) > 65.0;
                let pace = if boost { speed * 1.28 } else { speed };
                *position = self.palouse_chase(
                    kind,
                    *position,
                    player,
                    pace * part,
                    kind.radius(),
                    scenery,
                );
                self.age += part;
                dt -= part;
            }
            return;
        }

        if kind == EnemyKind::Squirrel && self.age < 6.0 {
            let part = dt.min(6.0 - self.age);
            *position = self.palouse_chase(
                kind,
                *position,
                player,
                speed * part,
                kind.radius(),
                scenery,
            );
            self.age += part;
            self.cooldown = (self.cooldown - part).max(0.0);
            dt -= part;
        }
        while dt > 0.00001 {
            match self.phase {
                Phase::Chase => {
                    let p = phase_pattern(kind, self.alternate, health);
                    let mut p = palouse_combat_pattern(
                        p,
                        kind,
                        health,
                        position.distance(player),
                        self.palouse_attack_index,
                        self.palouse_stage_combat,
                        self.palouse_ranged,
                    );
                    if kind.is_boss() && self.palouse_stage_combat {
                        p.damage = ((u32::from(p.damage) * (if health > 0.5 { 65 } else { 90 })
                            + 99)
                            / 100) as u16;
                        if matches!(p.action, Move::Dash { .. } | Move::Leap { .. }) {
                            p.cooldown = p.cooldown.max(if health > 0.5 { 2.4 } else { 1.8 });
                        }
                    }
                    if kind.is_boss()
                        && super::collision::blocked_segment(
                            *position,
                            player,
                            kind.radius(),
                            scenery,
                        )
                    {
                        p.range = 0.0;
                    }
                    if self.cooldown <= 0.0 && position.distance(player) <= p.range {
                        self.palouse_attack_index = self.palouse_attack_index.wrapping_add(1);
                        self.phase = Phase::Windup {
                            left: p.windup,
                            target: player,
                            pattern: p,
                        };
                        continue;
                    }
                    let part = dt.min(0.05);
                    let mut target = player;
                    // Squirrels zigzag only after their opening grace period.
                    if kind == EnemyKind::Squirrel
                        && self.age >= 6.0
                        && position.distance(player) > 35.0
                    {
                        let d = direction(*position, player);
                        target += vec2(-d.y, d.x) * (self.age * 9.0).sin() * 45.0;
                    }
                    // Ranged enemies hold distance instead of blindly walking into the player.
                    if matches!(
                        kind,
                        EnemyKind::Police
                            | EnemyKind::BeerCan
                            | EnemyKind::KegKing
                            | EnemyKind::Scarecrow
                    ) && position.distance(player) < 85.0
                        && self.cooldown > 0.0
                    {
                        target = *position;
                    }
                    *position = self.palouse_chase(
                        kind,
                        *position,
                        target,
                        speed * part,
                        kind.radius(),
                        scenery,
                    );
                    self.cooldown = (self.cooldown - part).max(0.0);
                    self.age += part;
                    dt -= part;
                }
                Phase::Windup {
                    left,
                    target,
                    pattern: p,
                } => {
                    let part = dt.min(left);
                    let approach = if matches!(p.action, Move::Burst { .. }) {
                        player
                    } else {
                        target
                    };
                    let distance = position.distance(approach);
                    let keep_space = if matches!(p.action, Move::Burst { .. }) {
                        60.0
                    } else {
                        kind.radius() + PLAYER_RADIUS + 5.0
                    };
                    let travel = if self.palouse_stage_combat
                        && kind.is_boss()
                        && matches!(p.action, Move::Dash { .. } | Move::Leap { .. })
                    {
                        0.
                    } else {
                        (distance - keep_space).max(0.0).min(speed * part)
                    };
                    *position = self.palouse_chase(
                        kind,
                        *position,
                        approach,
                        travel,
                        kind.radius(),
                        scenery,
                    );
                    self.age += part;
                    dt -= part;
                    if left > part {
                        self.phase = Phase::Windup {
                            left: left - part,
                            target,
                            pattern: p,
                        };
                        continue;
                    }
                    self.alternate = !self.alternate;
                    match p.action {
                        Move::Dash { distance, .. } | Move::Leap { distance, .. } => {
                            if kind.is_boss() && matches!(p.action, Move::Leap { .. }) {
                                self.palouse_takeoff = Some((*position, 0.18));
                            }
                            let distance = if matches!(p.action, Move::Leap { .. }) {
                                distance.min(position.distance(target)).max(1.)
                            } else {
                                distance
                            };
                            // Update leap distance so its altitude starts at zero even at short range.
                            let mut p = p;
                            if let Move::Leap { speed, radius, .. } = p.action {
                                p.action = Move::Leap {
                                    distance,
                                    speed,
                                    radius,
                                };
                            }
                            self.phase = Phase::Dash {
                                left: distance,
                                direction: direction(*position, target),
                                pattern: p,
                                hit: false,
                            }
                        }
                        Move::Slam { radius } => {
                            self.palouse_landed(kind, *position, radius);
                            if position.distance(player) <= radius + PLAYER_RADIUS
                                && (!self.palouse_stage_combat
                                    || !super::collision::blocked_segment(
                                        *position, player, 0., scenery,
                                    ))
                            {
                                record_hit(
                                    hit,
                                    EnemyHit::new(p.damage, p.slow, *position, player, p.push),
                                );
                            }
                            self.recover(p);
                        }
                        Move::Burst {
                            count,
                            spread,
                            kind: shot_kind,
                            speed,
                        } => {
                            let d = direction(*position, target);
                            self.last_throw = Some((d, shot_kind));
                            self.throw_left = 0.20;
                            for i in 0..count {
                                if shots.len() >= MAX_SHOTS {
                                    break;
                                }
                                let angle = (i as f32 - (count - 1) as f32 * 0.5) * spread;
                                let (sin, cos) = angle.sin_cos();
                                let aim = vec2(d.x * cos - d.y * sin, d.x * sin + d.y * cos);
                                shots.push(HostileShot {
                                    position: *position + aim * (kind.radius() + 8.0),
                                    kind: shot_kind,
                                    velocity: aim * speed,
                                    remaining: 2.0,
                                    damage: p.damage,
                                    slow: p.slow,
                                });
                            }
                            self.recover(p);
                        }
                    }
                }
                Phase::Dash {
                    left,
                    direction,
                    pattern: p,
                    hit: already_hit,
                } => {
                    let (speed, leap_radius) = match p.action {
                        Move::Dash { speed, .. } => (speed, None),
                        Move::Leap { speed, radius, .. } => (speed, Some(radius)),
                        _ => {
                            self.recover(p);
                            continue;
                        }
                    };
                    let speed = if self.palouse_stage_combat
                        && kind.is_boss()
                        && health <= 0.5
                        && !matches!(kind, EnemyKind::HuskyBoss | EnemyKind::ScooterBoss)
                    {
                        speed * if health <= 0.25 { 1.22 } else { 1.12 }
                    } else {
                        speed
                    };
                    let speed = if self.palouse_stage_combat && kind.is_boss() {
                        let full = match p.action {
                            Move::Dash { distance, .. } | Move::Leap { distance, .. } => distance,
                            _ => left,
                        };
                        let progress = (1. - left / full.max(1.)).clamp(0., 1.);
                        if leap_radius.is_some() {
                            speed
                        } else {
                            speed * (0.48 + 0.52 * (std::f32::consts::PI * progress).sin().max(0.))
                        }
                    } else {
                        speed
                    };
                    let distance = (if self.palouse_stage_combat && kind.is_boss() {
                        dt.min(0.035)
                    } else {
                        dt
                    } * speed)
                        .min(left);
                    let before = *position;
                    let direction =
                        if matches!(kind, EnemyKind::ScooterRider | EnemyKind::ScooterBoss) {
                            let aim = (player - *position).normalize_or_zero();
                            let turn = (distance / speed * 5.0).clamp(0.0, 0.65);
                            (direction * (1.0 - turn) + aim * turn).normalize_or_zero()
                        } else {
                            direction
                        };
                    *position = super::collision::slide(
                        *position,
                        direction * distance,
                        kind.radius(),
                        scenery,
                    );
                    let claw_reach = if matches!(kind, EnemyKind::Husky | EnemyKind::HuskyBoss) {
                        12.0
                    } else {
                        0.0
                    };
                    let hit_now = leap_radius.is_none()
                        && !already_hit
                        && segment_distance(player, before, *position)
                            <= kind.radius() + PLAYER_RADIUS + claw_reach;
                    if hit_now {
                        record_hit(hit, EnemyHit::new(p.damage, p.slow, before, player, p.push));
                    }
                    dt -= distance / speed;
                    if distance >= left || position.distance(before) < distance * 0.1 {
                        if kind.is_boss() {
                            let radius = leap_radius.unwrap_or(if kind == EnemyKind::ScooterBoss {
                                105.0
                            } else {
                                62.0
                            });
                            self.palouse_landed(kind, *position, radius);
                            if !already_hit
                                && !hit_now
                                && matches!(kind, EnemyKind::ScooterBoss | EnemyKind::HuskyBoss)
                                && position.distance(player) <= radius + PLAYER_RADIUS
                                && !super::collision::blocked_segment(
                                    *position, player, 0.0, scenery,
                                )
                            {
                                record_hit(
                                    hit,
                                    EnemyHit::new(p.damage, p.slow, *position, player, p.push),
                                );
                            }
                        }
                        self.recover(p);
                    } else {
                        self.phase = Phase::Dash {
                            left: left - distance,
                            direction,
                            pattern: p,
                            hit: already_hit || hit_now,
                        };
                    }
                }
                Phase::Recover { left } => {
                    let part = dt.min(left);
                    dt -= part;
                    self.cooldown = (self.cooldown - part).max(0.0);
                    self.phase = if left > part {
                        Phase::Recover { left: left - part }
                    } else {
                        Phase::Chase
                    };
                }
            }
        }
    }
    fn recover(&mut self, p: Pattern) {
        self.cooldown = p.cooldown;
        self.phase = Phase::Recover {
            left: if self.palouse_stage_combat && matches!(p.action, Move::Leap { .. }) {
                0.75
            } else {
                0.35
            },
        };
    }
}

fn phase_pattern(kind: EnemyKind, alternate: bool, health: f32) -> Pattern {
    let mut p = pattern(kind, alternate, health < 0.5);
    if !kind.is_boss() {
        return p;
    }
    let phase = if health <= 0.25 {
        3
    } else if health <= 0.5 {
        2
    } else if health <= 0.75 {
        1
    } else {
        0
    };
    p.cooldown *= [1.0, 0.90, 0.85, 0.70][phase];
    p.windup = (p.windup * [1.0, 0.98, 0.95, 0.90][phase]).max(0.35);
    p.damage = p.damage.saturating_add((phase as u16) * 3);
    p.action = match p.action {
        Move::Leap {
            distance,
            speed,
            radius,
        } => Move::Leap {
            distance,
            speed: speed * (1. + phase as f32 * 0.08),
            radius: radius + phase as f32 * 8.,
        },
        Move::Dash { distance, speed } => Move::Dash {
            distance,
            speed: speed * (1.0 + phase as f32 * 0.08),
        },
        Move::Slam { radius } => Move::Slam {
            radius: radius + phase as f32 * 12.0,
        },
        Move::Burst {
            count,
            spread,
            kind: shot_kind,
            speed,
        } => {
            let count = count + phase * 2;
            let spread = if matches!(
                kind,
                EnemyKind::KegKing | EnemyKind::HarvestReaper | EnemyKind::MascotBoss
            ) {
                std::f32::consts::TAU / count as f32
            } else {
                spread
            };
            Move::Burst {
                count,
                spread,
                kind: shot_kind,
                speed: speed * (1.0 + phase as f32 * 0.06),
            }
        }
    };
    p
}

fn direction(from: Vec2, to: Vec2) -> Vec2 {
    (to - from).try_normalize().unwrap_or(Vec2::X)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn husky_telegraphs_then_pounces_at_locked_position() {
        let mut brain = Brain::new(EnemyKind::Husky);
        let mut p = Vec2::ZERO;
        let mut shots = vec![];
        let mut hit = None;
        brain.cooldown = 0.0;
        brain.step(
            EnemyKind::Husky,
            &mut p,
            105.0,
            1.0,
            vec2(100.0, 0.0),
            0.2,
            &[],
            &mut shots,
            &mut hit,
        );
        assert!(matches!(brain.cue(p), Some(AttackCue::Line { .. })));
        assert!(p.x > 0.0 && p.y.abs() < 0.01);
        brain.step(
            EnemyKind::Husky,
            &mut p,
            105.0,
            1.0,
            vec2(0.0, 100.0),
            0.4,
            &[],
            &mut shots,
            &mut hit,
        );
        assert!(p.x > 50.0 && p.y.abs() < 0.01);
        assert!(brain.cue(p).is_none());
        assert!(hit.is_none());
    }
    #[test]
    fn squirrel_shot_is_hostile_and_swept_collision_hits() {
        let mut brain = Brain::new(EnemyKind::Squirrel);
        brain.cooldown = 0.0;
        brain.age = 6.0;
        let mut p = Vec2::ZERO;
        let mut shots = vec![];
        let mut hit = None;
        let target = vec2(100.0, 0.0);
        brain.step(
            EnemyKind::Squirrel,
            &mut p,
            58.0,
            1.0,
            target,
            0.5,
            &[],
            &mut shots,
            &mut hit,
        );
        assert_eq!(shots.len(), 1);
        assert!(!shots[0].advance(1.0, target, &mut hit));
        assert_eq!(hit.unwrap().damage, 5);
    }
    #[test]
    fn police_shockwave_slows_and_bear_slam_pushes() {
        for kind in [EnemyKind::Police, EnemyKind::Bear] {
            let mut brain = Brain::new(kind);
            brain.cooldown = 0.0;
            let mut p = Vec2::ZERO;
            let mut shots = vec![];
            let mut hit = None;
            brain.step(
                kind,
                &mut p,
                0.0,
                1.0,
                vec2(40.0, 0.0),
                0.8,
                &[],
                &mut shots,
                &mut hit,
            );
            let hit = hit.unwrap();
            if kind == EnemyKind::Police {
                assert!(hit.slow > 0.0);
            } else {
                assert!(hit.knockback.x > 0.0);
            }
        }
    }
    #[test]
    fn boss_health_phases_increase_pressure_and_preserve_warning() {
        let initial = phase_pattern(EnemyKind::KegKing, true, 1.0);
        let phase = phase_pattern(EnemyKind::KegKing, true, 0.2);
        assert!(phase.cooldown < initial.cooldown);
        assert!(phase.damage > initial.damage);
        assert!(phase.windup >= 0.35);
        assert!(matches!(phase.action, Move::Burst { count: 18, .. }));
    }

    #[test]
    fn boss_patterns_alternate_and_enrage() {
        for kind in [
            EnemyKind::MooseBoss,
            EnemyKind::BearBoss,
            EnemyKind::KegKing,
        ] {
            let first = pattern(kind, false, false);
            let second = pattern(kind, true, false);
            assert!(matches!(first.action, Move::Dash { .. }));
            assert!(!matches!(second.action, Move::Dash { .. }));
            assert!(pattern(kind, false, true).cooldown < first.cooldown);
        }
    }
    #[test]
    fn beer_can_burst_has_five_shots_and_keg_has_twelve() {
        for (kind, count) in [(EnemyKind::BeerCan, 5), (EnemyKind::KegKing, 12)] {
            let mut brain = Brain::new(kind);
            brain.cooldown = 0.0;
            brain.alternate = true;
            let mut p = Vec2::ZERO;
            let mut shots = vec![];
            let mut hit = None;
            brain.step(
                kind,
                &mut p,
                0.0,
                1.0,
                vec2(100.0, 0.0),
                0.8,
                &[],
                &mut shots,
                &mut hit,
            );
            assert_eq!(shots.len(), count);
        }
    }
}

#[cfg(test)]
mod campus_projectile_regressions {
    use super::*;
    #[test]
    fn every_themed_shot_tracks_the_player() {
        for kind in [
            ShotKind::Acorn,
            ShotKind::Foam,
            ShotKind::Wheat,
            ShotKind::BappleCan,
            ShotKind::MascotBall,
            ShotKind::CartWheel,
            ShotKind::PoliceRound,
        ] {
            let mut shot = HostileShot {
                position: Vec2::ZERO,
                kind,
                velocity: vec2(200.0, 0.0),
                remaining: 2.3,
                damage: 5,
                slow: 0.0,
            };
            let mut hit = None;
            assert!(shot.advance_with_cover(0.2, vec2(0.0, 500.0), &mut hit, &[]));
            assert!(shot.velocity.y > 0.0);
            assert!((shot.velocity.length() - 200.0).abs() < 0.1);
        }
    }
    #[test]
    fn campus_police_fires_rounds() {
        let p = pattern(EnemyKind::WsuPolice, false, false);
        assert!(matches!(
            p.action,
            Move::Burst {
                kind: ShotKind::PoliceRound,
                ..
            }
        ));
    }
}

#[cfg(test)]
mod motion_throw_regressions {
    use super::*;
    #[test]
    fn shot_expires_after_two_seconds_even_if_it_misses() {
        let mut shot = HostileShot {
            position: Vec2::ZERO,
            kind: ShotKind::Acorn,
            velocity: vec2(100.0, 0.0),
            remaining: 2.0,
            damage: 5,
            slow: 0.0,
        };
        let mut hit = None;
        assert!(shot.advance(1.9, vec2(10000.0, 0.0), &mut hit));
        assert!(!shot.advance(0.2, vec2(10000.0, 0.0), &mut hit));
        assert!(hit.is_none());
    }
    #[test]
    fn ranged_attack_has_windup_and_release_pose() {
        let mut brain = Brain::new(EnemyKind::Squirrel);
        brain.age = 6.0;
        brain.cooldown = 0.0;
        let mut p = Vec2::ZERO;
        let mut shots = vec![];
        let mut hit = None;
        brain.step(
            EnemyKind::Squirrel,
            &mut p,
            58.0,
            1.0,
            vec2(150.0, 0.0),
            0.2,
            &[],
            &mut shots,
            &mut hit,
        );
        assert!(brain.throw_pose(p).unwrap().1 < 1.0);
        assert!(p.x > 0.0);
        assert!(shots.is_empty());
        brain.step(
            EnemyKind::Squirrel,
            &mut p,
            58.0,
            1.0,
            vec2(150.0, 0.0),
            0.4,
            &[],
            &mut shots,
            &mut hit,
        );
        assert_eq!(shots.len(), 1);
        assert!(brain.throw_pose(p).unwrap().1 >= 1.0);
        assert_eq!(shots[0].remaining, 2.0);
    }
}

// PALOUSE_CUMULATIVE_V013

// PALOUSE_BOSS_RAGE_V1: only the two campus bosses transform.
fn rage_active(kind: EnemyKind, health: f32) -> bool {
    health <= 0.5 && matches!(kind, EnemyKind::HuskyBoss | EnemyKind::ScooterBoss)
}
fn rage_attack(
    mut p: Pattern,
    kind: EnemyKind,
    health: f32,
    distance: f32,
    alternate: bool,
) -> Pattern {
    if !rage_active(kind, health) {
        return p;
    }
    let final_phase = health <= 0.25;
    p.cooldown = if final_phase { 0.65 } else { 0.90 };
    p.windup = if final_phase { 0.18 } else { 0.26 };
    if kind == EnemyKind::HuskyBoss {
        p.damage = if final_phase { 33 } else { 28 };
        p.push = 32.0;
        p.slow = 0.0;
        if distance <= 85.0 && alternate {
            p.action = Move::Slam { radius: 82.0 };
            p.range = 82.0 + PLAYER_RADIUS;
        } else {
            p.range = 345.0;
            p.action = Move::Dash {
                distance: if distance <= 170.0 { 220.0 } else { 390.0 },
                speed: if final_phase { 780.0 } else { 660.0 },
            };
        }
    } else {
        p.damage = if final_phase { 35 } else { 29 };
        p.push = 58.0;
        p.slow = 0.3;
        if distance <= 125.0 && alternate {
            p.action = Move::Slam { radius: 125.0 };
            p.range = 125.0 + PLAYER_RADIUS;
        } else {
            p.range = 480.0;
            p.action = Move::Dash {
                distance: if alternate { 470.0 } else { 600.0 },
                speed: if final_phase { 1120.0 } else { 980.0 },
            };
        }
    }
    p
}

// Spawn-stable ranged roles and additional melee patterns; bosses retain their normal range-based patterns until enraged.
fn palouse_combat_pattern(
    mut p: Pattern,
    kind: EnemyKind,
    health: f32,
    distance: f32,
    index: u32,
    stage_combat: bool,
    ranged: bool,
) -> Pattern {
    if stage_combat && kind == EnemyKind::HuskyBoss {
        let rage = if health <= 0.25 {
            2
        } else if health <= 0.5 {
            1
        } else {
            0
        };
        p.cooldown = [1.65, 1.15, 0.85][rage];
        p.slow = 0.;
        p.push = 24.;
        match (index % 7, distance) {
            (0, d) if d < 100. => {
                p.range = 100.;
                p.action = Move::Slam { radius: 88. };
                p.windup = 0.22;
                p.damage = 17;
            }
            (1, d) if d < 175. => {
                p.range = 175.;
                p.action = Move::Slam { radius: 160. };
                p.windup = 0.48;
                p.damage = 20;
                p.push = 38.;
            }
            (2, _) => {
                p.range = 270.;
                p.action = Move::Leap {
                    distance: 285.,
                    speed: 320. + rage as f32 * 45.,
                    radius: 115.,
                };
                p.windup = 0.30;
                p.damage = 19;
            }
            (3, d) if d < 130. => {
                p.range = 130.;
                p.action = Move::Slam { radius: 112. };
                p.windup = 0.34;
                p.slow = 0.35;
                p.damage = 16;
            }
            (5, _) => {
                p.range = 190.;
                p.action = Move::Leap {
                    distance: 200.,
                    speed: 265. + rage as f32 * 45.,
                    radius: 145.,
                };
                p.windup = 0.55;
                p.damage = 20;
            }
            (6, _) => {
                p.range = 240.;
                p.action = Move::Dash {
                    distance: 155.,
                    speed: 475. + rage as f32 * 65.,
                };
                p.windup = 0.45;
                p.damage = 18;
            }
            _ => {
                p.range = 370.;
                p.action = Move::Dash {
                    distance: 400.,
                    speed: 550. + rage as f32 * 80.,
                };
                p.windup = 0.65;
                p.damage = 22;
            }
        }
        p.damage += rage as u16 * 2;
        return p;
    }
    if stage_combat && kind.is_boss() {
        use EnemyKind::*;
        let rage: f32 = if health <= 0.25 {
            2.
        } else if health <= 0.5 {
            1.
        } else {
            0.
        };
        let (shot, pace, reach) = match kind {
            ScooterBoss => (ShotKind::CartWheel, 690., 390.),
            CartBoss => (ShotKind::CartWheel, 570., 330.),
            PoliceBoss => (ShotKind::PoliceRound, 460., 295.),
            KegKing => (ShotKind::BappleCan, 440., 290.),
            MascotBoss => (ShotKind::MascotBall, 520., 315.),
            HarvestReaper => (ShotKind::Wheat, 480., 300.),
            MooseBoss | BearBoss => (ShotKind::Acorn, 490., 310.),
            _ => (ShotKind::Acorn, 480., 300.),
        };
        p.cooldown = (2.15 - rage * 0.35).max(1.35);
        p.push = 24.;
        p.slow = 0.;
        p.damage = 20 + (rage as u16) * 3;
        match index % 6 {
            0 => {
                p.range = reach;
                p.windup = 0.55;
                p.action = Move::Dash {
                    distance: reach + 25.,
                    speed: pace * (1. + rage * 0.16),
                };
            }
            1 => {
                p.range = 105.;
                p.windup = 0.30;
                p.action = Move::Slam { radius: 100. };
                p.damage = 16 + (rage as u16) * 3;
            }
            2 if matches!(kind, MooseBoss | BearBoss | MascotBoss) => {
                p.range = 245.;
                p.windup = 0.52;
                p.action = Move::Leap {
                    distance: 260.,
                    speed: 330. + rage * 45.,
                    radius: 130.,
                };
            }
            2 | 4 if !matches!(kind, ScooterBoss | MooseBoss | BearBoss) => {
                p.range = 340.;
                p.windup = 0.48;
                p.action = Move::Burst {
                    count: if index % 6 == 2 { 5 } else { 9 },
                    spread: if index % 6 == 2 { 0.17 } else { 0.34 },
                    kind: shot,
                    speed: 280. + rage * 35.,
                };
                p.damage = 11 + (rage as u16) * 2;
            }
            3 => {
                p.range = 155.;
                p.windup = 0.58;
                p.action = Move::Slam { radius: 150. };
                p.slow = 0.25;
            }
            _ => {
                p.range = reach * 0.75;
                p.windup = 0.40;
                p.action = Move::Dash {
                    distance: reach * 0.63,
                    speed: pace * 0.8 * (1. + rage * 0.16),
                };
                p.damage = 17 + (rage as u16) * 3;
            }
        }
        return p;
    }
    if rage_active(kind, health) {
        return rage_attack(p, kind, health, distance, index % 2 != 0);
    }
    if kind.is_boss() {
        // Short swipes, medium stomps, and long dashes/volleys. Keep a recovery window.
        if distance < 75.0 && index % 3 != 2 {
            p.range = 90.0;
            p.windup = 0.28;
            p.action = Move::Slam { radius: 78.0 };
            p.push = 22.0;
        } else if distance < 155.0 && index % 3 == 1 {
            p.range = 170.0;
            p.windup = 0.48;
            p.action = Move::Slam { radius: 160.0 };
        } else if distance >= 155.0 && matches!(p.action, Move::Slam { .. }) {
            p.range = 340.0;
            p.windup = 0.48;
            p.action = Move::Dash {
                distance: 360.0,
                speed: 500.0,
            };
        }
        if health <= 0.5 {
            p.cooldown = (p.cooldown * if health <= 0.25 { 0.70 } else { 0.82 }).max(0.50);
            p.damage = p.damage.saturating_add(if health <= 0.25 { 5 } else { 3 });
            if let Move::Dash { distance, speed } = p.action {
                p.action = Move::Dash {
                    distance,
                    speed: speed * if health <= 0.25 { 1.22 } else { 1.12 },
                };
            }
        }
        return p;
    }
    if !stage_combat {
        return p;
    }
    use EnemyKind::*;
    let step = index % 3;
    if kind == ScooterRider {
        p.range = 95.0;
        p.windup = 0.18;
        p.damage = 6;
        p.push = 0.;
        p.action = Move::Dash {
            distance: 65.0,
            speed: 237.0,
        };
    } else if matches!(p.action, Move::Burst { .. }) && (!ranged || step == 1) {
        let (r, d, speed, damage) = match kind {
            Squirrel => (38.0, 85.0, 280.0, 6),
            FratGuy => (56.0, 140.0, 365.0, 12),
            WsuPolice => (67.0, 125.0, 330.0, 12),
            Scarecrow => (75.0, 150.0, 325.0, 13),
            BeerCan => (80.0, 225.0, 420.0, 12),
            Raven | StreetPigeon => (48.0, 180.0, 405.0, 9),
            _ => (65.0, 140.0, 350.0, p.damage),
        };
        p.damage = damage;
        p.windup = 0.24;
        p.action = if step == 1 {
            Move::Slam { radius: r }
        } else {
            Move::Dash { distance: d, speed }
        };
    } else if step == 2 && !matches!(p.action, Move::Burst { .. }) {
        p.action = match kind {
            Husky => Move::Slam { radius: 65.0 },
            Coyote | Raven | StreetPigeon => Move::Slam { radius: 48.0 },
            Tumbleweed | WildBoar | Moose | RunawayCart => Move::Slam { radius: 75.0 },
            Bear | RivalMascot | Police => Move::Dash {
                distance: 120.0,
                speed: 390.0,
            },
            _ => p.action,
        };
    }
    match p.action {
        Move::Slam { radius } => p.range = radius + PLAYER_RADIUS,
        Move::Dash { distance, .. } => p.range = p.range.min(distance + PLAYER_RADIUS),
        _ => {}
    }
    p
}

#[cfg(test)]
mod boss_rage_regressions {
    use super::*;
    #[test]
    fn only_campus_bosses_transform_at_half_health() {
        for kind in [EnemyKind::HuskyBoss, EnemyKind::ScooterBoss] {
            assert!(!rage_active(kind, 0.51));
            assert!(rage_active(kind, 0.5));
        }
        assert!(!rage_active(EnemyKind::Husky, 0.1));
        assert!(!rage_active(EnemyKind::ScooterRider, 0.1));
    }
    #[test]
    fn rage_attacks_vary_by_distance_and_final_phase() {
        for kind in [EnemyKind::HuskyBoss, EnemyKind::ScooterBoss] {
            let p = pattern(kind, false, false);
            let near = rage_attack(p, kind, 0.5, 30.0, true);
            assert!(matches!(near.action, Move::Slam { .. }));
            let far = rage_attack(p, kind, 0.5, 220.0, false);
            let final_attack = rage_attack(p, kind, 0.2, 220.0, false);
            let Move::Dash { speed: s1, .. } = far.action else {
                panic!("expected dash")
            };
            let Move::Dash { speed: s2, .. } = final_attack.action else {
                panic!("expected dash")
            };
            assert!(s2 > s1);
            assert!(final_attack.cooldown < far.cooldown);
        }
    }
}

// PALOUSE_NAV_V016: obstacle corner visibility graph, with a cached first waypoint.
fn palouse_route(start: Vec2, target: Vec2, radius: f32, scenery: &[Scenery]) -> Option<Vec2> {
    use super::collision::blocked_segment;
    if !blocked_segment(start, target, radius, scenery) {
        return Some(target);
    }
    let mut nodes = vec![start, target];
    let pad = radius + 5.0;
    for o in scenery {
        let r = o.bounds;
        for p in [
            vec2(r.x - pad, r.y - pad),
            vec2(r.x + r.w + pad, r.y - pad),
            vec2(r.x - pad, r.y + r.h + pad),
            vec2(r.x + r.w + pad, r.y + r.h + pad),
        ] {
            if !blocked_segment(p, p, radius, scenery) {
                nodes.push(p);
            }
        }
    }
    let n = nodes.len();
    let mut dist = vec![f32::INFINITY; n];
    let mut prev = vec![usize::MAX; n];
    let mut done = vec![false; n];
    dist[0] = 0.0;
    for _ in 0..n {
        let Some(u) = (0..n)
            .filter(|&k| !done[k] && dist[k].is_finite())
            .min_by(|&a, &b| dist[a].total_cmp(&dist[b]))
        else {
            break;
        };
        if u == 1 {
            let mut p = 1;
            while prev[p] != 0 && prev[p] != usize::MAX {
                p = prev[p];
            }
            return (prev[p] == 0).then_some(nodes[p]);
        }
        done[u] = true;
        for v in 1..n {
            if done[v] {
                continue;
            }
            let cost = dist[u] + nodes[u].distance(nodes[v]);
            if cost < dist[v] && !blocked_segment(nodes[u], nodes[v], radius, scenery) {
                dist[v] = cost;
                prev[v] = u;
            }
        }
    }
    None
}

#[cfg(test)]
mod scooter_v019_tests {
    use super::*;
    #[test]
    fn regular_scooter_never_explodes_or_fires() {
        let mut b = Brain::new(EnemyKind::ScooterRider);
        b.palouse_role(true);
        let mut p = Vec2::ZERO;
        let mut shots = vec![];
        let mut hit = None;
        for _ in 0..300 {
            b.step(
                EnemyKind::ScooterRider,
                &mut p,
                185.,
                1.,
                vec2(180., 0.),
                0.02,
                &[],
                &mut shots,
                &mut hit,
            );
            assert!(b.palouse_impact().is_none());
            assert!(b.cue(p).is_none());
        }
        assert!(shots.is_empty());
        assert!(hit.is_none());
        assert!(p.x > 100.);
    }
}

#[cfg(test)]
#[test]
fn palouse_v024_husky_has_distinct_pounce_and_airborne_attack() {
    let k = EnemyKind::HuskyBoss;
    let base = phase_pattern(k, false, 1.);
    let p = palouse_combat_pattern(base, k, 1., 230., 2, true, false);
    let q = palouse_combat_pattern(base, k, 1., 250., 4, true, false);
    assert!(matches!(p.action, Move::Leap { .. }));
    assert!(matches!(q.action, Move::Dash { .. }));
    assert!(q.windup >= 0.6);
}

#[cfg(test)]
#[test]
fn palouse_v026_boss_rotation_varies() {
    for kind in [
        EnemyKind::ScooterBoss,
        EnemyKind::PoliceBoss,
        EnemyKind::BearBoss,
        EnemyKind::MascotBoss,
    ] {
        let base = phase_pattern(kind, false, 1.);
        let a = palouse_combat_pattern(base, kind, 1., 220., 0, true, false);
        let b = palouse_combat_pattern(base, kind, 1., 80., 1, true, false);
        assert!(matches!(a.action, Move::Dash { .. }));
        assert!(matches!(b.action, Move::Slam { .. }));
        assert!(a.cooldown >= 2.);
    }
}
