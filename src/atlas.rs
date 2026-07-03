use std::{collections::HashMap, error::Error, mem};

use sdl2::{pixels::{Color, PixelFormatEnum}, rect::Rect, render::{Canvas, Texture}, ttf::Font, video::Window};

const SELECTED_COLOR: Color = Color::RGB(81, 84, 88);

pub struct Atlas {
    pub font: Font<'static, 'static>,
    texture: Texture,
    small_index: [Glyph; u8::MAX as usize + 1],
    big_index: HashMap<char, Glyph>,
    available: (i32, i32),
    line_height: u32,
}

impl Atlas {
    pub fn new(canvas: &mut Canvas<Window>, font: Font<'static, 'static>) -> Result<Self, Box<dyn Error>> {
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
        font: &Font,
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

        let offset_y = - (bb.height() as i32) + font.height();

        Ok(Glyph { rect: bb, advance: metrics.advance, offset_y })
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

        let out_rect = Rect::new(pos.0, pos.1 + glyph.offset_y, glyph.rect.width(), glyph.rect.height());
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
    pub offset_y: i32,
}

impl Default for Glyph {
    fn default() -> Self {
        Self { rect: Rect::new(0, 0, 0, 0), advance: 0, offset_y: 0 }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Pos {
    pub line: i64,
    pub col: i64,
}

impl PartialEq<(usize, usize)> for Pos {
    fn eq(&self, other: &(usize, usize)) -> bool {
        (self.line == other.0 as i64) && (self.col == other.1 as i64)
    }
}

pub fn render_line(
        canvas: &mut Canvas<Window>,
        canvas_size: (u32, u32),
        atlas: &mut Atlas,
        pos: (i32, i32),
        line_index: usize,
        line: &[char],
        sel_start: Pos,
        sel_end: Pos,
        line_spacing: u32, // TODO: compute line spacing instead
        base_col: i64,
    ) -> Result<bool, String>
{
    fn render_selection(
        canvas: &mut Canvas<Window>,
        canvas_size: (u32, u32),
        atlas: &mut Atlas,
        mut pos: (i32, i32),
        line_index: usize,
        line: &[char],
        sel_start: Pos,
        sel_end: Pos,
        line_spacing: u32, // TODO: compute line spacing instead
        base_col: i64,
    ) -> Result<(), String> {
        let mut sel_start_pos = pos;
        let mut draw_sel_box = false;
        let mut sel_end_pos = None;

        if sel_start == (line_index, 0) {
            draw_sel_box = true;
        }

        if sel_end == (line_index, 0) {
            draw_sel_box = true;
            sel_end_pos = Some(pos);
        }

        for (col, ch) in line.iter().enumerate() {
            let col = col + base_col as usize;
            if pos.0 > canvas_size.0 as i32 {
                break;
            }
            pos.0 += atlas.get_or_allocate_glyph(canvas, *ch).advance;

            if sel_start == (line_index, col+1) {
                draw_sel_box = true;
                sel_start_pos = pos;

            }

            if sel_end == (line_index, col+1) {
                draw_sel_box = true;
                sel_end_pos = Some(pos);
            }

        }

        if draw_sel_box || (
            sel_start != sel_end
         && sel_start.line <= (line_index as i64)
         && (line_index as i64) <= sel_end.line
         && (sel_start.line != (line_index as i64) || base_col >= sel_start.col)
         && (sel_end.line != (line_index as i64) || base_col < sel_end.col)
        ) {
            let sel_end_pos = sel_end_pos.unwrap_or_else(|| (pos.0+atlas.get_or_allocate_glyph(canvas, ' ').advance, pos.1)); 
            let w = sel_end_pos.0 - sel_start_pos.0;
            let h = line_spacing;
            canvas.set_draw_color(SELECTED_COLOR);
            canvas.fill_rect(Rect::new(sel_start_pos.0, sel_start_pos.1, w as u32, h as u32))?;
        }
        
        Ok(())
    }

    fn render_text(
        canvas: &mut Canvas<Window>,
        canvas_size: (u32, u32),
        atlas: &mut Atlas,
        mut pos: (i32, i32),
        line: &[char],
    ) -> Result<(), String> {
        for ch in line.iter() {
            if pos.0 > canvas_size.0 as i32 {
                break;
            }
            let (_, glyph) = atlas.render_char(canvas, *ch, pos);
            pos.0 += glyph.advance;
        }

        Ok(())
    }

    if pos.1 > canvas_size.1 as i32 {
        return Ok(true);
    }

    render_selection(canvas, canvas_size, atlas, pos, line_index, line, sel_start, sel_end, line_spacing, base_col)?;
    render_text(canvas, canvas_size, atlas, pos, line)?;

    Ok(false)
}

pub fn get_cursor_x(
        canvas: &mut Canvas<Window>,
        canvas_size: (u32, u32),
        atlas: &mut Atlas,
        cursor: Pos,
        line: &[char],
        base_col: i64,
    ) -> Option<i32>
{
    if cursor.col < base_col {
        return None;
    }
    
    if cursor.col == base_col {
        return Some(0);
    }

    let mut pos = 0;
    for (col, ch) in line.iter().enumerate() {
        let col = col + base_col as usize;

        if pos > canvas_size.0 as i32 {
            break;
        }
        let glyph = atlas.get_or_allocate_glyph(canvas, *ch);
        pos += glyph.advance;

        if cursor.col == (col as i64)+1 {
            return Some(pos);
        }
    }

    return None;
}