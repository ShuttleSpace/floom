// SPDX-License-Identifier: MIT
//! Standalone gallery server and PNG renderer:
//!   floom-gallery [--port 8710]
//!   floom-gallery --list
//!   floom-gallery --render <id> [--out file.png] [--theme light|dark]
//!                 [--design-system material|cupertino|fluent]
//!                 [--renderer software|web] [--scale 1] [--system-fonts]

use std::path::PathBuf;

use floom_gallery::catalog::{DesignSystemChoice, PreviewRenderer, ThemeMode, catalog};
use floom_gallery::server::GalleryServer;
use floom_gallery::{GalleryError, PreviewEnvironment, PreviewHost};

fn main() {
    if let Err(error) = run() {
        eprintln!("floom-gallery: {error}");
        std::process::exit(2);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        println!(
            "usage:\n  floom-gallery [--port 8710]\n  floom-gallery --list\n  floom-gallery --render <id> [--out file.png] [--theme light|dark] [--design-system material|cupertino|fluent] [--renderer software|web] [--scale 1] [--system-fonts]"
        );
        return Ok(());
    }
    if args.first().map(String::as_str) == Some("--list") {
        for entry in catalog() {
            println!(
                "{:<12} {:<10} {:<10} {}x{}\t{}",
                entry.id,
                entry.category,
                entry.name,
                entry.viewport.width,
                entry.viewport.height,
                entry.description
            );
        }
        return Ok(());
    }
    if args.first().map(String::as_str) == Some("--render") {
        let id = args
            .get(1)
            .ok_or_else(|| "--render needs a component id (see --list)".to_string())?;
        let mut environment = PreviewEnvironment::default();
        let mut output: Option<PathBuf> = None;
        let mut index = 2;
        while index < args.len() {
            let flag = args[index].as_str();
            let next = |index: &mut usize, flag: &str| -> Result<String, String> {
                *index += 1;
                args.get(*index)
                    .cloned()
                    .ok_or_else(|| format!("{flag} needs a value"))
            };
            match flag {
                "--out" => output = Some(PathBuf::from(next(&mut index, flag)?)),
                "--theme" => {
                    let value = next(&mut index, flag)?;
                    environment.theme = ThemeMode::from_id(&value)
                        .ok_or_else(|| format!("unknown theme `{value}`"))?;
                }
                "--design-system" | "--ds" => {
                    let value = next(&mut index, flag)?;
                    environment.design_system = DesignSystemChoice::from_id(&value)
                        .ok_or_else(|| format!("unknown design system `{value}`"))?;
                }
                "--renderer" => {
                    let value = next(&mut index, flag)?;
                    environment.renderer = PreviewRenderer::from_id(&value)
                        .ok_or_else(|| format!("unknown renderer `{value}`"))?;
                }
                "--scale" => {
                    let value = next(&mut index, flag)?;
                    environment.scale = value
                        .parse::<f64>()
                        .map_err(|_| format!("invalid scale `{value}`"))?;
                }
                "--system-fonts" => environment.deterministic_fonts = false,
                "--deterministic" => environment.deterministic_fonts = true,
                other => return Err(format!("unknown option `{other}`")),
            }
            index += 1;
        }
        let frame = PreviewHost::render_id(id, environment).map_err(display_error)?;
        let path = output.unwrap_or_else(|| PathBuf::from(format!("{id}.png")));
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        frame.export_png(&path).map_err(display_error)?;
        println!(
            "floom-gallery: rendered {} {}x{} -> {}",
            frame.id,
            frame.width,
            frame.height,
            path.display()
        );
        println!("pixel hash: {}", frame.pixel_hash);
        println!("scene hash: {}", frame.scene.hash);
        println!("semantics hash: {}", frame.semantics.hash);
        for line in &frame.diagnostics {
            println!("diagnostic: {line}");
        }
        return Ok(());
    }

    let port = match args.as_slice() {
        [] => 8710,
        [flag, value] if flag == "--port" => value
            .parse::<u16>()
            .map_err(|_| format!("invalid port `{value}`"))?,
        [flag] if flag == "--serve" => 8710,
        _ => return Err("unknown arguments; try --help".to_string()),
    };
    let server = GalleryServer::start(port).map_err(|error| error.to_string())?;
    println!("Floom gallery: http://{}/", server.local_addr());
    loop {
        std::thread::park();
    }
}

fn display_error(error: GalleryError) -> String {
    error.to_string()
}
