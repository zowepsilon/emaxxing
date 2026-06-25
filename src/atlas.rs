use std::{collections::HashMap, error::Error, mem};

use sdl2::{pixels::{Color, PixelFormatEnum}, rect::Rect, render::{Canvas, Texture}, ttf::Font, video::Window};

pub struct Atlas<'ttf_module, 'rwops> {
    pub font: Font<'ttf_module, 'rwops>,
    fg: Color,
    bg: Color,
    pub texture: Texture,
    pub small_index: [Glyph; u8::MAX as usize + 1],
    pub big_index: HashMap<char, Glyph>,
    available: (i32, i32),
    line_height: u32,
}

impl<'ttf_module, 'rwops> Atlas<'ttf_module, 'rwops> {
    pub fn new(canvas: &mut Canvas<Window>, font: Font<'ttf_module, 'rwops>, fg: Color, bg: Color) -> Result<Self, Box<dyn Error>> {
        let tc = canvas.texture_creator();

        let mut texture = tc.create_texture_target(PixelFormatEnum::RGBA32, 512, 168)?;
        texture.set_blend_mode(sdl2::render::BlendMode::None);

        canvas.with_texture_canvas(&mut texture, |canvas| {
            canvas.set_draw_color(bg);
            canvas.clear();
        })?;
        
        let mut available: (i32, i32) = (0, 0);
        let mut line_height = 0;
        let mut small_index = Vec::new();
        small_index.push(Glyph { rect: Rect::new(0, 0, 0, 0) });

        let mut i: u8 = 1;
        while i != 0 {
            let ch = i as char;
            small_index.push(Atlas::allocate_glyph(&font, canvas, &mut texture, &mut available, &mut line_height, fg, bg, ch)?);
            i = i.wrapping_add(1);
        }

        Ok(Atlas {
            font,
            fg,
            bg,
            texture,
            small_index: small_index.try_into().unwrap(),
            big_index: HashMap::new(),
            available,
            line_height,
        })
    }

    fn allocate_glyph(
        font: &Font<'ttf_module, 'rwops>,
        canvas: &mut Canvas<Window>,
        texture: &mut Texture,
        available: &mut (i32, i32),
        line_height: &mut u32,
        fg: Color,
        bg: Color,
        ch: char
    ) -> Result<Glyph, Box<dyn Error>> {

        let tc = canvas.texture_creator();
        let q = texture.query();
        let atlas_bb = Rect::new(0, 0, q.width, q.height);
        let size = font.size_of_char(ch)?;
        let mut bb = Rect::new(available.0, available.1, size.0, size.1);

        if size.0 == 0 {
            return Ok(Glyph { rect: bb });
        }

        if !atlas_bb.contains_rect(bb) {
            *available = (0, available.1+*line_height as i32);
            *line_height = 0;
            bb = Rect::new(available.0, available.1, size.0, size.1);

            if !atlas_bb.contains_rect(bb) {
                let tc = canvas.texture_creator();
                let mut old_texture = tc.create_texture_target(PixelFormatEnum::RGBA32, q.width, 2*q.height)?;
                mem::swap(&mut old_texture, texture);

                canvas.with_texture_canvas(texture, |canvas| {
                    let _ = canvas.copy(&old_texture, None, Some(atlas_bb));
                })?;
            }
        }
        
        let ch_surface = font
            .render_char(ch)
            .shaded(fg, bg)?;

        let ch_texture = tc
            .create_texture_from_surface(&ch_surface)?;
        
        canvas.with_texture_canvas(texture, |canvas| {
            let _ = canvas.copy(&ch_texture, None, Some(bb));
        })?;

        available.0 += size.0 as i32;
        *line_height = (*line_height).max(size.1);

        Ok(Glyph { rect: bb })
    }

    fn get_or_allocate_glyph(&mut self, canvas: &mut Canvas<Window>, ch: char) -> Glyph {
        if let Some(gl) = self.big_index.get(&ch) {
            return *gl;
        }

        let gl = Atlas::allocate_glyph(
            &self.font,
            canvas,
            &mut self.texture,
            &mut self.available,
            &mut self.line_height,
            self.fg,
            self.bg,
            ch
        ).expect("please don't fail");

        self.big_index.insert(ch, gl);

        gl
    }

    pub fn render_char(&mut self, canvas: &mut Canvas<Window>, ch: char, pos: (i32, i32)) -> u32 {
        let glyph =
            if TryInto::<u8>::try_into(ch).is_ok() { self.small_index[ch as usize] }
            else { self.get_or_allocate_glyph(canvas, ch) };

        let _ = canvas.copy(&self.texture, Some(glyph.rect), Some(Rect::new(pos.0, pos.1, glyph.rect.width(), glyph.rect.height())));
        
        glyph.rect.width()
    }


}

#[derive(Debug, Clone, Copy)]
pub struct Glyph {
    pub rect: Rect,
}