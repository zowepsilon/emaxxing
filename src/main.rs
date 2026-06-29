use std::error::Error;

use sdl2::{event::Event, keyboard::Scancode};

mod atlas;
mod buffer;

const FONT: &'static str = "fonts/JuliaMono-Regular.ttf";
const FONT_SIZE: u16 = 40;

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


    for c in "AEÉo".chars() {
        println!("{:?}: {:?}; {:?}", c, font.find_glyph_metrics(c).unwrap(), font.size_of_char(c).unwrap());
    }

    let mut atlas = atlas::Atlas::new(&mut canvas, font)?;
    
    let mut buffer = buffer::Buffer::empty(&atlas.font);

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

            buffer.process_event(event);            
        }

        //let screen_rect = canvas.window().size();
        //let rect1 = Rect::new(0, 0, screen_rect.0/2, screen_rect.1);
        //canvas.set_viewport(rect1);
        buffer.render_lines(&mut canvas, &mut atlas)?;
        //canvas.set_viewport(None);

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