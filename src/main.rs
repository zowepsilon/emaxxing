use std::error::Error;

use sdl2::{event::Event, keyboard::Scancode, pixels::Color, rect::Rect};

mod atlas;

const TEXT_COLOR: Color = Color::RGB(240, 240, 240);
const CURSOR_COLOR: Color = Color::RGB(255, 255, 255);
const BG_COLOR: Color = Color::RGB(41, 44, 48);

const VSYNC: bool = false;

#[derive(Debug, Clone, Copy, Default)]
struct Pos {
    line: i64,
    col: i64,
}

struct State<'ttf_module, 'rwops> {
    atlas: atlas::Atlas<'ttf_module, 'rwops>,
    canvas: sdl2::render::WindowCanvas,
    buffer: Vec<Vec<char>>,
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
        let mut line_index = self.position.line as usize;
        let mut cursor_pos = (0, 0);

        while let Some(line) = self.buffer.get(line_index) {
            if line_index as i64 == self.cursor.line {
                let mut pos = (1-(self.position.col as i32 * self.column_spacing as i32), 1+base_y);

                if self.cursor.col == 0 {
                    cursor_pos = pos;
                }
                for (col, ch) in line.iter().enumerate() {
                    pos.0 += self.atlas.render_char(&mut self.canvas, *ch, pos) as i32;

                    if col as i64 + 1 == self.cursor.col {
                        cursor_pos = pos;
                    }
                }            

                base_y += self.line_spacing as i32;
                line_index += 1;
            } else {
                let mut pos = (1-(self.position.col as i32 * self.column_spacing as i32), 1+base_y);
                for ch in line {
                    pos.0 += self.atlas.render_char(&mut self.canvas, *ch, pos) as i32;
                }            

                base_y += self.line_spacing as i32;
                line_index += 1;
            }
        }

        self.canvas.set_draw_color(CURSOR_COLOR);
        self.canvas.fill_rect(Some( Rect::new(cursor_pos.0, cursor_pos.1, 2, self.line_spacing as u32)))?;


        Ok(())
    }


    fn move_cursor(&mut self, line: i64, col: i64) {
        let mut line = line as usize;
        let mut col = col as usize;
        line = line.min(self.buffer.len()-1);
        col = col.min(self.buffer[line].len());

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

#[allow(unused)]
fn app() -> Result<(), Box<dyn Error>> {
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
    let font = ttf_context.load_font("LiberationSans-Regular.ttf", 24)?;
    let line_spacing = font.recommended_line_spacing() as u32;
    let column_spacing = font.size_of_char('A').unwrap().0;
    let mut atlas = atlas::Atlas::new(&mut canvas, font, TEXT_COLOR, BG_COLOR)?;

    let mut state = State {
        atlas,
        canvas,
        buffer: vec![Vec::new()],
        position: Pos::default(),
        cursor: Pos::default(),
        virtual_cursor_column: 0,
        running: true,
        line_spacing,
        column_spacing,
    };
    let mut render_atlas = false;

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
                Event::KeyDown {scancode: Some(Scancode::F3), ..} => {
                    render_atlas = !render_atlas;
                },
                Event::MouseWheel {x, y, ..} => {
                    state.move_pos_relative(x as i64, y as i64);
                },
                _ => (),
            }
        }

        state.canvas.set_draw_color(BG_COLOR);
        state.canvas.clear();

        state.render_lines()?;

        if render_atlas {
            let q = state.atlas.texture.query();
            state.canvas.copy(&state.atlas.texture, None, Rect::new(0, 0, q.width, q.height));
        }
        
        state.canvas.present();

        let future = timer_subsystem.performance_counter();

        let fps = timer_subsystem.performance_frequency() as f64 / (future - now) as f64;
        now = future;

        state.canvas.window_mut().set_title(&format!("{} FPS", fps.round()));
    }

    Ok(())
}

#[allow(unused)]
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
    canvas.set_blend_mode(sdl2::render::BlendMode::Blend);

        
    let font = ttf_context.load_font("UbuntuMono.ttf", 24)?;

    let mut atlas = atlas::Atlas::new(&mut canvas, font, TEXT_COLOR, BG_COLOR)?;
    let mut render_atlas = false;
    
    let mut now = timer_subsystem.performance_counter();
    'run: loop {
        for event in event_pump.poll_iter() {
            //eprintln!("{event:?}");
            match event {
                Event::Quit {..} => break 'run,
                Event::KeyUp { scancode: Some(Scancode::Space), .. } => {
                    render_atlas = !render_atlas;
                },
                _ => (),
            }
        }

        canvas.set_draw_color(Color::RGB(0, 0, 0));
        canvas.clear();


        if render_atlas {
            let q = atlas.texture.query();

            let mut pos = 0;
            for ch in "hello\0hellohellohello".chars() {
                pos += atlas.render_char(&mut canvas, ch, (pos, 0)) as i32;
            }
        } else {
            canvas.copy(&atlas.texture, None, Rect::new(0, 0, 2048, 2048));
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
    app()
}
