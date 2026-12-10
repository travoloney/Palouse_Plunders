use super::{environment::Scenery, geography::Terrain};
use macroquad::prelude::{Rect, Vec2, vec2};

fn expanded(rect: Rect, radius: f32) -> Rect {
    Rect::new(
        rect.x - radius,
        rect.y - radius,
        rect.w + 2.0 * radius,
        rect.h + 2.0 * radius,
    )
}

pub(super) fn slide(start: Vec2, step: Vec2, radius: f32, scenery: &[Scenery]) -> Vec2 {
    if let Some(terrain) = Terrain::from_scenery(scenery) {
        return terrain.slide(start, step, radius);
    }
    let mut x = start.x + step.x;
    for object in scenery {
        let r = expanded(object.bounds, radius);
        if start.y > r.y && start.y < r.y + r.h {
            if step.x > 0.0 && start.x <= r.x {
                x = x.min(r.x);
            } else if step.x < 0.0 && start.x >= r.x + r.w {
                x = x.max(r.x + r.w);
            }
        }
    }
    let mut y = start.y + step.y;
    for object in scenery {
        let r = expanded(object.bounds, radius);
        if x > r.x && x < r.x + r.w {
            if step.y > 0.0 && start.y <= r.y {
                y = y.min(r.y);
            } else if step.y < 0.0 && start.y >= r.y + r.h {
                y = y.max(r.y + r.h);
            }
        }
    }
    vec2(x, y)
}

fn crosses(start: Vec2, end: Vec2, rect: Rect) -> bool {
    let delta = end - start;
    let mut enter = 0.0_f32;
    let mut exit = 1.0_f32;
    for (p, d, low, high) in [
        (start.x, delta.x, rect.x, rect.x + rect.w),
        (start.y, delta.y, rect.y, rect.y + rect.h),
    ] {
        if d.abs() < 0.00001 {
            if p <= low || p >= high {
                return false;
            }
        } else {
            let a = (low - p) / d;
            let b = (high - p) / d;
            enter = enter.max(a.min(b));
            exit = exit.min(a.max(b));
            if enter >= exit {
                return false;
            }
        }
    }
    enter < exit
}

fn waypoint(start: Vec2, target: Vec2, radius: f32, scenery: &[Scenery]) -> Vec2 {
    let Some(blocker) = scenery
        .iter()
        .map(|s| expanded(s.bounds, radius))
        .find(|r| crosses(start, target, *r))
    else {
        return target;
    };
    let r = expanded(blocker, 1.0);
    let corners = [
        vec2(r.x, r.y),
        vec2(r.x + r.w, r.y),
        vec2(r.x + r.w, r.y + r.h),
        vec2(r.x, r.y + r.h),
    ];
    let mut best = (f32::INFINITY, target);
    for a in corners {
        if start.distance_squared(a) < 0.0001 {
            continue;
        }
        if scenery
            .iter()
            .any(|s| crosses(start, a, expanded(s.bounds, radius)))
        {
            continue;
        }
        for b in corners {
            if crosses(a, b, blocker) || crosses(b, target, blocker) {
                continue;
            }
            let cost = start.distance(a) + a.distance(b) + b.distance(target);
            if cost < best.0 {
                best = (cost, a);
            }
        }
    }
    best.1
}

pub(super) fn chase_with_scenery(
    start: Vec2,
    target: Vec2,
    distance: f32,
    radius: f32,
    scenery: &[Scenery],
) -> Vec2 {
    if scenery.is_empty() {
        let offset = target - start;
        let length = offset.length();
        return if length <= distance {
            target
        } else {
            start + offset * (distance / length)
        };
    }
    let next = if let Some(terrain) = Terrain::from_scenery(scenery) {
        terrain.route(start, target, radius).unwrap_or(target)
    } else {
        waypoint(start, target, radius, scenery)
    };
    let offset = next - start;
    let length = offset.length();
    let step = if length <= distance {
        offset
    } else {
        offset.normalize_or_zero() * distance.max(0.0)
    };
    slide(start, step, radius, scenery)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::environment::SceneryKind;

    fn wall() -> [Scenery; 1] {
        [Scenery {
            kind: SceneryKind::Building,
            bounds: Rect::new(100.0, 100.0, 60.0, 60.0),
        }]
    }

    #[test]
    fn player_stops_at_obstacle_with_radius() {
        assert_eq!(
            slide(vec2(50.0, 130.0), vec2(70.0, 0.0), 13.0, &wall()),
            vec2(87.0, 130.0)
        );
    }

    #[test]
    fn large_step_cannot_tunnel_through_obstacle() {
        assert_eq!(
            slide(vec2(230.0, 130.0), vec2(-300.0, 0.0), 13.0, &wall()),
            vec2(173.0, 130.0)
        );
    }

    #[test]
    fn diagonal_movement_slides_along_obstacle() {
        assert_eq!(
            slide(vec2(87.0, 130.0), vec2(20.0, 30.0), 13.0, &wall()),
            vec2(87.0, 160.0)
        );
    }

    #[test]
    fn unobstructed_ground_is_walkable() {
        assert_eq!(
            slide(vec2(50.0, 50.0), vec2(200.0, 0.0), 13.0, &wall()),
            vec2(250.0, 50.0)
        );
    }

    #[test]
    fn enemies_can_walk_around_isolated_building() {
        let mut position = vec2(50.0, 130.0);
        let target = vec2(220.0, 130.0);
        for _ in 0..150 {
            position = chase_with_scenery(position, target, 4.0, 11.0, &wall());
            let r = expanded(wall()[0].bounds, 11.0);
            assert!(
                !(position.x > r.x
                    && position.x < r.x + r.w
                    && position.y > r.y
                    && position.y < r.y + r.h)
            );
        }
        assert!(position.distance(target) < 0.01);
    }
}

pub(super) fn blocked_segment(start: Vec2, end: Vec2, radius: f32, scenery: &[Scenery]) -> bool {
    if let Some(terrain) = Terrain::from_scenery(scenery) {
        return terrain.blocked(start, end, radius);
    }
    scenery.iter().any(|object| {
        let r = expanded(object.bounds, radius);
        let inside = |p: Vec2| p.x > r.x && p.x < r.x + r.w && p.y > r.y && p.y < r.y + r.h;
        inside(start) || inside(end) || crosses(start, end, r)
    })
}
