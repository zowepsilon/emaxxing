use std::error::Error;

use sdl2::{Sdl, clipboard::ClipboardUtil, event::Event, keyboard::{KeyboardUtil, Scancode}, render::Canvas, video::Window};

use crate::atlas::Atlas;

mod atlas;
mod buffer;

const FONT: &'static str = "fonts/JuliaMono-Regular.ttf";
const FONT_SIZE: u16 = 20;

const VSYNC: bool = false;

struct RenderingContext {
    canvas: Canvas<Window>,
    atlas: Atlas,
    keyboard_util: KeyboardUtil,
    clipboard_util: ClipboardUtil,
}

pub fn app() -> Result<(), Box<dyn Error>> {
    let sdl_context = sdl2::init()?;
    let ttf_context = sdl2::ttf::init().map_err(|e| e.to_string())?;
    let ttf_context = Box::leak(Box::new(ttf_context));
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
    let atlas = atlas::Atlas::new(&mut canvas, font)?;

    let mut ctx = RenderingContext {
        canvas,
        atlas,
        keyboard_util: sdl_context.keyboard(),
        clipboard_util: video_subsystem.clipboard(),
    };

    let mut buffer = buffer::Buffer::from_string(ctx.canvas.viewport(), &ctx, "\
According to all known laws
of aviation,
there is no way a bee
should be able to fly.
Its wings are too small to get
its fat little body off the ground.
The bee, of course, flies anyway
because bees don't care
what humans think is impossible.
Yellow, black. Yellow, black.
Yellow, black. Yellow, black.
Ooh, black and yellow!
Let's shake it up a little.
");

    let mut render_atlas = false;

    video_subsystem.text_input().start();
    
    let mut running = true;
    let mut now = timer_subsystem.performance_counter();
    while running {
        for event in event_pump.poll_iter() {
            //eprintln!("{event:?}");
            match event {
                Event::Quit {..} => running = false,
                Event::KeyDown {scancode: Some(Scancode::F3), ..} => {
                    render_atlas = !render_atlas;
                },
                _ => (),
            }

            buffer.process_event(event, &mut ctx);            
        }

        buffer.render(&mut ctx)?;

        if render_atlas {
            ctx.atlas.debug_render_atlas(&mut ctx.canvas)?;
        }

        ctx.canvas.present();

        let future = timer_subsystem.performance_counter();

        let fps = timer_subsystem.performance_frequency() as f64 / (future - now) as f64;
        now = future;

        ctx.canvas.window_mut().set_title(&format!("{} FPS", fps.round()))?;
    }

    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    app()
}