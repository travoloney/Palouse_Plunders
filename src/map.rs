use macroquad::prelude::{Rect, Vec2};

#[derive(Debug)]
pub struct WorldMap {
    size: Vec2,
    stage: super::stage::Stage,
}

impl Default for WorldMap {
    fn default() -> Self {
        Self {
            size: Vec2::new(1600.0, 1200.0),
            stage: super::stage::Stage::Fields,
        }
    }
}

impl WorldMap {
    pub fn new(stage: super::stage::Stage) -> Self {
        Self {
            size: Vec2::new(3200.0, 2400.0) * stage.layout_scale(),
            stage,
        }
    }
    pub fn stage(&self) -> super::stage::Stage {
        self.stage
    }
    pub fn obstacles(&self) -> Vec<super::environment::Scenery> {
        self.stage.obstacles_for_size(self.size)
    }
    pub fn layout_scale(&self) -> f32 {
        if self.stage == super::stage::Stage::Fields {
            1.
        } else {
            self.size.x / 3200.
        }
    }
    pub fn size(&self) -> Vec2 {
        self.size
    }

    pub fn overview_rect(&self, viewport: Vec2) -> Rect {
        let viewport = viewport.max(Vec2::ONE);
        let scale = (self.size.x / viewport.x).max(self.size.y / viewport.y);
        let display = viewport * scale;
        let origin = (self.size - display) * 0.5;
        Rect::new(origin.x, origin.y, display.x, display.y)
    }
    pub fn follow_rect(&self, player: Vec2, viewport: Vec2) -> Rect {
        let overview = self.overview_rect(viewport);
        let display = Vec2::new(overview.w, overview.h) * (800.0 / self.size.x);
        let available = self.size - display;
        let origin = (player - display * 0.5).clamp(Vec2::ZERO, available.max(Vec2::ZERO))
            + available.min(Vec2::ZERO) * 0.5;
        Rect::new(origin.x, origin.y, display.x, display.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_map_has_fixed_world_dimensions() {
        let map = WorldMap::default();
        assert_eq!(map.size(), Vec2::new(1600.0, 1200.0));
        let view = map.overview_rect(Vec2::new(800.0, 600.0));
        assert_eq!((view.x, view.y, view.w, view.h), (0.0, 0.0, 1600.0, 1200.0));
    }

    #[test]
    fn overview_fits_wide_and_tall_windows_without_stretching() {
        let map = WorldMap::default();
        for viewport in [Vec2::new(1200.0, 600.0), Vec2::new(400.0, 800.0)] {
            let view = map.overview_rect(viewport);
            assert!(view.x <= 0.0 && view.y <= 0.0);
            assert!(view.x + view.w >= map.size().x);
            assert!(view.y + view.h >= map.size().y);
            assert!((view.w / view.h - viewport.x / viewport.y).abs() < 0.001);
            assert!((view.x + view.w * 0.5 - map.size().x * 0.5).abs() < 0.001);
            assert!((view.y + view.h * 0.5 - map.size().y * 0.5).abs() < 0.001);
        }
    }

    #[test]
    fn overview_handles_zero_sized_viewport() {
        let map = WorldMap::default();
        let view = map.overview_rect(Vec2::ZERO);
        assert!(view.w.is_finite() && view.h.is_finite());
        assert!(view.w >= map.size().x && view.h >= map.size().y);
    }

    #[test]
    fn camera_centers_on_player_and_tracks_movement() {
        let map = WorldMap::default();
        let viewport = Vec2::new(800.0, 600.0);
        let view = map.follow_rect(Vec2::new(800.0, 600.0), viewport);
        assert_eq!(
            (view.x, view.y, view.w, view.h),
            (400.0, 300.0, 800.0, 600.0)
        );
        let moved = map.follow_rect(Vec2::new(900.0, 500.0), viewport);
        assert_eq!((moved.x, moved.y), (500.0, 200.0));
    }

    #[test]
    fn camera_stops_at_world_edges() {
        let map = WorldMap::default();
        let viewport = Vec2::new(800.0, 600.0);
        let first = map.follow_rect(Vec2::ZERO, viewport);
        assert_eq!((first.x, first.y), (0.0, 0.0));
        let last = map.follow_rect(map.size(), viewport);
        assert_eq!((last.x + last.w, last.y + last.h), (1600.0, 1200.0));
    }

    #[test]
    fn camera_preserves_aspect_and_centers_an_oversized_axis() {
        let map = WorldMap::default();
        let wide = map.follow_rect(Vec2::ZERO, Vec2::new(1200.0, 600.0));
        assert_eq!((wide.x, wide.y, wide.w, wide.h), (0.0, 0.0, 1200.0, 600.0));
        let tall = map.follow_rect(Vec2::ZERO, Vec2::new(400.0, 800.0));
        assert_eq!(
            (tall.x, tall.y, tall.w, tall.h),
            (0.0, -200.0, 800.0, 1600.0)
        );
        let far = map.follow_rect(map.size(), Vec2::new(400.0, 800.0));
        assert_eq!((far.x, far.y), (800.0, -200.0));
    }

    #[test]
    fn camera_handles_zero_sized_viewport() {
        let map = WorldMap::default();
        let view = map.follow_rect(Vec2::ZERO, Vec2::ZERO);
        assert!(view.x.is_finite() && view.y.is_finite());
        assert!(view.w.is_finite() && view.h.is_finite());
        assert!(view.w > 0.0 && view.h > 0.0);
    }
}
