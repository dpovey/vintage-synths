// no console window behind it on Windows
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use std::time::{Duration, Instant};
use synth_pedalboard::{cable, io::System, made_up, pedals, rig::Rig, store::Store, window::{self, Window}};

const HELP: &str = "A board of effect pedals to play a guitar through.
  --data DIR      keep settings and boards here instead of the usual place
  --made-up       use sound devices that don't exist, with a guitar that isn't there: nothing is heard and no input is opened
  --background    stay out of sight and leave the keyboard to the program in front; only with --made-up
  --every         put one of every pedal on the board first
  --drawer        open the drawer
  --size W H      open the window at this size
  --picture FILE  save a picture of the window before the end
  --for SECONDS   then quit, and print the load and how many panels were drawn
  --devices       list the sound devices and quit
  --cable IN OUT  with a cable from the first output of device OUT to the first input of device IN, measure the delay and quit; names or parts of them.
                  It plays clicks and a tone: turn loudspeakers off
  --frames N      the block for that";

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
            // there is no console on Windows; whoever gave it options reads what it says
            if std::env::args().len() == 1 { synth_host::embed::complain(&e.to_string()) }
            std::process::ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let (mut data, mut made, mut background, mut every, mut drawer, mut size, mut picture, mut seconds) = (None, false, false, false, false, window::SIZE, None, None);
    let (mut list, mut ends, mut frames) = (false, None, 64);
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
            "--devices" => list = true,
            "--cable" => ends = Some((next()?, next()?)),
            "--frames" => frames = next()?.parse()?,
            "--help" => {
                println!("{HELP}");
                return Ok(());
            }
            _ => return Err(format!("no option {a}\n{HELP}").into()),
        }
    }
    let system: Box<dyn System> = if made { Box::new(made_up::studio()) } else { real()? };
    if list || ends.is_some() {
        let all = system.devices();
        for d in &all { println!("{}: {} in, {} out{}", d.name, d.inputs.len(), d.outputs.len(), if d.built_in { ", the computer's own" } else { "" }) }
        let Some((i, o)) = ends else { return Ok(()) };
        let input = all.iter().find(|d| !d.inputs.is_empty() && d.name.contains(&i)).ok_or(format!("no input {i}"))?;
        let output = all.iter().find(|d| !d.outputs.is_empty() && d.name.contains(&o)).ok_or(format!("no output {o}"))?;
        println!("{}", cable::measure(&*system, &input.id, &output.id, frames, seconds.unwrap_or(10.0) as f64)?);
        return Ok(());
    }
    if background && !made { return Err("--background needs --made-up".into()) }
    let mut rig = Rig::new(Store::new(data.unwrap_or_else(Store::usual)), system);
    rig.hears_midi = !made;
    if every { for k in pedals::ALL { rig.add(k, usize::MAX); } }
    let mut viewport = egui::ViewportBuilder::default().with_inner_size(size).with_min_inner_size(window::LEAST).with_icon(icon());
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
#[cfg(windows)]
fn real() -> Result<Box<dyn System>, String> {
    Ok(Box::new(synth_pedalboard::windows::Windows::new()))
}
#[cfg(not(any(target_os = "macos", windows)))]
fn real() -> Result<Box<dyn System>, String> {
    Err("Vintage Pedalboard needs a Mac or Windows to play. --made-up shows it without sound.".into())
}

/// A Mac takes it from the program's bundle; on Windows this is the window's.
#[cfg(not(windows))]
fn icon() -> egui::IconData {
    egui::IconData::default()
}
/// The largest picture of the icon, which is the last in its file, and a PNG of 8 bits with transparency.
#[cfg(windows)]
fn icon() -> egui::IconData {
    let ico = &include_bytes!("../icon/icon.ico")[..];
    let last = 6 + 16 * (ico[4] as usize - 1);
    let at = u32::from_le_bytes(ico[last + 12..last + 16].try_into().unwrap()) as usize;
    let read = || {
        let mut r = png::Decoder::new(std::io::Cursor::new(&ico[at..])).read_info().ok()?;
        let mut rgba = vec![0; r.output_buffer_size()?];
        let i = r.next_frame(&mut rgba).ok()?;
        (i.color_type == png::ColorType::Rgba && i.bit_depth == png::BitDepth::Eight).then_some(egui::IconData { width: i.width, height: i.height, rgba })
    };
    read().unwrap_or_default()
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
