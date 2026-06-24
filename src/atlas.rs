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
        texture.set_blend_mode(sdl2::render::BlendMode::None);
        let atlas_bb = Rect::new(0, 0, texture.query().width, texture.query().height);

        canvas.with_texture_canvas(&mut texture, |canvas| {
            canvas.set_draw_color(Color::RGBA(0, 0, 0, 255));
            canvas.clear();
        });
        

        let mut available: (i32, i32) = (0, 0);
        let mut line_height = 0;
        let mut small_index = Vec::new();
        small_index.push(Glyph { rect: Rect::new(0, 0, 0, 0) });

        let mut i: u8 = 1;
        while i != 0 {
            let ch = i as char;
            let size = font.size_of_char(ch)?;
            let bb = Rect::new(available.0, available.1, size.0, size.1);

            if size.0 == 0 {
                small_index.push(Glyph { rect: bb });
                i += 1;
                continue;
            }

            if !atlas_bb.contains_rect(bb) {
                available = (0, available.1+line_height as i32);
                let bb = Rect::new(available.0, available.1, size.0, size.1);
                if !atlas_bb.contains_rect(bb) { todo!("handle that too") }
                continue;
            }
            
            let ch_surface = font
                .render_char(ch)
                .shaded(WHITE, Color::RGB(0, 0, 0))?;

            let ch_texture = tc
                .create_texture_from_surface(&ch_surface)?;
            
            canvas.with_texture_canvas(&mut texture, |canvas| {
                canvas.copy(&ch_texture, None, Some(bb));
            });

            available.0 += size.0 as i32;
            line_height = line_height.max(size.1);

            small_index.push(Glyph { rect: bb });
            i = i.wrapping_add(1);
        }

        Ok(Atlas {
            texture,
            small_index: small_index.try_into().unwrap(),
            big_index: HashMap::new(),
        })
    }

    pub fn render_char(&mut self, canvas: &mut Canvas<Window>, ch: char, pos: (i32, i32)) -> u32 {
        let glyph = self.small_index[ch as usize];
        canvas.copy(&self.texture, Some(glyph.rect), Some(Rect::new(pos.0, pos.1, glyph.rect.width(), glyph.rect.height())));

        glyph.rect.width()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Glyph {
    pub rect: Rect,
}