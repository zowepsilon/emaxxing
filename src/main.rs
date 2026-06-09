use sdl2::{event::Event, rect::Rect, pixels::Color, render::TextureQuery, keyboard::Scancode};

const BG_COLOR: Color = Color::RGB(0, 0, 0);
const FG_COLOR: Color = Color::RGB(255, 255, 255);

fn main() -> Result<(), String> {
    let sdl_context = sdl2::init()?;
    let ttf_context = sdl2::ttf::init().map_err(|e| e.to_string())?;
    let video_subsystem = sdl_context.video()?;
    let mut event_pump = sdl_context.event_pump()?;

    let window = video_subsystem
        .window("perdu", 800, 600)
        .opengl()
        .resizable()
        .build()
        .map_err(|e| e.to_string())?;

    let mut canvas = window.into_canvas().build().map_err(|e| e.to_string())?;
    let texture_creator = canvas.texture_creator();
    let font = ttf_context.load_font("UbuntuMono.ttf", 36)?;

    let mut input = String::new();

    video_subsystem.text_input().start();

    'main: loop {
        for event in event_pump.poll_iter() {
            eprintln!("{event:?}");
            match event {
                Event::Quit {..} => break 'main,
                Event::TextInput {text, ..} => input += &text,
                Event::KeyDown {scancode: Some(Scancode::Backspace), ..} => {
                    input.pop();
                },
                Event::KeyDown {scancode: Some(Scancode::Return), ..} => {
                    input.push('\n');
                },
                _ => (),
            }
        }

        canvas.set_draw_color(BG_COLOR);
        canvas.clear();
        
        if !input.is_empty() {
            let surface = font
                .render(&input)
                .blended(FG_COLOR)
                .map_err(|e| e.to_string())?;

            let texture = texture_creator
                .create_texture_from_surface(&surface)
                .map_err(|e| e.to_string())?;

            let TextureQuery { width, height, .. } = texture.query();

            canvas.copy(&texture, None, Some(Rect::new(0, 0, width, height)))?;

        }
        canvas.present();
    }

    Ok(())
}
