use sdl2::{event::Event, keyboard::Scancode, pixels::Color, rect::Rect, render::Canvas, ttf::Font, video::Window};

use crate::atlas::Atlas;

const TEXT_COLOR: Color = Color::RGB(240, 240, 240);
const CURSOR_COLOR: Color = Color::RGB(255, 255, 255);
const BG_COLOR: Color = Color::RGB(41, 44, 48);

pub struct Buffer {
    buffer: Vec<Vec<char>>,
    position: Pos,
    cursor: Pos,
    virtual_cursor_column: i64,

    line_spacing: u32,
    column_spacing: u32,
}

impl Buffer {
    fn move_cursor(&mut self, line: i64, col: i64) {
        let mut line = line as usize;
        let mut col = col as usize;
        line = line.min(self.buffer.len()-1);
        col = col.min(self.buffer[line].len());
        
        let line = line as i64;
        let col = col as i64;
        
        self.cursor = Pos { line, col };
    }

    fn insert(&mut self, s: &str) {
        let line = &mut self.buffer[self.cursor.line as usize];

        for c in s.chars() {
            line.insert(self.cursor.col as usize, c);
        }
        
        self.move_cursor(self.cursor.line, self.cursor.col+1);
        self.virtual_cursor_column = self.cursor.col;
    }

    fn new_line(&mut self) {
        let line_content: String = self.buffer[self.cursor.line as usize].drain(self.cursor.col as usize..).collect();

        let indent = self.current_indent();
        let mut prefix = vec![' '; indent];
        prefix.extend(line_content.chars());
        self.buffer.insert(self.cursor.line as usize + 1, prefix);

        self.move_cursor(self.cursor.line+1, indent as i64);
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

            self.move_cursor(previous_line_i as i64, new_col as i64);
            self.virtual_cursor_column = self.cursor.col;
        } else {
            let previous_col = (self.cursor.col as usize).saturating_sub(1);
            self.buffer[self.cursor.line as usize].remove(previous_col);
            self.move_cursor(self.cursor.line, previous_col as i64);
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

impl Buffer {
    pub fn render_lines(&mut self, canvas: &mut Canvas<Window>, atlas: &mut Atlas) -> Result<(), String> {
        let mut base_y: i32 = 0;
        let mut line_index = self.position.line as usize;
        let mut cursor_pos = (-10, 0);

        canvas.set_draw_color(BG_COLOR);
        canvas.fill_rect(None)?;


        atlas.set_color(TEXT_COLOR);

        while let Some(line) = self.buffer.get(line_index) {
            if line_index as i64 == self.cursor.line {
                let mut pos = (-(self.position.col as i32 * self.column_spacing as i32), base_y);

                if self.cursor.col == 0 {
                    cursor_pos = pos;
                }
                for (col, ch) in line.iter().enumerate() {
                    pos.0 += atlas.render_char(canvas, *ch, pos) as i32;

                    if col as i64 + 1 == self.cursor.col {
                        cursor_pos = pos;
                    }
                }            

                base_y += self.line_spacing as i32;
                line_index += 1;
            } else {
                let mut pos = (-(self.position.col as i32 * self.column_spacing as i32), base_y);
                for ch in line {
                    pos.0 += atlas.render_char(canvas, *ch, pos) as i32;
                }            

                base_y += self.line_spacing as i32;
                line_index += 1;
            }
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
            Event::KeyDown {scancode: Some(Scancode::Up), ..} => {
                self.move_cursor(self.cursor.line.saturating_sub(1), self.virtual_cursor_column);
            },
            Event::KeyDown {scancode: Some(Scancode::Down), ..} => {
                self.move_cursor(self.cursor.line + 1, self.virtual_cursor_column);
            },
            Event::KeyDown {scancode: Some(Scancode::Left), ..} => {
                self.move_cursor(self.cursor.line, self.cursor.col.saturating_sub(1));
                self.virtual_cursor_column = self.cursor.col;
            },
            Event::KeyDown {scancode: Some(Scancode::Right), ..} => {
                self.move_cursor(self.cursor.line, self.cursor.col + 1);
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
            line_spacing,
            column_spacing,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Pos {
    pub line: i64,
    pub col: i64,
}