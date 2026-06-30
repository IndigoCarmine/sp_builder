//! sp_builder — a node-based supramolecular assembly builder.
//!
//! A pure-Rust desktop app combining three crates:
//! - `moleucle_3dview_rs` — the embedded 3D molecule viewport (wgpu),
//! - `graph_engine` (from `graph_ui_rs`) — the node graph + pull evaluator,
//! - `build_md_rs` — the rosette / oligorosette structure builders.
//!
//! The node graph evaluates to a molecular aggregate that is rendered live.

mod app;
mod convert;
mod node_viewer;
mod theme;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_title("sp_builder — Molecular Node Editor"),
        ..Default::default()
    };
    eframe::run_native(
        "sp_builder",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    )
}
