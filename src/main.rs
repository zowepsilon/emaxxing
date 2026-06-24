#![allow(unused)]

use std::error::Error;

use sdl2::{event::Event, rect::Rect, pixels::Color, render::TextureQuery, keyboard::Scancode};

mod atlas;

const BG_COLOR: Color = Color::RGB(0, 0, 0);
const FG_COLOR: Color = Color::RGB(255, 255, 255);
const VSYNC: bool = false;

#[derive(Debug, Clone, Copy, Default)]
struct Pos {
    line: i64,
    col: i64,
}

struct State<'ttf_module, 'rwops> {
    canvas: sdl2::render::WindowCanvas,
    canvas_size: (u32, u32),
    texture_creator: sdl2::render::TextureCreator<sdl2::video::WindowContext>,
    font: sdl2::ttf::Font<'ttf_module, 'rwops>,
    buffer: Vec<String>,
    position: Pos,
    cursor: Pos,
    virtual_cursor_column: i64,
    running: bool,
    line_spacing: u32,
    column_spacing: u32,
}

impl State<'_, '_> {
    fn render_lines(&mut self) -> Result<(), String> {
        let mut base_y: i32 = 0;
        let mut i = self.position.line as usize;
        while let Some(line) = self.buffer.get(i) {
            if line.is_empty() { 
                base_y += self.line_spacing as i32;
                i += 1;
                continue;
            }

            let surface = self.font
                .render(line)
                .blended(FG_COLOR)
                .map_err(|e| e.to_string())?;

            let texture = self.texture_creator
                .create_texture_from_surface(&surface)
                .map_err(|e| e.to_string())?;

            let TextureQuery { width, height, .. } = texture.query();

            //let offset_x = ((         - self.position.col) * self.line_spacing) as i32;
            //let offset_y = ((i as f64 - self.position.line) * self.line_spacing) as i32;

            self.canvas.copy(&texture, None, Some(Rect::new(1-(self.position.col as i32 * self.column_spacing as i32), 1+base_y, width, height)))?;

            base_y += height as i32;
            i += 1;
        }

        Ok(())
    }

    fn render_cursor(&mut self) -> Result<(), String> {
        let x = (self.cursor.col - self.position.col) as i32 * (self.column_spacing as i32);
        let y = (self.cursor.line - self.position.line) as i32 * (self.line_spacing as i32);

        self.canvas.set_draw_color(FG_COLOR);
        self.canvas.fill_rect(Some(Rect::new(1+x, 1+y, 0, self.line_spacing as u32)))?;

        Ok(())
    }

    fn move_cursor(&mut self, line: i64, col: i64) {
        let mut line = line as usize;
        let mut col = col as usize;
        line = line.min(self.buffer.len()-1);
        let line_content: Vec<char> = self.buffer[line].chars().collect();
        col = col.min(line_content.len());

        //if self.position > cursor_line {
        //    self.position = cursor_line;
        //}

        //if self.position < cursor_line.saturating_sub(self.buffer_height()-1) {
        //    self.position = cursor_line.saturating_sub(self.buffer_height()-1);
        //}
        
        let line = line as i64;
        let col = col as i64;
        
        self.cursor = Pos { line, col };
    }


    fn insert(&mut self, s: &str) {
        let mut line: Vec<char> = self.buffer[self.cursor.line as usize].chars().collect();

        for c in s.chars() {
            line.insert(self.cursor.col as usize, c);
        }
        self.buffer[self.cursor.line as usize] = line.iter().collect();

        self.move_cursor(self.cursor.line, self.cursor.col+1);
        self.virtual_cursor_column = self.cursor.col;
    }

    fn new_line(&mut self) {
        let mut line: Vec<char> = self.buffer[self.cursor.line as usize].chars().collect();
        let line_content: String = line.drain(self.cursor.col as usize..).collect();
        self.buffer[self.cursor.line as usize] = line.iter().collect();

        let indent = self.current_indent();
        let mut prefix: String = vec![' '; indent].iter().collect();
        prefix.push_str(&line_content);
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
            let mut previous_line: Vec<char> = self.buffer[previous_line_i].chars().collect();

            let new_col = previous_line.len();

            previous_line.extend(line_content.chars());
            self.buffer[previous_line_i] = previous_line.iter().collect();

            self.move_cursor(previous_line_i as i64, new_col as i64);
            self.virtual_cursor_column = self.cursor.col;
        } else {
            let previous_col = (self.cursor.col as usize).saturating_sub(1);
            let mut line: Vec<char> = self.buffer[self.cursor.line as usize].chars().collect();
            line.remove(previous_col);
            self.buffer[self.cursor.line as usize] = line.iter().collect();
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
        let line: Vec<_> = self.buffer[self.cursor.line as usize].chars().collect();

        (0..line.len()).find(|i| !line[*i].is_whitespace()).unwrap_or(line.len())
    }
}

#[allow(unused)]
fn app() -> Result<(), String> {
    let sdl_context = sdl2::init()?;
    let ttf_context = sdl2::ttf::init().map_err(|e| e.to_string())?;
    let video_subsystem = sdl_context.video()?;
    let timer_subsystem = sdl_context.timer()?;
    let mut event_pump = sdl_context.event_pump()?;

    let window = video_subsystem
        .window("emaxxing", 800, 600)
        .opengl()
        .resizable()
        .build()
        .map_err(|e| e.to_string())?;
    

    let mut canvas =
        if VSYNC { window.into_canvas().present_vsync().build().map_err(|e| e.to_string())? }
        else { window.into_canvas().build().map_err(|e| e.to_string())? };
        
    let canvas_size = canvas.output_size()?;
    let texture_creator = canvas.texture_creator();
    let font = ttf_context.load_font("UbuntuMono.ttf", 24)?;
    let line_spacing = font.recommended_line_spacing() as u32;
    let column_spacing = font.size_of_char('A').unwrap().0;

    let mut state = State {
        canvas,
        canvas_size,
        texture_creator,
        font,
        buffer: vec![String::new()],
        position: Pos::default(),
        cursor: Pos::default(),
        virtual_cursor_column: 0,
        running: true,
        line_spacing,
        column_spacing,
    };


    video_subsystem.text_input().start();
    
    let mut now = timer_subsystem.performance_counter();
    while state.running {
        for event in event_pump.poll_iter() {
            //eprintln!("{event:?}");
            match event {
                Event::Quit {..} => state.running = false,
                Event::TextInput {text, ..} => state.insert(&text),
                Event::KeyDown {scancode: Some(Scancode::Backspace), ..} => {
                    state.remove();
                },
                Event::KeyDown {scancode: Some(Scancode::Return), ..} => {
                    state.new_line();
                },
                Event::KeyDown {scancode: Some(Scancode::Up), ..} => {
                    state.move_cursor(state.cursor.line.saturating_sub(1), state.virtual_cursor_column);
                },
                Event::KeyDown {scancode: Some(Scancode::Down), ..} => {
                    state.move_cursor(state.cursor.line + 1, state.virtual_cursor_column);
                },
                Event::KeyDown {scancode: Some(Scancode::Left), ..} => {
                    state.move_cursor(state.cursor.line, state.cursor.col.saturating_sub(1));
                    state.virtual_cursor_column = state.cursor.col;
                },
                Event::KeyDown {scancode: Some(Scancode::Right), ..} => {
                    state.move_cursor(state.cursor.line, state.cursor.col + 1);
                    state.virtual_cursor_column = state.cursor.col;
                },
                Event::MouseWheel {x, y, ..} => {
                    state.move_pos_relative(x as i64, y as i64);
                }
                _ => (),
            }
        }

        state.canvas.set_draw_color(BG_COLOR);
        state.canvas.clear();
        state.render_lines()?;
        state.render_cursor()?;

        state.canvas.present();

        let future = timer_subsystem.performance_counter();

        let fps = timer_subsystem.performance_frequency() as f64 / (future - now) as f64;
        now = future;

        state.canvas.window_mut().set_title(&format!("{} FPS", fps.round()));
    }

    Ok(())
}

fn atlas_test() -> Result<(), Box<dyn Error>> {
    let sdl_context = sdl2::init()?;
    let ttf_context = sdl2::ttf::init().map_err(|e| e.to_string())?;
    let video_subsystem = sdl_context.video()?;
    let timer_subsystem = sdl_context.timer()?;
    let mut event_pump = sdl_context.event_pump()?;

    let window = video_subsystem
        .window("emaxxing", 800, 600)
        .opengl()
        .resizable()
        .build()
        .map_err(|e| e.to_string())?;
    

    let mut canvas =
        if VSYNC { window.into_canvas().present_vsync().build().map_err(|e| e.to_string())? }
        else { window.into_canvas().build().map_err(|e| e.to_string())? };
        
    let font = ttf_context.load_font("UbuntuMono.ttf", 24)?;

    let atlas = atlas::Atlas::new(&mut canvas, &font)?;
    
    let mut now = timer_subsystem.performance_counter();
    'run: loop {
        for event in event_pump.poll_iter() {
            //eprintln!("{event:?}");
            match event {
                Event::Quit {..} => break 'run,
                _ => (),
            }
        }

        canvas.set_draw_color(BG_COLOR);
        canvas.clear();

        let q = atlas.texture.query();

        let mut pos = 0;
        for c in "hellohellohellohello".chars() {
            let glyph = atlas.small_index[c as usize];
            canvas.copy(&atlas.texture, Some(glyph.rect), Some(Rect::new(pos, 0, glyph.rect.width(), glyph.rect.height())));
            pos += glyph.rect.width() as i32;
        }
        
        canvas.present();

        let future = timer_subsystem.performance_counter();

        let fps = timer_subsystem.performance_frequency() as f64 / (future - now) as f64;
        now = future;

        canvas.window_mut().set_title(&format!("{} FPS", fps.round())).map_err(|x| x.to_string())?;
    }

    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    atlas_test()
}