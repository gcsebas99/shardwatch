//! The egui app. Drawing only: keep logic in `state.rs` where it can be tested.
//!
//! Layout to build (see the README for a screenshot description):
//!
//! ```text
//! ┌ top panel ───────────────────────────────────────────────────────────────┐
//! │ title · source · [Refresh] · status (spinner / live / error in red)      │
//! │ N players (M online) · total gold · duped gold (red when > 0)            │
//! ├ left panel ───────────┬ central panel ───────────────────────────────────┤
//! │ search box            │ gold supply line chart (egui_plot)               │
//! │ [x] online only       │   + markers on the biggest jumps                 │
//! │ min gold slider       │   + vertical lines at mismatch ticks             │
//! │ (by gold)(by name)    │──────────────────────────────────────────────────│
//! │ scrollable player list│ selected player: details, alerts, mismatches     │
//! │ (click to select)     │                                                  │
//! └───────────────────────┴──────────────────────────────────────────────────┘
//! ```

use std::sync::mpsc::Receiver;

use eframe::egui;

use crate::source::{Source, SourceMessage};
use crate::state::DashboardState;

pub struct DashboardApp {
    state: DashboardState,
    source: Source,
    /// Messages from the current background load, if any.
    inbox: Option<Receiver<SourceMessage>>,
}

impl DashboardApp {
    pub fn new(cc: &eframe::CreationContext<'_>, source: Source) -> Self {
        let _ = cc; // TODO: start the first load (spawn_loader) right away
        DashboardApp { state: DashboardState::new(), source, inbox: None }
    }
}

impl eframe::App for DashboardApp {
    /// Called once per frame before `ui`: do non-drawing work here.
    /// TODO: drain `self.inbox` with `try_recv` (never `recv`: it would freeze the UI)
    /// and feed each message to `self.state.handle`.
    fn logic(&mut self, _ctx: &egui::Context, _frame: &mut eframe::Frame) {}

    /// TODO: draw the layout above with `egui::Panel::top`, `egui::Panel::left` and
    /// `egui::CentralPanel`, each `.show(ui, |ui| ...)`.
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let _ = (&self.state, &self.source, &self.inbox);
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Shardwatch GM Dashboard");
            ui.label("Nothing here yet. Your turn!");
        });
    }
}
