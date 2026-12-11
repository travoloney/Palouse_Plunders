use super::enemy::EnemyKind;
use super::environment::{Scenery, SceneryKind};
use super::geography::{self, Terrain};
use macroquad::prelude::{Rect, Vec2, vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Fields,
    Campus,
    Downtown,
}
impl Stage {
    pub fn name(self) -> &'static str {
        match self {
            Self::Fields => "Palouse Fields",
            Self::Campus => "WSU Campus",
            Self::Downtown => "Downtown Pullman",
        }
    }
    pub fn field_landmarks() -> &'static [Landmark] {
        FIELDS
    }
    pub fn field_prop_clear(p: Vec2, margin: f32) -> bool {
        let footprint = Rect::new(p.x - margin, p.y - margin, 2. * margin, 2. * margin);
        footprint.x >= 0.
            && footprint.y >= 0.
            && footprint.right() <= 3200.
            && footprint.bottom() <= 2400.
            && FIELDS.iter().all(|l| !intersects(l.bounds, footprint))
    }
    pub fn regular(self, wave: u32, n: usize) -> EnemyKind {
        use EnemyKind::*;
        let roster: &[EnemyKind] = match self {
            Self::Fields => &[
                Squirrel, Coyote, Raven, Tumbleweed, Scarecrow, WildBoar, Moose, Bear,
            ],
            Self::Campus => &[
                Squirrel,
                Husky,
                ScooterRider,
                WsuPolice,
                RivalMascot,
                FratGuy,
            ],
            Self::Downtown => &[StreetPigeon, Police, BeerCan, RunawayCart, ScooterRider],
        };
        let unlocked = (wave.max(1) as usize).min(roster.len());
        roster[n % unlocked]
    }
    pub fn boss(self, minute: u32) -> Option<EnemyKind> {
        use EnemyKind::*;
        let i = match minute {
            3 => 0,
            6 => 1,
            10 => 2,
            _ => return None,
        };
        Some(match self {
            Self::Fields => [MooseBoss, BearBoss, HarvestReaper][i],
            Self::Campus => [HuskyBoss, ScooterBoss, MascotBoss][i],
            Self::Downtown => [PoliceBoss, CartBoss, KegKing][i],
        })
    }
    pub fn layout_scale(self) -> f32 {
        if self == Self::Fields { 1. } else { 1.5 }
    }
    pub fn spawn_point(self, arena: Vec2) -> Vec2 {
        if arena.x < 3200. {
            return arena * 0.5;
        }
        let p = match self {
            Self::Campus => geography::CAMPUS_SPAWN,
            Self::Downtown => geography::DOWNTOWN_SPAWN,
            Self::Fields => vec2(1600., 1200.),
        };
        p * vec2(arena.x / 3200., arena.y / 2400.)
    }
    pub fn obstacles_for_size(self, arena: Vec2) -> Vec<Scenery> {
        let kind = match self {
            Self::Campus => Some(SceneryKind::CampusTerrain),
            Self::Downtown => Some(SceneryKind::DowntownTerrain),
            Self::Fields => None,
        };
        if let Some(kind) = kind {
            return vec![Scenery {
                kind,
                bounds: Rect::new(0., 0., arena.x, arena.y),
            }];
        }
        FIELDS
            .iter()
            .map(|landmark| Scenery {
                kind: match landmark.style {
                    Style::Tree => SceneryKind::Tree,
                    Style::Rock => SceneryKind::Rock,
                    _ => SceneryKind::Building,
                },
                bounds: landmark.bounds,
            })
            .collect()
    }
    pub fn spawn_near(self, player: Vec2, arena: Vec2, n: usize, radius: f32) -> Option<Vec2> {
        let margin = Vec2::splat(radius + 10.);
        if arena.cmple(margin * 2.).any() {
            return None;
        }
        let obstacles = self.obstacles_for_size(arena);
        let terrain = Terrain::from_scenery(&obstacles);
        let clear = |p, padding| {
            if let Some(ref terrain) = terrain {
                terrain.spawn_clear(p, radius, padding)
            } else {
                !super::collision::blocked_segment(p, p, radius + padding, &obstacles)
            }
        };
        // PALOUSE_RANDOM_SPAWNS_V016: mix local-ring and map-wide samples.
        let margin = Vec2::splat(radius + 10.0);
        if arena.x > 2.0 * margin.x && arena.y > 2.0 * margin.y {
            for _attempt in 0..64 {
                let p = if macroquad::rand::gen_range(0, 4) != 0 {
                    let a = macroquad::rand::gen_range(0.0f32, std::f32::consts::TAU);
                    let d = macroquad::rand::gen_range(440.0f32, 1050.0f32);
                    player + vec2(a.cos(), a.sin()) * d
                } else {
                    vec2(
                        macroquad::rand::gen_range(margin.x, arena.x - margin.x),
                        macroquad::rand::gen_range(margin.y, arena.y - margin.y),
                    )
                };
                if p.x < margin.x
                    || p.y < margin.y
                    || p.x > arena.x - margin.x
                    || p.y > arena.y - margin.y
                    || p.distance(player) < 390.0
                {
                    continue;
                }
                if clear(p, 6.0) {
                    return Some(p);
                }
            }
        }
        for attempt in 0..24 {
            let a = (n as f32 * 2.399963 + attempt as f32 * 0.71) % std::f32::consts::TAU;
            let dist = 520.0 + (attempt % 3) as f32 * 80.0;
            let margin = Vec2::splat(radius + 10.0);
            let p = (player + vec2(a.cos(), a.sin()) * dist).clamp(margin, arena - margin);
            if p.distance(player) < 390.0 {
                continue;
            }
            if clear(p, 0.0) {
                return Some(p);
            }
        }
        let mut best = None;
        for ix in 1..16 {
            for iy in 1..12 {
                let p = vec2(arena.x * ix as f32 / 16.0, arena.y * iy as f32 / 12.0);
                if clear(p, 0.0)
                    && p.distance(player) >= 390.0
                    && best.is_none_or(|old: Vec2| p.distance(player) < old.distance(player))
                {
                    best = Some(p);
                }
            }
        }
        best
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Barn,
    Silo,
    Farmhouse,
    Tree,
    Rock,
    ClockTower,
    Thompson,
    Academic,
    Glass,
    Stadium,
    Shop,
    Flatiron,
    Library,
    Visitor,
    Shiki,
}
#[derive(Debug, Clone, Copy)]
pub struct Landmark {
    pub name: &'static str,
    pub style: Style,
    pub bounds: Rect,
}
const fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}
const fn mark(name: &'static str, style: Style, x: f32, y: f32, w: f32, h: f32) -> Landmark {
    Landmark {
        name,
        style,
        bounds: rect(x, y, w, h),
    }
}

const FIELDS: &[Landmark] = &[
    mark("Red barn", Style::Barn, 2070.0, 850.0, 230.0, 145.0),
    mark("Grain silo", Style::Silo, 2340.0, 835.0, 65.0, 90.0),
    mark("Farmhouse", Style::Farmhouse, 2510.0, 840.0, 135.0, 110.0),
    mark("Equipment shed", Style::Barn, 450.0, 1670.0, 170.0, 105.0),
    mark("", Style::Tree, 1990.0, 790.0, 60.0, 55.0),
    mark("", Style::Tree, 2450.0, 780.0, 65.0, 60.0),
    mark("", Style::Tree, 2670.0, 900.0, 60.0, 55.0),
    mark("", Style::Tree, 600.0, 550.0, 75.0, 65.0),
    mark("", Style::Tree, 690.0, 620.0, 60.0, 60.0),
    mark("", Style::Tree, 850.0, 1830.0, 75.0, 70.0),
    mark("", Style::Tree, 910.0, 1900.0, 55.0, 55.0),
    mark("", Style::Tree, 2700.0, 1700.0, 80.0, 65.0),
    mark("", Style::Rock, 350.0, 1510.0, 52.0, 36.0),
    mark("", Style::Rock, 1980.0, 440.0, 46.0, 33.0),
    mark("", Style::Rock, 2790.0, 2040.0, 75.0, 48.0),
    mark("", Style::Rock, 1060.0, 2060.0, 45.0, 34.0),
    // PALOUSE_BUILDINGS_V016
    mark("Machine shed", Style::Barn, 275.0, 400.0, 200.0, 130.0),
    mark("Grain storage", Style::Silo, 2760.0, 710.0, 65.0, 90.0),
    mark(
        "Farm equipment barn",
        Style::Barn,
        2660.0,
        1900.0,
        205.0,
        110.0,
    ),
    mark("Farmstead", Style::Farmhouse, 1250.0, 1750.0, 170.0, 120.0),
];
pub fn contains(r: Rect, p: Vec2) -> bool {
    p.x >= r.x && p.y >= r.y && p.x <= r.x + r.w && p.y <= r.y + r.h
}
pub fn intersects(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}
pub fn field_road(x: f32) -> f32 {
    super::environment::road_y(x * 0.5) * 2.0
}
pub fn field_edge(base: f32, x: f32) -> f32 {
    super::environment::field_edge(base, x * 0.5) * 2.0
}
pub fn field_grass(p: Vec2) -> bool {
    (p.y - field_road(p.x)).abs() > 70.0
}
pub fn wheat(stage: Stage, p: Vec2) -> bool {
    stage == Stage::Fields
        && ((p.y >= field_edge(210.0, p.x) && p.y < field_edge(420.0, p.x))
            || (p.y >= field_edge(660.0, p.x) && p.y < field_edge(910.0, p.x)))
}
#[cfg(test)]
mod tests {
    use super::*;
    const ARENA: Vec2 = vec2(4800., 3600.);

    #[test]
    fn field_scenery_is_inside_map_without_blocking_spawn() {
        let stage = Stage::Fields;
        let arena = vec2(3200., 2400.);
        assert!(!super::super::collision::blocked_segment(
            stage.spawn_point(arena),
            stage.spawn_point(arena),
            13.,
            &stage.obstacles_for_size(arena),
        ));
        for (i, a) in FIELDS.iter().enumerate() {
            let r = a.bounds;
            assert!(r.x >= 0. && r.y >= 0. && r.right() <= arena.x && r.bottom() <= arena.y);
            assert!(FIELDS[i + 1..].iter().all(|b| !intersects(r, b.bounds)));
        }
    }

    #[test]
    fn city_spawn_clearance_and_geometry_scale_together() {
        for stage in [Stage::Campus, Stage::Downtown] {
            for arena in [geography::SIZE, ARENA] {
                let obstacles = stage.obstacles_for_size(arena);
                let terrain = Terrain::from_scenery(&obstacles).unwrap();
                assert!(terrain.clear(stage.spawn_point(arena), 13.));
            }
        }
    }

    #[test]
    fn new_spawns_are_clear_and_varied_on_every_stage() {
        for stage in [Stage::Campus, Stage::Downtown, Stage::Fields] {
            let arena = geography::SIZE * stage.layout_scale();
            let player = stage.spawn_point(arena);
            let obstacles = stage.obstacles_for_size(arena);
            for radius in [11., 30.] {
                let mut positions = Vec::new();
                for n in 0..48 {
                    let p = stage
                        .spawn_near(player, arena, n, radius)
                        .expect("clear spawn");
                    assert!(p.distance(player) >= 389.9);
                    assert!(p.cmpge(Vec2::splat(radius)).all());
                    assert!(p.cmple(arena - Vec2::splat(radius)).all());
                    assert!(!super::super::collision::blocked_segment(
                        p, p, radius, &obstacles
                    ));
                    positions.push((p.x.to_bits(), p.y.to_bits()));
                }
                positions.sort_unstable();
                positions.dedup();
                assert!(positions.len() >= 24);
            }
        }
    }

    #[test]
    fn stage_rosters_and_bosses_are_distinct() {
        assert_eq!(Stage::Fields.regular(2, 1), EnemyKind::Coyote);
        assert_eq!(Stage::Campus.regular(2, 1), EnemyKind::Husky);
        assert_eq!(Stage::Downtown.regular(2, 1), EnemyKind::Police);
        assert_eq!(Stage::Fields.boss(10), Some(EnemyKind::HarvestReaper));
        assert_eq!(Stage::Campus.boss(10), Some(EnemyKind::MascotBoss));
        assert_eq!(Stage::Downtown.boss(10), Some(EnemyKind::KegKing));
    }
    #[test]
    fn field_road_stays_free_of_grass() {
        assert!(!field_grass(vec2(1600., field_road(1600.))));
        assert!(field_grass(vec2(1600., 350.)));
    }

    #[test]
    fn standard_boss_schedule_stays_three_milestones() {
        assert_eq!(super::super::enemy::RUN_SECONDS, 600.);
        for stage in [Stage::Fields, Stage::Campus, Stage::Downtown] {
            for minute in [3, 6, 10] {
                assert!(stage.boss(minute).is_some());
            }
            for minute in [5, 9, 15] {
                assert!(stage.boss(minute).is_none());
            }
        }
    }
}
