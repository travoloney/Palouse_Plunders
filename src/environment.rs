use macroquad::prelude::Rect;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SceneryKind {
    Building,
    Tree,
    Bush,
    Rock,
    CampusTerrain,
    DowntownTerrain,
}

#[derive(Debug, Clone, Copy)]
pub struct Scenery {
    pub kind: SceneryKind,
    pub bounds: Rect,
}

const fn scenery(kind: SceneryKind, x: f32, y: f32, w: f32, h: f32) -> Scenery {
    Scenery {
        kind,
        bounds: Rect { x, y, w, h },
    }
}

pub const FIELD_EDGES: [f32; 6] = [0.0, 210.0, 420.0, 660.0, 910.0, 1200.0];
pub const ROAD_HALF_WIDTH: f32 = 32.0;

pub fn field_edge(base: f32, x: f32) -> f32 {
    if base == 0.0 || base == 1200.0 {
        return base;
    }
    base + 55.0 * (x / 235.0 + base / 310.0).sin() + 30.0 * (x / 115.0 - base / 180.0).sin()
}

pub fn road_y(x: f32) -> f32 {
    let offset = x - 800.0;
    600.0 + 65.0 * (offset / 240.0).sin() + 24.0 * (offset / 110.0).sin()
}

pub const SCENERY: [Scenery; 12] = [
    scenery(SceneryKind::Building, 1110.0, 445.0, 116.0, 72.0),
    scenery(SceneryKind::Building, 1248.0, 460.0, 78.0, 52.0),
    scenery(SceneryKind::Tree, 1060.0, 420.0, 44.0, 44.0),
    scenery(SceneryKind::Tree, 1270.0, 395.0, 50.0, 50.0),
    scenery(SceneryKind::Tree, 1340.0, 455.0, 48.0, 48.0),
    scenery(SceneryKind::Tree, 280.0, 275.0, 52.0, 52.0),
    scenery(SceneryKind::Tree, 420.0, 905.0, 50.0, 50.0),
    scenery(SceneryKind::Bush, 320.0, 340.0, 30.0, 22.0),
    scenery(SceneryKind::Bush, 472.0, 950.0, 28.0, 20.0),
    scenery(SceneryKind::Rock, 180.0, 810.0, 34.0, 25.0),
    scenery(SceneryKind::Rock, 950.0, 230.0, 30.0, 22.0),
    scenery(SceneryKind::Rock, 1450.0, 1000.0, 40.0, 28.0),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::map::WorldMap;

    #[test]
    fn field_contours_cover_world_without_crossing() {
        let size = WorldMap::default().size();
        for x in 0..=size.x as u32 {
            assert_eq!(field_edge(FIELD_EDGES[0], x as f32), 0.0);
            assert_eq!(field_edge(FIELD_EDGES[5], x as f32), size.y);
            for edges in FIELD_EDGES.windows(2) {
                assert!(field_edge(edges[0], x as f32) < field_edge(edges[1], x as f32));
            }
        }
        assert_ne!(field_edge(420.0, 0.0), field_edge(420.0, 400.0));
    }

    #[test]
    fn scenery_is_inside_world_and_does_not_overlap() {
        let size = WorldMap::default().size();
        for (i, object) in SCENERY.iter().enumerate() {
            let a = object.bounds;
            assert!(a.w > 0.0 && a.h > 0.0 && a.x >= 0.0 && a.y >= 0.0);
            assert!(a.x + a.w <= size.x && a.y + a.h <= size.y);
            for other in &SCENERY[i + 1..] {
                let b = other.bounds;
                assert!(
                    a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y
                );
            }
        }
    }

    #[test]
    fn winding_road_and_spawn_remain_clear() {
        let size = WorldMap::default().size();
        assert_eq!(road_y(size.x * 0.5), size.y * 0.5);
        assert_ne!(road_y(400.0), road_y(800.0));
        for x in 0..=size.x as u32 {
            let x = x as f32;
            let y = road_y(x);
            assert!(y - ROAD_HALF_WIDTH >= 0.0 && y + ROAD_HALF_WIDTH <= size.y);
            for object in SCENERY {
                let r = object.bounds;
                if x >= r.x && x <= r.x + r.w {
                    assert!(r.y + r.h < y - ROAD_HALF_WIDTH || r.y > y + ROAD_HALF_WIDTH);
                }
            }
        }
    }
}
