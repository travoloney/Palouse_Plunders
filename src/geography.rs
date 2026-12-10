use super::environment::{Scenery, SceneryKind};
use macroquad::prelude::{Image, ImageFormat, Vec2, vec2};
use std::{cmp::Reverse, collections::BinaryHeap, sync::OnceLock};

pub const SIZE: Vec2 = vec2(3200., 2400.);
pub const CAMPUS_SPAWN: Vec2 = vec2(1715.30, 1318.54);
pub const DOWNTOWN_SPAWN: Vec2 = vec2(1320.20, 1392.23);

const SAMPLE: f32 = 2.;
const WIDTH: usize = 1600;
const HEIGHT: usize = 1200;
const ROUTE_STEP: f32 = 22.;
const COLUMNS: usize = 146;
const ROWS: usize = 110;
static CAMPUS: OnceLock<Vec<[u8; 3]>> = OnceLock::new();
static DOWNTOWN: OnceLock<Vec<[u8; 3]>> = OnceLock::new();

pub(super) struct Terrain {
    pixels: &'static [[u8; 3]],
    scale: Vec2,
}

impl Terrain {
    pub(super) fn from_scenery(scenery: &[Scenery]) -> Option<Self> {
        let object = scenery.first()?;
        let (cache, source): (&OnceLock<Vec<[u8; 3]>>, &[u8]) = match object.kind {
            SceneryKind::CampusTerrain => (
                &CAMPUS,
                include_bytes!("../../assets/maps/campus_clearance.png"),
            ),
            SceneryKind::DowntownTerrain => (
                &DOWNTOWN,
                include_bytes!("../../assets/maps/downtown_clearance.png"),
            ),
            _ => return None,
        };
        let pixels = cache.get_or_init(|| {
            let image = Image::from_file_with_format(source, Some(ImageFormat::Png))
                .expect("embedded map clearance image");
            assert_eq!((image.width(), image.height()), (WIDTH, HEIGHT));
            image
                .bytes
                .chunks_exact(4)
                .map(|p| [p[0], p[1], p[2]])
                .collect()
        });
        Some(Self {
            pixels,
            scale: object.bounds.size() / SIZE,
        })
    }

    fn distance(&self, p: Vec2) -> f32 {
        let point = (p / self.scale / SAMPLE)
            .clamp(Vec2::ZERO, vec2((WIDTH - 1) as f32, (HEIGHT - 1) as f32));
        let x = point.x as usize;
        let y = point.y as usize;
        let x1 = (x + 1).min(WIDTH - 1);
        let y1 = (y + 1).min(HEIGHT - 1);
        let top = (self.pixels[y * WIDTH + x][0] as f32)
            .lerp(self.pixels[y * WIDTH + x1][0] as f32, point.x.fract());
        let bottom = (self.pixels[y1 * WIDTH + x][0] as f32)
            .lerp(self.pixels[y1 * WIDTH + x1][0] as f32, point.x.fract());
        // Reserve a sample cell for conservative interpolation at diagonal walls.
        (top.lerp(bottom, point.y.fract()) - SAMPLE * 1.5) * self.scale.min_element()
    }

    pub(super) fn clear(&self, p: Vec2, radius: f32) -> bool {
        self.distance(p) > radius
    }

    pub(super) fn spawn_clear(&self, p: Vec2, radius: f32, padding: f32) -> bool {
        let point = (p / self.scale / SAMPLE)
            .clamp(Vec2::ZERO, vec2((WIDTH - 1) as f32, (HEIGHT - 1) as f32));
        let channel = if radius >= 25. { 2 } else { 1 };
        self.pixels[point.y as usize * WIDTH + point.x as usize][channel] != 0
            && self.clear(p, radius + padding)
    }

    pub(super) fn blocked(&self, start: Vec2, end: Vec2, radius: f32) -> bool {
        let offset = end - start;
        let length = offset.length();
        let direction = offset.normalize_or_zero();
        let mut traveled = 0.;
        loop {
            let clearance = self.distance(start + direction * traveled) - radius;
            if clearance <= 0. {
                return true;
            }
            if traveled >= length {
                return false;
            }
            traveled = (traveled + (clearance * 0.7).max(0.75)).min(length);
        }
    }

    pub(super) fn slide(&self, start: Vec2, step: Vec2, radius: f32) -> Vec2 {
        if step == Vec2::ZERO {
            return start;
        }
        if !self.blocked(start, start + step, radius) {
            return start + step;
        }
        let along = |from: Vec2, movement: Vec2| {
            if !self.blocked(from, from + movement, radius) {
                return from + movement;
            }
            let (mut low, mut high) = (0., 1.);
            for _ in 0..9 {
                let mid = (low + high) * 0.5;
                if self.blocked(from, from + movement * mid, radius) {
                    high = mid;
                } else {
                    low = mid;
                }
            }
            from + movement * low
        };
        let x = along(start, vec2(step.x, 0.));
        along(x, vec2(0., step.y))
    }

    fn position(&self, index: usize) -> Vec2 {
        (vec2((index % COLUMNS) as f32, (index / COLUMNS) as f32) * ROUTE_STEP)
            .clamp(Vec2::splat(4.), SIZE - Vec2::splat(4.))
            * self.scale
    }

    fn nearest_node(&self, p: Vec2, radius: f32) -> Option<usize> {
        let grid = (p / (self.scale * ROUTE_STEP))
            .round()
            .clamp(Vec2::ZERO, vec2((COLUMNS - 1) as f32, (ROWS - 1) as f32));
        let x = grid.x as i32;
        let y = grid.y as i32;
        (y - 3..=y + 3)
            .filter(|y| (0..ROWS as i32).contains(y))
            .flat_map(|y| (x - 3..=x + 3).map(move |x| (x, y)))
            .filter(|(x, _)| (0..COLUMNS as i32).contains(x))
            .map(|(x, y)| y as usize * COLUMNS + x as usize)
            .filter(|&i| !self.blocked(p, self.position(i), radius))
            .min_by(|&a, &b| {
                p.distance_squared(self.position(a))
                    .total_cmp(&p.distance_squared(self.position(b)))
            })
    }

    pub(super) fn route(&self, start: Vec2, target: Vec2, radius: f32) -> Option<Vec2> {
        if !self.blocked(start, target, radius) {
            return Some(target);
        }
        let from = self.nearest_node(start, radius)?;
        // A target can approach a wall more closely than a boss can. Find the
        // nearest node reachable at the target's own clearance as its goal.
        let goal = self
            .nearest_node(target, radius)
            .or_else(|| self.nearest_node(target, 0.))?;
        let goal_xy = self.position(goal);
        let margin = Vec2::splat(radius);
        let max = SIZE * self.scale - margin;
        let mut cost = vec![u32::MAX; COLUMNS * ROWS];
        let mut parent = vec![usize::MAX; COLUMNS * ROWS];
        let mut open = BinaryHeap::new();
        cost[from] = 0;
        open.push(Reverse((0, 0, from)));
        while let Some(Reverse((_, distance, node))) = open.pop() {
            if distance != cost[node] {
                continue;
            }
            let p = self.position(node);
            if node == goal
                || (p.distance_squared(goal_xy) < 90. * 90. && !self.blocked(p, goal_xy, radius))
            {
                let mut waypoint = node;
                while waypoint != from && self.blocked(start, self.position(waypoint), radius) {
                    waypoint = parent[waypoint];
                }
                return (waypoint != from || start.distance(p) > 6.)
                    .then(|| self.position(waypoint));
            }
            let x = (node % COLUMNS) as i32;
            let y = (node / COLUMNS) as i32;
            for (dx, dy) in [
                (1, 0),
                (-1, 0),
                (0, 1),
                (0, -1),
                (1, 1),
                (-1, -1),
                (1, -1),
                (-1, 1),
            ] {
                let (nx, ny) = (x + dx, y + dy);
                if !(0..COLUMNS as i32).contains(&nx) || !(0..ROWS as i32).contains(&ny) {
                    continue;
                }
                let next = ny as usize * COLUMNS + nx as usize;
                let candidate = self.position(next);
                let next_cost = distance + (p.distance(candidate) * 10.) as u32;
                if next_cost >= cost[next]
                    || candidate.cmplt(margin).any()
                    || candidate.cmpgt(max).any()
                    || self.blocked(p, candidate, radius)
                {
                    continue;
                }
                cost[next] = next_cost;
                parent[next] = node;
                let estimate = (candidate.distance(goal_xy) * 10.) as u32;
                open.push(Reverse((next_cost + estimate, next_cost, next)));
            }
        }
        None
    }
}

trait Lerp {
    fn lerp(self, to: Self, t: f32) -> Self;
}

impl Lerp for f32 {
    fn lerp(self, to: Self, t: f32) -> Self {
        self + t * (to - self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{collision, stage::Stage};

    fn clear_route(stage: Stage, from: Vec2, to: Vec2, radius: f32) {
        let obstacles = stage.obstacles_for_size(SIZE * 1.5);
        let terrain = Terrain::from_scenery(&obstacles).unwrap();
        let mut p = from * 1.5;
        let target = to * 1.5;
        assert!(terrain.clear(p, radius), "blocked starting point {from}");
        assert!(terrain.clear(target, radius), "blocked target point {to}");
        for _ in 0..160 {
            if !terrain.blocked(p, target, radius) {
                return;
            }
            let waypoint = terrain
                .route(p, target, radius)
                .unwrap_or_else(|| panic!("no {stage:?} route from {p} to {target}"));
            assert!(!terrain.blocked(p, waypoint, radius));
            assert!(p.distance(waypoint) > 2.);
            let distance = p.distance(waypoint);
            p = terrain.slide(p, (waypoint - p).normalize() * distance.min(35.), radius);
        }
        panic!("did not follow {stage:?} route from {from} to {to}");
    }

    #[test]
    fn campus_mall_terrace_and_stadium_connect_with_boss_clearance() {
        clear_route(Stage::Campus, vec2(1149., 1328.), vec2(2119., 1363.), 30.);
        clear_route(Stage::Campus, CAMPUS_SPAWN, vec2(1512., 1160.), 30.);
        clear_route(Stage::Campus, vec2(2119., 1363.), vec2(2519., 736.), 30.);
    }

    #[test]
    fn downtown_main_street_and_kamiaken_bridge_connect() {
        clear_route(Stage::Downtown, DOWNTOWN_SPAWN, vec2(2475., 1450.), 30.);
        clear_route(Stage::Downtown, DOWNTOWN_SPAWN, vec2(1403., 548.), 30.);
    }

    #[test]
    fn mapped_footprints_block_swept_combat_and_movement() {
        let obstacles = Stage::Campus.obstacles_for_size(SIZE * 1.5);
        let terrain = Terrain::from_scenery(&obstacles).unwrap();
        let start = CAMPUS_SPAWN * 1.5;
        let library = vec2(1334., 1006.) * 1.5;
        let skylight = vec2(1543.6, 1112.8) * 1.5;
        assert!(collision::blocked_segment(start, library, 2., &obstacles));
        assert!(!terrain.clear(skylight, 0.));
        let end = collision::slide(start, library - start, 13., &obstacles);
        assert!(terrain.clear(end, 13.));
        assert!(end.distance(library) > 30.);
    }
}
