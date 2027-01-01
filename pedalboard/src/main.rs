use eframe::egui;
use std::time::{Duration, Instant};
use synth_pedalboard::{io::System, made_up, pedals, rig::Rig, store::Store, window::{self, Window}};

const HELP: &str = "A board of effect pedals to play a guitar through.
  --data DIR      keep settings and boards here instead of the usual place
  --made-up       use sound devices that don't exist, with a guitar that isn't there: nothing is heard and no input is opened
  --background    stay out of sight and leave the keyboard to the program in front; only with --made-up
  --every         put one of every pedal on the board first
  --drawer        open the drawer
  --size W H      open the window at this size
  --picture FILE  save a picture of the window before the end
  --for SECONDS   then quit, and print the load and how many panels were drawn";

struct App {
    window: Option<Window>,
    until: Option<Instant>,
    picture: Option<std::path::PathBuf>,
}

fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            std::process::ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let (mut data, mut made, mut background, mut every, mut drawer, mut size, mut picture, mut seconds) = (None, false, false, false, false, window::SIZE, None, None);
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut next = || args.next().ok_or(format!("{a} needs a value"));
        match a.as_str() {
            "--data" => data = Some(std::path::PathBuf::from(next()?)),
            "--made-up" => made = true,
            "--background" => background = true,
            "--every" => every = true,
            "--drawer" => drawer = true,
            "--size" => size = [next()?.parse::<f32>()?, next()?.parse()?].into(),
            "--picture" => picture = Some(next()?.into()),
            "--for" => seconds = Some(next()?.parse::<f32>()?),
            "--help" => {
                println!("{HELP}");
                return Ok(());
            }
            _ => return Err(format!("no option {a}\n{HELP}").into()),
        }
    }
    let system: Box<dyn System> = if made { Box::new(made_up::studio()) } else { real()? };
    if background && !made { return Err("--background needs --made-up".into()) }
    let mut rig = Rig::new(Store::new(data.unwrap_or_else(Store::usual)), system);
    rig.hears_midi = !made;
    if every { for k in pedals::ALL { rig.add(k, usize::MAX); } }
    let mut viewport = egui::ViewportBuilder::default().with_inner_size(size).with_min_inner_size(window::LEAST).with_icon(egui::IconData::default());
    if background { viewport = viewport.with_always_on_top().with_active(false) }
    let options = eframe::NativeOptions {
        viewport, persist_window: false, event_loop_builder: background.then(|| Box::new(synth_host::embed::stay_behind) as _), ..Default::default()
    };
    eframe::run_native("Vintage Pedalboard", options, Box::new(move |cc| {
        window::dress(&cc.egui_ctx);
        let mut w = Window::new(rig);
        w.drawer = drawer;
        Ok(Box::new(App { window: Some(w), until: seconds.map(|s| Instant::now() + Duration::from_secs_f32(s)), picture }))
    }))?;
    Ok(())
}

#[cfg(target_os = "macos")]
fn real() -> Result<Box<dyn System>, String> {
    Ok(Box::new(synth_pedalboard::mac::Mac::new()))
}
#[cfg(not(target_os = "macos"))]
fn real() -> Result<Box<dyn System>, String> {
    Err("Vintage Pedalboard plays through Core Audio, so it needs a Mac. --made-up shows it without sound.".into())
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let Some(w) = &mut self.window else { return };
        w.show(ctx, Some(frame));
        let shot = ctx.input(|i| i.events.iter().find_map(|e| match e { egui::Event::Screenshot { image, .. } => Some(image.clone()), _ => None }));
        if let Some(i) = shot && let Some(path) = self.picture.take() {
            if let Err(e) = write(&path, &i) { eprintln!("{}: {e}", path.display()) }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if self.until.is_some_and(|t| Instant::now() > t) {
            self.until = None;
            println!("load {:.1} %, {} of {} panels drawn", w.load() * 100.0, w.board.drawn(), w.rig.order.on.len());
            ctx.send_viewport_cmd(if self.picture.is_some() { egui::ViewportCommand::Screenshot(Default::default()) } else { egui::ViewportCommand::Close });
        }
    }

    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        // this saves the board, and ends the sound before the pedals
        if let Some(mut w) = self.window.take() { w.board.destroy() }
    }
}

fn write(path: &std::path::Path, i: &egui::ColorImage) -> Result<(), Box<dyn std::error::Error>> {
    let mut w = png::Encoder::new(std::fs::File::create(path)?, i.width() as u32, i.height() as u32);
    w.set_color(png::ColorType::Rgba);
    w.write_header()?.write_image_data(&i.pixels.iter().flat_map(|c| c.to_array()).collect::<Vec<_>>())?;
    Ok(())
}
