//! The sp_builder application: a Blender-style shell wrapping the molecule
//! viewport (`moleucle_3dview_rs`) and the node editor (`egui-snarl` +
//! `graph_engine`). The node graph evaluates to a molecular assembly
//! (`build_md_rs` rosette/oligorosette builders) shown live in the viewport.

use eframe::CreationContext;
use egui_snarl::{
    ui::{SnarlStyle, SnarlWidget},
    InPinId, NodeId, OutPinId, Snarl,
};
use graph_engine::{evaluate_input, MolData, Node, Value};
use moleucle_3dview_rs::{InteractiveMoleculeViewport, RenderStyle};

use crate::node_viewer::{palette, NodeViewer};
use crate::theme::{self, ThemeId};

pub struct App {
    snarl: Snarl<Node>,
    viewer: NodeViewer,
    style: SnarlStyle,
    viewport: InteractiveMoleculeViewport,
    render_state: Option<egui_wgpu::RenderState>,

    theme_id: ThemeId,
    horizontal: bool,
    show_tabs: bool,
    tree_name: String,

    /// Signature of the last graph we evaluated (params + connectivity, NOT
    /// node positions), so dragging nodes doesn't rebuild the molecule.
    last_sig: String,
    atom_count: usize,
    bond_count: usize,
    spawn_offset: f32,
    status: String,
}

impl App {
    pub fn new(cc: &CreationContext<'_>) -> Self {
        let mut snarl = Snarl::<Node>::new();

        // Default pipeline: Load Monomer -> Rosette -> Oligo Rosette -> Output.
        let path = format!("{}/assets/benzene.xyz", env!("CARGO_MANIFEST_DIR"));
        let load = snarl.insert_node(egui::pos2(40.0, 120.0), Node::LoadMonomer { path });
        let ros = snarl.insert_node(
            egui::pos2(300.0, 110.0),
            Node::Rosette { n: 6, size: 2.0, angle: 30.0, degree: true },
        );
        let oligo = snarl.insert_node(
            egui::pos2(560.0, 150.0),
            Node::OligoRosette { n: 6, length: 0.5, angle: 30.0, slip: 0.0, degree: true },
        );
        let out = snarl.insert_node(egui::pos2(820.0, 190.0), Node::MoleculeOutput);
        snarl.connect(opin(load, 0), ipin(ros, 0));
        snarl.connect(opin(ros, 0), ipin(oligo, 0));
        snarl.connect(opin(oligo, 0), ipin(out, 0));

        let mut app = Self {
            snarl,
            viewer: NodeViewer,
            style: SnarlStyle::new(),
            viewport: InteractiveMoleculeViewport::new(None),
            render_state: cc.wgpu_render_state.clone(),
            theme_id: ThemeId::Studio,
            horizontal: true,
            show_tabs: false,
            tree_name: "Assembly".to_owned(),
            last_sig: String::new(),
            atom_count: usize::MAX, // force a focus on the first rebuild
            bond_count: 0,
            spawn_offset: 0.0,
            status: String::new(),
        };
        app.viewport.set_render_style(RenderStyle::BallStick);
        app.rebuild_if_changed();
        app
    }

    /// A change signature over node parameters and wiring (not positions).
    fn graph_signature(&self) -> String {
        let mut s = String::new();
        for (id, node) in self.snarl.node_ids() {
            s.push_str(&format!("{id:?}={node:?};"));
            for i in 0..node.inputs() {
                let pin = self.snarl.in_pin(InPinId { node: id, input: i });
                if let Some(src) = pin.remotes.first() {
                    s.push_str(&format!("{i}<{:?}.{}|", src.node, src.output));
                }
            }
        }
        s
    }

    /// The molecule produced at the first `MoleculeOutput` node (empty if none).
    fn evaluate_output(&self) -> MolData {
        let out = self
            .snarl
            .node_ids()
            .find_map(|(id, n)| matches!(n, Node::MoleculeOutput).then_some(id));
        match out {
            Some(id) => match evaluate_input(&self.snarl, id, 0) {
                Value::Molecule(m) => m,
                _ => MolData::default(),
            },
            None => MolData::default(),
        }
    }

    /// Re-evaluate the graph and push the result to the viewport, but only when
    /// the graph actually changed.
    fn rebuild_if_changed(&mut self) {
        let sig = self.graph_signature();
        if sig == self.last_sig {
            return;
        }
        self.last_sig = sig;

        let mol = self.evaluate_output();
        let new_count = mol.atoms.len();
        let molecule = crate::convert::moldata_to_molecule(&mol);
        self.bond_count = molecule.bonds.len();
        self.viewport.set_molecule(molecule);
        if new_count != self.atom_count {
            self.atom_count = new_count;
            self.viewport.focus_on_molecule_center();
        }
        self.status = if new_count == 0 {
            "no geometry — wire a Molecule Output".to_owned()
        } else {
            format!("rebuilt {new_count} atoms")
        };
    }

    fn reset_default_graph(&mut self) {
        let cc_path = format!("{}/assets/benzene.xyz", env!("CARGO_MANIFEST_DIR"));
        let mut snarl = Snarl::<Node>::new();
        let load = snarl.insert_node(egui::pos2(40.0, 120.0), Node::LoadMonomer { path: cc_path });
        let ros = snarl.insert_node(
            egui::pos2(300.0, 110.0),
            Node::Rosette { n: 6, size: 2.0, angle: 30.0, degree: true },
        );
        let out = snarl.insert_node(egui::pos2(560.0, 150.0), Node::MoleculeOutput);
        snarl.connect(opin(load, 0), ipin(ros, 0));
        snarl.connect(opin(ros, 0), ipin(out, 0));
        self.snarl = snarl;
    }

    fn spawn(&mut self, node: Node) {
        let p = egui::pos2(160.0 + self.spawn_offset, 90.0 + self.spawn_offset);
        self.snarl.insert_node(p, node);
        self.spawn_offset = (self.spawn_offset + 28.0) % 240.0;
    }

    // ---- file actions ------------------------------------------------------

    fn save_graph(&self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("graph", &["json"])
            .set_file_name("assembly.json")
            .save_file()
        {
            if let Ok(json) = serde_json::to_string_pretty(&self.snarl) {
                let _ = std::fs::write(path, json);
            }
        }
    }

    fn open_graph(&mut self) {
        if let Some(path) = rfd::FileDialog::new().add_filter("graph", &["json"]).pick_file() {
            if let Ok(text) = std::fs::read_to_string(&path) {
                if let Ok(snarl) = serde_json::from_str::<Snarl<Node>>(&text) {
                    self.snarl = snarl;
                    self.status = format!("loaded {}", path.display());
                } else {
                    self.status = "failed to parse graph JSON".to_owned();
                }
            }
        }
    }

    fn export_xyz(&self) {
        use build_md_rs::{Coordinate, XyzAtom, XyzMolecule};
        let m = self.evaluate_output();
        if m.is_empty() {
            return;
        }
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("xyz", &["xyz"])
            .set_file_name(format!("{}.xyz", self.tree_name))
            .save_file()
        {
            let children = m
                .atoms
                .iter()
                .enumerate()
                .map(|(i, a)| {
                    XyzAtom::new(
                        a.symbol.clone(),
                        i as i64,
                        Coordinate::new(a.pos[0], a.pos[1], a.pos[2]),
                    )
                })
                .collect();
            let xyz = XyzMolecule::new(self.tree_name.clone(), 0, children);
            let _ = std::fs::write(path, xyz.to_xyz_string());
        }
    }

    // ---- chrome ------------------------------------------------------------

    fn menu_bar(&mut self, ui: &mut egui::Ui) {
        let t = self.theme_id.theme();
        ui.horizontal(|ui| {
            ui.add_space(2.0);
            ui.colored_label(t.accent, "◴");
            ui.menu_button("File", |ui| {
                if ui.button("New").clicked() {
                    self.reset_default_graph();
                    ui.close();
                }
                if ui.button("Open Graph…").clicked() {
                    self.open_graph();
                    ui.close();
                }
                if ui.button("Save Graph…").clicked() {
                    self.save_graph();
                    ui.close();
                }
                ui.separator();
                if ui.button("Export XYZ…").clicked() {
                    self.export_xyz();
                    ui.close();
                }
                ui.separator();
                if ui.button("Quit").clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
            ui.menu_button("Add", |ui| {
                for (name, node) in palette() {
                    if ui.button(name).clicked() {
                        self.spawn(node);
                        ui.close();
                    }
                }
            });
            ui.menu_button("View", |ui| {
                if ui.button("⇆ Swap split (分割を切り替え)").clicked() {
                    self.horizontal = !self.horizontal;
                    ui.close();
                }
                ui.checkbox(&mut self.show_tabs, "Workspace tabs");
                ui.separator();
                ui.label("Theme");
                for id in ThemeId::ALL {
                    if ui
                        .selectable_label(self.theme_id == id, id.theme().name)
                        .clicked()
                    {
                        self.theme_id = id;
                        ui.close();
                    }
                }
            });
            ui.menu_button("Help", |ui| {
                ui.label("sp_builder");
                ui.label("Node-based supramolecular builder.");
                ui.label("Combines moleucle_3dview_rs + graph_engine + build_md_rs.");
            });

            ui.add_space(8.0);
            // Render-style quick switch.
            let mut style = self.viewport.render_style();
            egui::ComboBox::from_id_salt("render-style")
                .selected_text(format!("{style:?}"))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut style, RenderStyle::BallStick, "BallStick");
                    ui.selectable_value(&mut style, RenderStyle::BallOnly, "BallOnly");
                    ui.selectable_value(&mut style, RenderStyle::Circles, "Circles");
                    ui.selectable_value(&mut style, RenderStyle::Wireframe, "Wireframe");
                });
            self.viewport.set_render_style(style);

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.monospace(format!("{}.xyz", self.tree_name));
            });
        });
    }

    fn tabs_bar(&self, ui: &mut egui::Ui) {
        let t = self.theme_id.theme();
        ui.horizontal(|ui| {
            for name in ["Layout", "Modeling", "Sculpting", "Shading"] {
                ui.weak(name);
            }
            ui.colored_label(t.accent, "● Geometry Nodes");
            for name in ["Animation", "Scripting"] {
                ui.weak(name);
            }
        });
    }

    fn status_bar(&self, ui: &mut egui::Ui) {
        let t = self.theme_id.theme();
        ui.horizontal(|ui| {
            ui.colored_label(t.accent, "⬢");
            ui.label(&self.tree_name);
            ui.separator();
            ui.weak(&self.status);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let nodes = self.snarl.node_ids().count();
                ui.monospace(format!("Nodes {nodes}"));
                ui.separator();
                ui.monospace(format!("Bonds {}", self.bond_count));
                ui.separator();
                ui.monospace(format!("Atoms {}", self.atom_count_display()));
            });
        });
    }

    fn atom_count_display(&self) -> usize {
        if self.atom_count == usize::MAX {
            0
        } else {
            self.atom_count
        }
    }

    fn viewport_pane(&mut self, ui: &mut egui::Ui) {
        let Some(rs) = self.render_state.clone() else {
            ui.centered_and_justified(|ui| {
                ui.heading("WGPU backend unavailable");
            });
            return;
        };
        if let Err(err) = self.viewport.show(ui, &rs) {
            ui.colored_label(egui::Color32::RED, format!("render failed: {err}"));
        }
    }

    fn editor_pane(&mut self, ui: &mut egui::Ui) {
        SnarlWidget::new()
            .id_salt("sp-snarl")
            .style(self.style)
            .show(&mut self.snarl, &mut self.viewer, ui);
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let t = self.theme_id.theme();
        theme::apply(ui.ctx(), &t);

        // Reflect last frame's edits into the molecule.
        self.rebuild_if_changed();

        let hframe = theme::header_frame(ui.ctx(), &t);

        egui::Panel::top("menubar")
            .frame(hframe)
            .show_inside(ui, |ui| self.menu_bar(ui));

        if self.show_tabs {
            egui::Panel::top("tabs")
                .frame(theme::header_frame(ui.ctx(), &t))
                .show_inside(ui, |ui| self.tabs_bar(ui));
        }

        egui::Panel::bottom("status")
            .frame(theme::header_frame(ui.ctx(), &t))
            .show_inside(ui, |ui| self.status_bar(ui));

        // Split: structure viewport + node editor, orientation-toggleable.
        if self.horizontal {
            egui::Panel::left("viewport")
                .resizable(true)
                .default_size(ui.available_width() * 0.52)
                .show_inside(ui, |ui| self.viewport_pane(ui));
            egui::CentralPanel::default().show_inside(ui, |ui| self.editor_pane(ui));
        } else {
            egui::Panel::top("viewport")
                .resizable(true)
                .default_size(ui.available_height() * 0.52)
                .show_inside(ui, |ui| self.viewport_pane(ui));
            egui::CentralPanel::default().show_inside(ui, |ui| self.editor_pane(ui));
        }

        // Keep the viewport responsive (orbit inertia, offscreen redraw).
        ui.ctx().request_repaint();
    }

    fn on_exit(&mut self) {
        if let Some(rs) = &self.render_state {
            self.viewport.free_egui_texture(rs);
        }
    }
}

fn opin(node: NodeId, output: usize) -> OutPinId {
    OutPinId { node, output }
}
fn ipin(node: NodeId, input: usize) -> InPinId {
    InPinId { node, input }
}
