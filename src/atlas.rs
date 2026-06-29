use std::{collections::HashMap, error::Error, mem};

use sdl2::{pixels::{Color, PixelFormatEnum}, rect::Rect, render::{Canvas, Texture}, ttf::Font, video::Window};

pub struct Atlas<'ttf_module, 'rwops> {
    pub font: Font<'ttf_module, 'rwops>,
    texture: Texture,
    small_index: [Glyph; u8::MAX as usize + 1],
    big_index: HashMap<char, Glyph>,
    available: (i32, i32),
    line_height: u32,
}

impl<'ttf_module, 'rwops> Atlas<'ttf_module, 'rwops> {
    pub fn new(canvas: &mut Canvas<Window>, font: Font<'ttf_module, 'rwops>) -> Result<Self, Box<dyn Error>> {
        let tc = canvas.texture_creator();

        let mut texture = tc.create_texture_target(PixelFormatEnum::RGBA32, 512, 256)?;

        texture.set_blend_mode(sdl2::render::BlendMode::Blend);
        
        canvas.with_texture_canvas(&mut texture, |canvas| {
            canvas.set_draw_color(Color::RGBA(255, 255, 255, 0));
            canvas.clear();
        })?;

        let mut available: (i32, i32) = (0, 0);
        let mut line_height = 0;
        let mut small_index = Vec::new();
        small_index.push(Glyph::default());

        let mut i: u8 = 1;
        while i != 0 {
            let ch = i as char;
            small_index.push(Atlas::allocate_glyph(&font, canvas, &mut texture, &mut available, &mut line_height, ch)?);
            i = i.wrapping_add(1);
        }

        Ok(Atlas {
            font,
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
        ch: char
    ) -> Result<Glyph, Box<dyn Error>> {

        let tc = canvas.texture_creator();
        let q = texture.query();
        let atlas_bb = Rect::new(0, 0, q.width, q.height);
        let size = font.size_of_char(ch)?;
        let metrics =
            match font.find_glyph_metrics(ch) {
                None => {
                    eprintln!("Warning: tried rendering atlas for unknown char `{ch}`");
                    return Ok(Glyph::default())
                },
                Some(m) => m,
            };

        let mut bb = Rect::new(available.0, available.1, size.0, size.1);

        if size.0 == 0 {
            return Ok(Glyph::default());
        }

        if !atlas_bb.contains_rect(bb) {
            *available = (0, available.1+*line_height as i32);
            *line_height = 0;
            bb = Rect::new(available.0, available.1, size.0, size.1);

            if !atlas_bb.contains_rect(bb) {
                let tc = canvas.texture_creator();
                let mut old_texture = tc.create_texture_target(PixelFormatEnum::RGBA32, q.width, 2*q.height)?;
                mem::swap(&mut old_texture, texture);

                texture.set_blend_mode(sdl2::render::BlendMode::Blend);
        
                canvas.with_texture_canvas(texture, |canvas| {
                    canvas.set_draw_color(Color::RGBA(255, 255, 255, 0));
                    canvas.clear();
                    let _ = canvas.copy(&old_texture, None, Some(atlas_bb));
                })?;
            }
        }
        
        let ch_surface = font
            .render_char(ch)
            .blended(Color::RGB(255, 255, 255))?;

        let ch_texture = tc
            .create_texture_from_surface(&ch_surface)?;
        
        canvas.with_texture_canvas(texture, |canvas| {
            let _ = canvas.copy(&ch_texture, None, Some(bb));
        })?;

        available.0 += size.0 as i32;
        *line_height = (*line_height).max(size.1);

        Ok(Glyph { rect: bb, advance: metrics.advance })
    }

    pub fn get_or_allocate_glyph(&mut self, canvas: &mut Canvas<Window>, ch: char) -> Glyph {
        if let Some(gl) = self.big_index.get(&ch) {
            return *gl;
        }

        let gl = Atlas::allocate_glyph(
            &self.font,
            canvas,
            &mut self.texture,
            &mut self.available,
            &mut self.line_height,
            ch
        ).expect("please don't fail");

        self.big_index.insert(ch, gl);

        gl
    }

    pub fn render_char(&mut self, canvas: &mut Canvas<Window>, ch: char, pos: (i32, i32)) -> (Rect, Glyph) {
        let glyph =
            if TryInto::<u8>::try_into(ch).is_ok() { self.small_index[ch as usize] }
            else { self.get_or_allocate_glyph(canvas, ch) };

        let out_rect = Rect::new(pos.0, pos.1 - glyph.rect.height() as i32 + self.font.height(), glyph.rect.width(), glyph.rect.height());
        let _ = canvas.copy(&self.texture, Some(glyph.rect), Some(out_rect));
        
        (out_rect, glyph)   
    }

    pub fn set_color(&mut self, color: Color) {
        self.texture.set_color_mod(color.r, color.g, color.b);
        self.texture.set_alpha_mod(color.a);
    }

    pub fn debug_render_atlas(&self, canvas: &mut Canvas<Window>) -> Result<(), String> {
        let q = self.texture.query();
        canvas.copy(&self.texture, None, Rect::new(0, 0, q.width, q.height))
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Glyph {
    pub rect: Rect,
    pub advance: i32,
}

impl Default for Glyph {
    fn default() -> Self {
        Self { rect: Rect::new(0, 0, 0, 0), advance: Default::default() }
    }
}
