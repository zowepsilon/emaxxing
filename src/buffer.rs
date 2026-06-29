use sdl2::{event::Event, keyboard::{Mod, Scancode}, pixels::Color, rect::Rect, render::Canvas, ttf::Font, video::Window};

use crate::atlas::Atlas;

const TEXT_COLOR: Color = Color::RGB(240, 240, 240);
const CURSOR_COLOR: Color = Color::RGB(255, 255, 255);
const BG_COLOR: Color = Color::RGB(41, 44, 48);
const SELECTED_COLOR: Color = Color::RGB(81, 84, 88);

pub struct Buffer {
    buffer: Vec<Vec<char>>,
    position: Pos,
    cursor: Pos,
    virtual_cursor_column: i64,
    selection_end: Pos,

    line_spacing: u32,
    column_spacing: u32,
}

impl Buffer {
    fn move_cursor(&mut self, line: i64, col: i64, select: bool) {
        let mut line = 0.max(line) as usize;
        let mut col = 0.max(col) as usize;
        line = line.min(self.buffer.len()-1);
        col = col.min(self.buffer[line].len());
        
        let line = line as i64;
        let col = col as i64;
        
        self.cursor = Pos { line, col };

        if !select {
            self.selection_end = self.cursor;
        }
    }

    fn insert(&mut self, s: &str) {
        let line = &mut self.buffer[self.cursor.line as usize];

        for c in s.chars() {
            line.insert(self.cursor.col as usize, c);
        }
        
        self.move_cursor(self.cursor.line, self.cursor.col+1, false);
        self.virtual_cursor_column = self.cursor.col;
    }

    fn new_line(&mut self) {
        let line_content: String = self.buffer[self.cursor.line as usize].drain(self.cursor.col as usize..).collect();

        let indent = self.current_indent();
        let mut prefix = vec![' '; indent];
        prefix.extend(line_content.chars());
        self.buffer.insert(self.cursor.line as usize + 1, prefix);

        self.move_cursor(self.cursor.line+1, indent as i64, false);
        self.virtual_cursor_column = self.cursor.col;
    }

    fn remove(&mut self) {
        if self.cursor.col == 0 {
            if self.buffer.len() == 1 { return; }
            if self.cursor.line == 0 { return; }

            let line_content = self.buffer.remove(self.cursor.line as usize);
            let previous_line_i = (self.cursor.line as usize).saturating_sub(1);

            let previous_line = &mut self.buffer[previous_line_i];
            let new_col = previous_line.len();
            previous_line.extend(line_content);

            self.move_cursor(previous_line_i as i64, new_col as i64, false);
            self.virtual_cursor_column = self.cursor.col;
        } else {
            let previous_col = (self.cursor.col as usize).saturating_sub(1);
            self.buffer[self.cursor.line as usize].remove(previous_col);
            self.move_cursor(self.cursor.line, previous_col as i64, false);
            self.virtual_cursor_column = self.cursor.col;
        }
    }

    fn move_pos_relative(&mut self, dx: i64, dy: i64) {
        self.position = Pos {
            line: (self.position.line - dy).clamp(0, self.buffer.len() as i64 - 1),
            col: (self.position.col - dx).max(0),
        };
    }

    fn current_indent(&self) -> usize {
        let line= &self.buffer[self.cursor.line as usize];

        (0..line.len()).find(|i| !line[*i].is_whitespace()).unwrap_or(line.len())
    }
}

fn render_line(
        canvas: &mut Canvas<Window>,
        canvas_size: (u32, u32),
        atlas: &mut Atlas,
        pos: (i32, i32),
        cursor: Pos,
        cursor_pos: &mut (i32, i32),
        line_index: usize,
        line: &[char],
        sel_start: Pos,
        sel_end: Pos,
        line_spacing: u32, // TODO: compute line spacing instead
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
            if pos.0 > canvas_size.0 as i32 {
                break;
            }
            let out_rect = atlas.rect_of_char(canvas, *ch, pos);
            pos.0 += out_rect.width() as i32;

            if sel_start == (line_index, col+1) {
                draw_sel_box = true;
                sel_start_pos = pos;

            }

            if sel_end == (line_index, col+1) {
                draw_sel_box = true;
                sel_end_pos = Some(pos);
            }

        }

        if draw_sel_box || (sel_start.line <= (line_index as i64) && (line_index as i64) <= sel_end.line) {
            let sel_end_pos = sel_end_pos.unwrap_or(pos);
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
        cursor: Pos,
        cursor_pos: &mut (i32, i32),
        line_index: usize,
        line: &[char],
    ) -> Result<(), String> {
        if cursor == (line_index, 0) {
            *cursor_pos = pos;
        }

        for (col, ch) in line.iter().enumerate() {
            if pos.0 > canvas_size.0 as i32 {
                break;
            }
            let out_rect = atlas.render_char(canvas, *ch, pos);
            pos.0 += out_rect.width() as i32;

            if cursor == (line_index, col+1) {
                *cursor_pos = pos;
            }
        }

        Ok(())
    }

    if pos.1 > canvas_size.1 as i32 {
        return Ok(true);
    }

    render_selection(canvas, canvas_size, atlas, pos, line_index, line, sel_start, sel_end, line_spacing)?;
    render_text(canvas, canvas_size, atlas, pos, cursor, cursor_pos, line_index, line)?;

    Ok(false)
}

impl Buffer {
    pub fn render_lines(&mut self, canvas: &mut Canvas<Window>, atlas: &mut Atlas) -> Result<(), String> {
        let mut base_y: i32 = 0;
        let mut line_index = self.position.line as usize;
        let mut cursor_pos = (-10, 0);
        let canvas_size = canvas.output_size()?;

        let (sel_start, sel_end) = (self.cursor.min(self.selection_end), self.cursor.max(self.selection_end));

        canvas.set_draw_color(BG_COLOR);
        canvas.fill_rect(None)?;

        atlas.set_color(TEXT_COLOR);

        while let Some(line) = self.buffer.get(line_index) {
            let pos = (-(self.position.col as i32 * self.column_spacing as i32), base_y);

            render_line(
                canvas,
                canvas_size,
                atlas,
                pos,
                self.cursor,
                &mut cursor_pos,
                line_index,
                &line,
                sel_start,
                sel_end,
                self.line_spacing,
            )?;

            base_y += self.line_spacing as i32;
            line_index += 1;
        }

        canvas.set_draw_color(CURSOR_COLOR);
        canvas.fill_rect(Some( Rect::new(cursor_pos.0, cursor_pos.1, 2, self.line_spacing as u32)))?;

        Ok(())
    }

    pub fn process_event(&mut self, event: Event) {
        match event {
            Event::TextInput {text, ..} => self.insert(&text),
            Event::KeyDown {scancode: Some(Scancode::Backspace), ..} => {
                self.remove();
            },
            Event::KeyDown {scancode: Some(Scancode::Return), ..} => {
                self.new_line();
            },
            Event::KeyDown {scancode: Some(Scancode::Up), keymod, ..} => {
                let select = keymod.contains(Mod::LSHIFTMOD) || keymod.contains(Mod::RSHIFTMOD);

                self.move_cursor(self.cursor.line-1, self.virtual_cursor_column, select);
            },
            Event::KeyDown {scancode: Some(Scancode::Down), keymod, ..} => {
                let select = keymod.contains(Mod::LSHIFTMOD) || keymod.contains(Mod::RSHIFTMOD);
                self.move_cursor(self.cursor.line+1, self.virtual_cursor_column, select);
            },
            Event::KeyDown {scancode: Some(Scancode::Left), keymod, ..} => {
                let select = keymod.contains(Mod::LSHIFTMOD) || keymod.contains(Mod::RSHIFTMOD);

                self.move_cursor(self.cursor.line, self.cursor.col-1, select);
                self.virtual_cursor_column = self.cursor.col;
            },
            Event::KeyDown {scancode: Some(Scancode::Right), keymod, ..} => {
                let select = keymod.contains(Mod::LSHIFTMOD) || keymod.contains(Mod::RSHIFTMOD);
            
                self.move_cursor(self.cursor.line, self.cursor.col+1, select);
                self.virtual_cursor_column = self.cursor.col;
            },
            Event::MouseWheel {x, y, ..} => {
                self.move_pos_relative(x as i64, y as i64);
            },
            _ => (),
        }
    }
}

impl Buffer {
    pub fn empty(font: &Font) -> Buffer {
        let line_spacing = font.recommended_line_spacing() as u32;
        let column_spacing = font.size_of_char('A').unwrap().0;

        Buffer {
            buffer: vec![Vec::new()],
            position: Pos::default(),
            cursor: Pos::default(),
            virtual_cursor_column: 0,
            selection_end: Pos::default(),
            line_spacing,
            column_spacing,
        }
    }

    pub fn from_string(font: &Font, content: &str) -> Buffer {
        let mut buf = Buffer::empty(font);
        buf.buffer = content.split('\n').map(|line| line.chars().collect()).collect();
        
        buf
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