// no console window behind the app on Windows
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use synth_app::{audio::Sound, rack::Rack, settings::Store, synths, window};

const HELP: &str = "Plays the vintage synths without a DAW.
  --synth ID     start with this synth
  --data DIR     keep settings here instead of the usual place
  --silent       open no sound device, leave the keyboard to the app in front, and on a Mac stay out of sight
  --muted        open the sound device, but send it silence
  --made-up      use sound devices that don't exist, and otherwise as --silent: nothing is heard and no input is opened
  --picture FILE save a picture of the window before the end
  --for SECONDS  then quit, and print the loudest sample and the load
  --piped        do that when the standard input ends
  --tour         spend that time going through every synth
  --size W H     open the first page at this size";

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
    let (mut sound, mut data, mut synth, mut quit) = (Sound::On, None, None, None);
    let (mut tour, mut piped, mut size, mut picture) = (false, false, None, None);
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut next = || args.next().ok_or(format!("{a} needs a value"));
        match a.as_str() {
            "--synth" => {
                let id = next()?;
                synth = Some(synths::find(&id).ok_or(format!("no synth \"{id}\""))?);
            }
            "--data" => {
                let dir: std::path::PathBuf = next()?.into();
                // and with them what the panels keep
                synth_plugin::glow::keep_in(dir.clone());
                data = Some(dir);
            }
            "--silent" => sound = Sound::Off,
            "--made-up" => sound = Sound::MadeUp,
            "--picture" => picture = Some(next()?.into()),
            "--muted" => sound = Sound::Muted,
            "--piped" => piped = true,
            "--tour" => tour = true,
            "--size" => size = Some([next()?.parse::<f32>()?, next()?.parse()?].into()),
            "--for" => quit = Some(next()?.parse()?),
            "--help" => {
                println!("{HELP}");
                return Ok(());
            }
            _ => return Err(format!("no option {a}\n{HELP}").into()),
        }
    }
    let mut rack = Rack::new(Store::new(data), sound);
    if let Some(e) = synth { rack.pick(e) }
    window::run(rack, quit, piped, tour, matches!(sound, Sound::Off | Sound::MadeUp), size, picture)?;
    Ok(())
}
