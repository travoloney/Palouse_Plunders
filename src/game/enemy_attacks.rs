use super::{PLAYER_RADIUS, enemy::EnemyKind, environment::Scenery};
use macroquad::prelude::{Vec2, vec2};

pub (super) const MAX_SHOTS: usize = 160;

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
            let next = before + self.velocity * step;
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
                Move::Dash { distance, .. } => AttackCue::Line {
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
        if !matches!(
            kind,
            EnemyKind::Husky
                | EnemyKind::BearBoss
                | EnemyKind::Coyote
                | EnemyKind::Raven
                | EnemyKind::StreetPigeon
                | EnemyKind::HuskyBoss
        ) {
            return 0.0;
        }
        if let Phase::Dash { left, pattern, .. } = self.phase {
            if let Move::Dash { distance, .. } = pattern.action {
                return (std::f32::consts::PI * (1.0 - left / distance).clamp(0.0, 1.0))
                    .sin()
                    .max(0.0);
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
        self.throw_left = (self.throw_left - seconds.max(0.0)).max(0.0);
        let mut dt = seconds.max(0.0);
        if kind == EnemyKind::Squirrel && self.age < 6.0 {
            let part = dt.min(6.0 - self.age);
            *position = super::collision::chase_with_scenery(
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
                    if self.cooldown <= 0.0 && position.distance(player) <= p.range {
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
                    *position = super::collision::chase_with_scenery(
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
                    let travel = (distance - keep_space).max(0.0).min(speed * part);
                    *position = super::collision::chase_with_scenery(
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
                        Move::Dash { distance, .. } => {
                            self.phase = Phase::Dash {
                                left: distance,
                                direction: direction(*position, target),
                                pattern: p,
                                hit: false,
                            }
                        }
                        Move::Slam { radius } => {
                            if position.distance(player) <= radius + PLAYER_RADIUS {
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
                    let Move::Dash { speed, .. } = p.action else {
                        self.recover(p);
                        continue;
                    };
                    let distance = (dt * speed).min(left);
                    let before = *position;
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
                    let hit_now = !already_hit
                        && segment_distance(player, before, *position)
                            <= kind.radius() + PLAYER_RADIUS + claw_reach;
                    if hit_now {
                        record_hit(hit, EnemyHit::new(p.damage, p.slow, before, player, p.push));
                    }
                    dt -= distance / speed;
                    if distance >= left || position.distance(before) < distance * 0.1 {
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
        self.phase = Phase::Recover { left: 0.35 };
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
