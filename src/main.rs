use std::error::Error;

use sdl2::{event::Event, keyboard::Scancode, rect::Rect};

mod atlas;
mod buffer;

const FONT: &'static str = "Hack.ttf";
const FONT_SIZE: u16 = 20;

const VSYNC: bool = false;


pub fn app() -> Result<(), Box<dyn Error>> {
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
        
    let font = ttf_context.load_font(FONT, FONT_SIZE)?;
    let line_spacing = font.recommended_line_spacing() as u32;
    let column_spacing = font.size_of_char('A').unwrap().0;
    let mut atlas = atlas::Atlas::new(&mut canvas, font)?;

    let mut buffer = buffer::Buffer {
        buffer: vec![Vec::new()],
        position: buffer::Pos::default(),
        cursor: buffer::Pos::default(),
        virtual_cursor_column: 0,
        line_spacing,
        column_spacing,
    };

    let mut render_atlas = false;

    video_subsystem.text_input().start();
    
    let mut running = true;
    let mut now = timer_subsystem.performance_counter();
    while running {
        for event in event_pump.poll_iter() {
            //eprintln!("{event:?}");
            match event {
                Event::Quit {..} => running = false,
                Event::TextInput {text, ..} => buffer.insert(&text),
                Event::KeyDown {scancode: Some(Scancode::Backspace), ..} => {
                    buffer.remove();
                },
                Event::KeyDown {scancode: Some(Scancode::Return), ..} => {
                    buffer.new_line();
                },
                Event::KeyDown {scancode: Some(Scancode::Up), ..} => {
                    buffer.move_cursor(buffer.cursor.line.saturating_sub(1), buffer.virtual_cursor_column);
                },
                Event::KeyDown {scancode: Some(Scancode::Down), ..} => {
                    buffer.move_cursor(buffer.cursor.line + 1, buffer.virtual_cursor_column);
                },
                Event::KeyDown {scancode: Some(Scancode::Left), ..} => {
                    buffer.move_cursor(buffer.cursor.line, buffer.cursor.col.saturating_sub(1));
                    buffer.virtual_cursor_column = buffer.cursor.col;
                },
                Event::KeyDown {scancode: Some(Scancode::Right), ..} => {
                    buffer.move_cursor(buffer.cursor.line, buffer.cursor.col + 1);
                    buffer.virtual_cursor_column = buffer.cursor.col;
                },
                Event::KeyDown {scancode: Some(Scancode::F3), ..} => {
                    render_atlas = !render_atlas;
                },
                Event::MouseWheel {x, y, ..} => {
                    buffer.move_pos_relative(x as i64, y as i64);
                },
                _ => (),
            }
        }

        {
            let screen_rect = canvas.window().size();

            let rect1 = Rect::new(0, 0, screen_rect.0/2, screen_rect.1);
            let rect2 = Rect::new(screen_rect.0 as i32/2, 0, screen_rect.0/2, screen_rect.1);

            canvas.set_viewport(rect1);
            buffer.render_lines(&mut canvas, &mut atlas)?;

            canvas.set_viewport(rect2);
            buffer.render_lines(&mut canvas, &mut atlas)?;

            canvas.set_viewport(None);
        }

        if render_atlas {
            atlas.debug_render_atlas(&mut canvas)?;
        }
        
        canvas.present();

        let future = timer_subsystem.performance_counter();

        let fps = timer_subsystem.performance_frequency() as f64 / (future - now) as f64;
        now = future;

        canvas.window_mut().set_title(&format!("{} FPS", fps.round()))?;
    }

    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    app()
}