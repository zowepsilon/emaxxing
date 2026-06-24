use std::{collections::HashMap, error::Error};

use sdl2::{pixels::{Color, PixelFormatEnum}, rect::Rect, render::{Canvas, Texture}, surface::Surface, ttf::Font, video::Window};

const WHITE: Color = Color::RGB(255, 255, 255);


pub struct Atlas {
    pub texture: Texture,
    pub small_index: [Glyph; u8::MAX as usize + 1],
    pub big_index: HashMap<char, Glyph>,
}

impl Atlas {
    pub fn new(canvas: &mut Canvas<Window>, font: &Font<'_, '_>) -> Result<Atlas, Box<dyn Error>> {
        let tc = canvas.texture_creator();
        let mut texture = tc.create_texture_target(PixelFormatEnum::RGBA32, 2048, 2048)?;
        let atlas_bb = Rect::new(0, 0, texture.query().width, texture.query().height);
        

        let mut available: (i32, i32) = (0, 0);
        let mut small_index = Vec::new();
        small_index.push(Glyph { rect: Rect::new(0, 0, 0, 0) });

        for i in 1..=u8::MAX {
            let ch = i as char;
            let size = font.size_of_char(ch)?;
            let bb = Rect::new(available.0, available.1, size.0, size.1);

            if size.0 == 0 {
                small_index.push(Glyph { rect: bb });
                continue;
            }

            if false && !atlas_bb.contains_rect(bb) {
                todo!("resize atlas");
            }
            
            let ch_surface = font
                .render_char(ch)
                .blended(WHITE)?;

            let ch_texture = tc
                .create_texture_from_surface(&ch_surface)?;
            
            canvas.with_texture_canvas(&mut texture, |canvas| {
                canvas.copy(&ch_texture, None, Some(bb));
            });
            available.0 += size.0 as i32;

            small_index.push(Glyph { rect: bb });
        }

        Ok(Atlas {
            texture,
            small_index: small_index.try_into().unwrap(),
            big_index: HashMap::new(),
        })
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Glyph {
    pub rect: Rect,
}