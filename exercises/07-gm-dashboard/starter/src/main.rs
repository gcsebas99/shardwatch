//! Known-good: argument parsing and window setup. Run with
//!   cargo run --release -- --file assets/snapshot.json      (offline)
//!   cargo run --release -- --url http://localhost:8080      (exercise 06 API running)

use shardwatch::app::DashboardApp;
use shardwatch::source::Source;

fn main() -> eframe::Result {
    let mut args = std::env::args().skip(1);
    let source = match (args.next().as_deref(), args.next()) {
        (Some("--file"), Some(path)) => Source::File(path.into()),
        (Some("--url"), Some(url)) => Source::Http(url),
        (None, _) => Source::Http("http://localhost:8080".into()),
        _ => {
            eprintln!("usage: shardwatch [--url <api base url> | --file <snapshot.json>]");
            std::process::exit(2);
        }
    };
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default().with_inner_size([1100.0, 720.0]),
        ..Default::default()
    };
    eframe::run_native("Shardwatch", options, Box::new(|cc| Ok(Box::new(DashboardApp::new(cc, source)))))
}
