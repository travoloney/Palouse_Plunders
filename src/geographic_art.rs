use crate::game::stage::Stage;
use macroquad::prelude::*;
use std::{cell::RefCell, rc::Rc};

thread_local! {
    static TEXTURES: RefCell<[Option<Rc<Texture2D>>; 2]> = const { RefCell::new([None, None]) };
}

fn texture(stage: Stage) -> Rc<Texture2D> {
    let (index, bytes): (usize, &[u8]) = match stage {
        Stage::Campus => (0, include_bytes!("../assets/maps/campus.png")),
        Stage::Downtown => (1, include_bytes!("../assets/maps/downtown.png")),
        Stage::Fields => unreachable!("fields use procedural terrain"),
    };
    TEXTURES.with(|cache| {
        cache.borrow_mut()[index]
            .get_or_insert_with(|| {
                let texture = Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png));
                texture.set_filter(FilterMode::Linear);
                Rc::new(texture)
            })
            .clone()
    })
}

pub fn draw(stage: Stage) {
    let texture = texture(stage);
    draw_texture(&texture, 0., 0., WHITE);
}

pub fn preview(stage: Stage, bounds: Rect) {
    let texture = texture(stage);
    let source = match stage {
        Stage::Campus => Rect::new(1050., 570., 1720., 562.),
        Stage::Downtown => Rect::new(820., 820., 1450., 473.),
        Stage::Fields => unreachable!("fields use procedural terrain"),
    };
    draw_texture_ex(
        &texture,
        bounds.x,
        bounds.y,
        WHITE,
        DrawTextureParams {
            source: Some(source),
            dest_size: Some(bounds.size()),
            ..Default::default()
        },
    );
}

pub fn release() {
    TEXTURES.with(|cache| *cache.borrow_mut() = [None, None]);
}
