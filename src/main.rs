use sdl2::{event::Event, rect::Rect, pixels::Color, render::TextureQuery, keyboard::Scancode};

const BG_COLOR: Color = Color::RGB(0, 0, 0);
const FG_COLOR: Color = Color::RGB(255, 255, 255);
const SENSITIVITY: f64 = 8.0;

struct State<'ttf_module, 'rwops> {
    canvas: sdl2::render::WindowCanvas,
    texture_creator: sdl2::render::TextureCreator<sdl2::video::WindowContext>,
    font: sdl2::ttf::Font<'ttf_module, 'rwops>,
    buffer: Vec<String>,
    cursor: (usize, usize),
    virtual_cursor_column: usize,
    running: bool,
    position: (f64, f64),
    line_spacing: f64,
    column_spacing: u32,
}

impl State<'_, '_> {
    fn render_lines(&mut self) -> Result<(), String> {
        for (i, line) in self.buffer.iter().enumerate() {
            if line.is_empty() { continue; }

            let surface = self.font
                .render(line)
                .blended(FG_COLOR)
                .map_err(|e| e.to_string())?;

            let texture = self.texture_creator
                .create_texture_from_surface(&surface)
                .map_err(|e| e.to_string())?;

            let TextureQuery { width, height, .. } = texture.query();

            let offset_x = ((         - self.position.0) * self.line_spacing) as i32;
            let offset_y = ((i as f64 - self.position.1) * self.line_spacing) as i32;

            self.canvas.copy(&texture, None, Some(Rect::new(1+offset_x, 1+offset_y, width, height)))?;
        }

        Ok(())
    }

    fn render_cursor(&mut self) -> Result<(), String> {
        let x = (self.cursor.1 as i32) * (self.column_spacing as i32);
        let y = (self.cursor.0 as f64 * self.line_spacing) as i32;

        let x = (x as f64 - (self.position.0 * self.line_spacing)) as i32;
        let y = (y as f64 - (self.position.1 * self.line_spacing)) as i32;

        self.canvas.set_draw_color(FG_COLOR);
        self.canvas.fill_rect(Some(Rect::new(1+x, 1+y, 0, self.line_spacing as u32)))?;

        Ok(())
    }

    fn move_cursor(&mut self, mut cursor_line: usize, mut cursor_column: usize) {
        cursor_line = cursor_line.min(self.buffer.len()-1);
        let line: Vec<char> = self.buffer[cursor_line].chars().collect();
        cursor_column = cursor_column.min(line.len());

        //if self.position > cursor_line {
        //    self.position = cursor_line;
        //}

        //if self.position < cursor_line.saturating_sub(self.buffer_height()-1) {
        //    self.position = cursor_line.saturating_sub(self.buffer_height()-1);
        //}
        
        self.cursor = (cursor_line, cursor_column);
    }


    fn insert(&mut self, s: &str) {
        let mut line: Vec<char> = self.buffer[self.cursor.0].chars().collect();

        for c in s.chars() {
            line.insert(self.cursor.1, c);
        }
        self.buffer[self.cursor.0] = line.iter().collect();

        self.move_cursor(self.cursor.0, self.cursor.1+1);
        self.virtual_cursor_column = self.cursor.1;
    }

    fn new_line(&mut self) {
        let mut line: Vec<char> = self.buffer[self.cursor.0].chars().collect();
        let line_content: String = line.drain(self.cursor.1..).collect();
        self.buffer[self.cursor.0] = line.iter().collect();

        let indent = self.current_indent();
        let mut prefix: String = vec![' '; indent].iter().collect();
        prefix.push_str(&line_content);
        self.buffer.insert(self.cursor.0+1, prefix);

        self.move_cursor(self.cursor.0+1, indent);
        self.virtual_cursor_column = self.cursor.1;
    }

    fn remove(&mut self) {
        if self.cursor.1 == 0 {
            if self.buffer.len() == 1 { return; }
            if self.cursor.0 == 0 { return; }

            let line_content = self.buffer.remove(self.cursor.0);
            let previous_line_i = self.cursor.0.saturating_sub(1);
            let mut previous_line: Vec<char> = self.buffer[previous_line_i].chars().collect();

            let new_col = previous_line.len();

            previous_line.extend(line_content.chars());
            self.buffer[previous_line_i] = previous_line.iter().collect();

            self.move_cursor(previous_line_i, new_col);
            self.virtual_cursor_column = self.cursor.1;
        } else {
            let previous_col = self.cursor.1.saturating_sub(1);
            let mut line: Vec<char> = self.buffer[self.cursor.0].chars().collect();
            line.remove(previous_col);
            self.buffer[self.cursor.0] = line.iter().collect();
            self.move_cursor(self.cursor.0, previous_col);
            self.virtual_cursor_column = self.cursor.1;
        }
    }

    fn move_in_px(&mut self, dx: f64, dy: f64) {
        let dx = dx / self.line_spacing;
        let dy = dy / self.line_spacing;

        self.position = ((self.position.0 + dx).max(0.0), (self.position.1 - dy).max(0.0));
    }

    fn current_indent(&self) -> usize {
        let line: Vec<_> = self.buffer[self.cursor.0].chars().collect();

        (0..line.len()).find(|i| !line[*i].is_whitespace()).unwrap_or(line.len())
    }
}

fn main() -> Result<(), String> {
    let sdl_context = sdl2::init()?;
    let ttf_context = sdl2::ttf::init().map_err(|e| e.to_string())?;
    let video_subsystem = sdl_context.video()?;
    let mut event_pump = sdl_context.event_pump()?;

    let window = video_subsystem
        .window("emaxxing", 800, 600)
        .opengl()
        .resizable()
        .build()
        .map_err(|e| e.to_string())?;

    let mut canvas = window.into_canvas().build().map_err(|e| e.to_string())?;
    let texture_creator = canvas.texture_creator();
    let font = ttf_context.load_font("UbuntuMono.ttf", 24)?;
    let line_spacing = font.recommended_line_spacing() as f64;
    let column_spacing = font.size_of_char('A').unwrap().0;
    
    let mut state = State {
        canvas,
        texture_creator,
        font,
        buffer: vec![String::new()],
        cursor: (0, 0),
        virtual_cursor_column: 0,
        running: true,
        position: (0.0, 0.0),
        line_spacing,
        column_spacing,
    };

    video_subsystem.text_input().start();

    while state.running {
        for event in event_pump.poll_iter() {
            eprintln!("{event:?}");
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
                    state.move_cursor(state.cursor.0.saturating_sub(1), state.virtual_cursor_column);
                },
                Event::KeyDown {scancode: Some(Scancode::Down), ..} => {
                    state.move_cursor(state.cursor.0 + 1, state.virtual_cursor_column);
                },
                Event::KeyDown {scancode: Some(Scancode::Left), ..} => {
                    state.move_cursor(state.cursor.0, state.cursor.1.saturating_sub(1));
                    state.virtual_cursor_column = state.cursor.1;
                },
                Event::KeyDown {scancode: Some(Scancode::Right), ..} => {
                    state.move_cursor(state.cursor.0, state.cursor.1 + 1);
                    state.virtual_cursor_column = state.cursor.1;
                },
                Event::MouseWheel {precise_x, precise_y, ..} => {
                    state.move_in_px(precise_x as f64 * SENSITIVITY, precise_y as f64 * SENSITIVITY);
                }
                _ => (),
            }
        }

        state.canvas.set_draw_color(BG_COLOR);
        state.canvas.clear();
        state.render_lines()?;
        state.render_cursor()?;

        state.canvas.present();
    }

    Ok(())
}
