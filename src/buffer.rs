use std::iter;

use sdl2::{event::Event, keyboard::{Mod, Scancode}, mouse::MouseButton, pixels::Color, rect::Rect};

use crate::{RenderingContext, atlas::{self, Pos}};

const TEXT_COLOR: Color = Color::RGB(240, 240, 240);
const CURSOR_COLOR: Color = Color::RGB(255, 255, 255);
const BG_COLOR: Color = Color::RGB(41, 44, 48);

pub struct Buffer {
    buffer: Vec<Vec<char>>,
    position: Pos,
    cursor: Pos,
    virtual_cursor_column: i64,
    selection_end: Pos,

    line_spacing: u32,
    column_spacing: u32,
    pub rect: Rect,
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
        if self.cursor != self.selection_end {
            self.delete_selection();
        }

        let line = &mut self.buffer[self.cursor.line as usize];
        
        let mut len = 0;
        for (i, c) in s.chars().rev().enumerate() {
            line.insert(self.cursor.col as usize, c);
            len = i;
        }
        
        self.move_cursor(self.cursor.line, self.cursor.col+1+len as i64, false);
        self.virtual_cursor_column = self.cursor.col;
    }

    fn insert_with_newlines(&mut self, s: &str) {
        let mut lines = s.split('\n');
        
        let Some(first_line) = lines.next()
            else { return; };
        
        self.insert(first_line);

        for line in lines {
            self.new_line();
            self.insert(line);
        }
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

    fn delete_selection(&mut self) {
        let (sel_start, sel_end) = (self.cursor.min(self.selection_end), self.cursor.max(self.selection_end));

        if sel_start.line == sel_end.line {
            self.buffer[sel_start.line as usize].drain((sel_start.col as usize)..(sel_end.col as usize));
        } else {
            let mut last_line =
                self.buffer
                    .drain((sel_start.line as usize)+1..=(sel_end.line as usize))
                    .last()
                    .unwrap();

            self.buffer[sel_start.line as usize].drain(sel_start.col as usize..);
            self.buffer[sel_start.line as usize].extend(last_line.drain((sel_end.col as usize)..));
        }

        self.move_cursor(sel_start.line, sel_start.col, false);
    }

    fn get_selected_text(&mut self) -> String {
        let (sel_start, sel_end) = (self.cursor.min(self.selection_end), self.cursor.max(self.selection_end));

        if sel_start.line == sel_end.line {
            self.buffer[sel_start.line as usize][(sel_start.col as usize)..(sel_end.col as usize)].iter().collect()
        } else {
            let mut text: String = self.buffer[sel_start.line as usize][(sel_start.col as usize)..].iter().collect();

            text.push('\n');
            text.extend(
                self.buffer[(sel_start.line as usize)+1..(sel_end.line as usize)]
                .iter()
                .map(|v| v.iter().chain(iter::once(&'\n')))
                .flatten()
            );

            text.extend(self.buffer[sel_end.line as usize][..(sel_end.col as usize)].iter());

            text
        }
    }
}


impl Buffer {
    pub fn render(&mut self, ctx: &mut RenderingContext) -> Result<(), String> {
        let mut base_y: i32 = 0;
        let mut line_index = self.position.line as usize;
        let mut cursor_pos = (-10, 0);
        let canvas_size = (self.rect.width(), self.rect.height());

        ctx.canvas.set_viewport(self.rect);

        let (sel_start, sel_end) = (self.cursor.min(self.selection_end), self.cursor.max(self.selection_end));

        ctx.canvas.set_draw_color(BG_COLOR);
        ctx.canvas.fill_rect(None)?;

        ctx.atlas.set_color(TEXT_COLOR);

        while let Some(line) = self.buffer.get(line_index) {
            if line.len() < self.position.col as usize {
                base_y += self.line_spacing as i32;
                line_index += 1;
                continue;
            }
            let line = &line[(self.position.col as usize)..];
            let pos = (0, base_y);

            atlas::render_line(
                &mut ctx.canvas,
                canvas_size,
                &mut ctx.atlas,
                pos,
                self.cursor,
                &mut cursor_pos,
                line_index,
                &line,
                sel_start,
                sel_end,
                self.line_spacing,
                self.position.col,
            )?;

            base_y += self.line_spacing as i32;
            line_index += 1;
        }

        ctx.canvas.set_draw_color(CURSOR_COLOR);
        ctx.canvas.fill_rect(Some( Rect::new(cursor_pos.0, cursor_pos.1, 2, self.line_spacing as u32)))?;

        ctx.canvas.set_viewport(None);


        Ok(())
    }

    pub fn process_event(&mut self, event: Event, ctx: &mut RenderingContext) {
        match event {
            Event::TextInput {text, ..} => self.insert(&text),
            Event::KeyDown {scancode: Some(Scancode::Backspace), ..} => {
                if self.cursor == self.selection_end {
                    self.remove();
                } else {
                    self.delete_selection();
                }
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
            Event::KeyDown {scancode: Some(Scancode::C), keymod, ..}
                    if keymod.contains(Mod::LCTRLMOD)
                    || keymod.contains(Mod::RCTRLMOD) => {
                let _ = ctx.clipboard_util.set_clipboard_text(&self.get_selected_text());
            },
            Event::KeyDown {scancode: Some(Scancode::X), keymod, ..}
                    if keymod.contains(Mod::LCTRLMOD)
                    || keymod.contains(Mod::RCTRLMOD) => {
                let _ = ctx.clipboard_util.set_clipboard_text(&self.get_selected_text());
                self.delete_selection();
            },
            Event::KeyDown {scancode: Some(Scancode::V), keymod, ..}
                    if keymod.contains(Mod::LCTRLMOD)
                    || keymod.contains(Mod::RCTRLMOD) => {
                match ctx.clipboard_util.clipboard_text() {
                    Ok(text) => self.insert_with_newlines(&text),
                    Err(_) => ()
                }
            },
            Event::MouseWheel {x, y, ..} => {
                self.move_pos_relative(x as i64, y as i64);
            },
            Event::MouseButtonDown { mouse_btn: MouseButton::Left, x, y, .. } => {
                let (x, y) = (x-self.rect.left(), y-self.rect.top());
                let line = y as i64/self.line_spacing as i64 + self.position.line;
                let column = self.get_column_from_x(x, line, ctx);
                let keymod = ctx.keyboard_util.mod_state();
                let select = keymod.contains(Mod::LSHIFTMOD) || keymod.contains(Mod::RSHIFTMOD);
                self.move_cursor(line, column, select);
            },
            Event::MouseMotion { mousestate, x, y, .. } if mousestate.left() => {
                let (x, y) = (x-self.rect.left(), y-self.rect.top());
                let line = y as i64/self.line_spacing as i64 + self.position.line;
                let column = self.get_column_from_x(x, line, ctx);
                self.move_cursor(line, column, true);

            },
            _ => (),
        }
    }

    pub fn get_column_from_x(&mut self, x: i32, line_index: i64, ctx: &mut RenderingContext) -> i64 {
        let Some(line) = self.buffer.get(line_index as usize)
            else { return self.buffer.last().unwrap().len() as i64; };

        let mut pos_x = -(self.position.col as i32 * self.column_spacing as i32);

        for (col, ch) in line.iter().enumerate() {
            let new_pos_x = pos_x + ctx.atlas.get_or_allocate_glyph(&mut ctx.canvas, *ch).advance;

            if new_pos_x >= x {
                if (x - new_pos_x).abs() >= (x - pos_x).abs() {
                    return col as i64;
                } else {
                    return (col+1) as i64;
                }
            }
            
            pos_x = new_pos_x;
        }

        line.len() as i64
    }
}

impl Buffer {
    pub fn empty(rect: Rect, ctx: &RenderingContext) -> Buffer {
        let line_spacing = ctx.atlas.font.recommended_line_spacing() as u32;
        let column_spacing = ctx.atlas.font.size_of_char('A').unwrap().0;

        Buffer {
            buffer: vec![Vec::new()],
            position: Pos::default(),
            cursor: Pos::default(),
            virtual_cursor_column: 0,
            selection_end: Pos::default(),
            line_spacing,
            column_spacing,
            rect,
        }
    }

    pub fn from_string(rect: Rect, ctx: &RenderingContext, content: &str) -> Buffer {
        let mut buf = Buffer::empty(rect, ctx);
        buf.buffer = content.split('\n').map(|line| line.chars().collect()).collect();
        
        buf
    }
}

