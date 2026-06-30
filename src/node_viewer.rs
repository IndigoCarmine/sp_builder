//! The `egui-snarl` viewer: renders `graph_engine::Node`s (including the
//! supramolecular-assembly nodes) as pins, inline widgets and context menus.
//!
//! Adapted from `graph_ui_rs/src/app.rs`'s `NodeViewer`, extended with the
//! molecule pin type, the assembly-node parameter bodies, and the ported
//! Python-node body.

use egui::Color32;
use egui_snarl::{
    ui::{PinInfo, SnarlPin, SnarlViewer},
    InPin, NodeId, OutPin, Snarl,
};
use graph_engine::{CustomNode, Node, Value};

/// Pin / wire colour encoding the value type flowing through it.
pub fn pin_color(value: &Value) -> Color32 {
    match value {
        Value::Scalar(_) => Color32::from_rgb(0x6c, 0xc6, 0x4b), // green
        Value::Vec3(_) => Color32::from_rgb(0x4b, 0x8b, 0xc6),   // blue
        Value::List(_) => Color32::from_rgb(0xd9, 0x8a, 0x3a),   // orange
        Value::Molecule(_) => Color32::from_rgb(0x00, 0xcd, 0x9c), // teal (geometry)
    }
}

/// A representative output value, used only to pick a pin colour without a full
/// graph evaluation every frame.
fn output_kind_value(node: &Node) -> Value {
    match node {
        Node::MakeVec3 => Value::Vec3([0.0; 3]),
        Node::Array { .. } => Value::List(Vec::new()),
        Node::LoadMonomer { .. }
        | Node::PreCoordinate { .. }
        | Node::Rosette { .. }
        | Node::OligoRosette { .. }
        | Node::MolArray { .. } => Value::Molecule(Default::default()),
        _ => Value::Scalar(0.0),
    }
}

/// Whether an input pin of `node` consumes a molecule (for pin colouring).
fn input_is_molecule(node: &Node) -> bool {
    matches!(
        node,
        Node::PreCoordinate { .. }
            | Node::Rosette { .. }
            | Node::OligoRosette { .. }
            | Node::MolArray { .. }
            | Node::MoleculeOutput
    )
}

/// Default monomer path for a freshly-added LoadMonomer node (the bundled sample).
fn default_monomer_path() -> String {
    format!("{}/assets/benzene.xyz", env!("CARGO_MANIFEST_DIR"))
}

/// Node variants offered in the "Add" menus, with a default instance.
pub fn palette() -> Vec<(&'static str, Node)> {
    vec![
        ("◆ Load Monomer", Node::LoadMonomer { path: default_monomer_path() }),
        ("◆ Pre-Coordinate", Node::PreCoordinate { top: 0, side: 1, other: 2 }),
        ("◆ Rosette", Node::Rosette { n: 6, size: 2.0, angle: 30.0, degree: true }),
        (
            "◆ Oligo Rosette",
            Node::OligoRosette { n: 6, length: 0.34, angle: 30.0, slip: 0.0, degree: true },
        ),
        (
            "◆ Mol Array",
            Node::MolArray { n: 4, offset: [3.0, 0.0, 0.0], euler_deg: [0.0, 0.0, 0.0] },
        ),
        ("◆ Molecule Output", Node::MoleculeOutput),
        ("Constant", Node::Constant(1.0)),
        ("Add", Node::Add),
        ("Multiply", Node::Multiply),
        ("Sin", Node::Sin),
        ("MakeVec3", Node::MakeVec3),
        ("Array", Node::Array { count: 5, offset: [1.0, 0.0, 0.0] }),
        ("Output", Node::Output),
        ("Python", Node::Custom(CustomNode::new_default())),
    ]
}

/// The snarl viewer.
#[derive(Default)]
pub struct NodeViewer;

impl SnarlViewer<Node> for NodeViewer {
    fn title(&mut self, node: &Node) -> String {
        node.title()
    }

    fn inputs(&mut self, node: &Node) -> usize {
        node.inputs()
    }

    fn outputs(&mut self, node: &Node) -> usize {
        node.outputs()
    }

    fn show_input(
        &mut self,
        pin: &InPin,
        ui: &mut egui::Ui,
        snarl: &mut Snarl<Node>,
    ) -> impl SnarlPin + 'static {
        let node_id = pin.id.node;
        let idx = pin.id.input;
        let (label, color) = match snarl.get_node(node_id) {
            Some(Node::Custom(c)) => (
                Some(c.input_name(idx).to_owned()),
                pin_color(&Value::Scalar(0.0)),
            ),
            Some(n) if input_is_molecule(n) => {
                (Some("geometry".to_owned()), pin_color(&Value::Molecule(Default::default())))
            }
            Some(n) => {
                let default = n.default_input(idx);
                let label = pin.remotes.is_empty().then(|| default.pretty());
                (label, pin_color(&default))
            }
            None => (None, Color32::GRAY),
        };
        if let Some(label) = label {
            ui.label(label);
        }
        PinInfo::circle().with_fill(color)
    }

    fn show_output(
        &mut self,
        pin: &OutPin,
        ui: &mut egui::Ui,
        snarl: &mut Snarl<Node>,
    ) -> impl SnarlPin + 'static {
        let node_id = pin.id.node;
        let out_idx = pin.id.output;
        let label: Option<String> = match snarl.get_node(node_id) {
            Some(Node::Custom(c)) => Some(c.output_name(out_idx).to_owned()),
            Some(Node::Constant(_)) => None, // editable DragValue below
            Some(n) => Some(n.title()),
            None => None,
        };
        match label {
            None => {
                if let Some(Node::Constant(value)) = snarl.get_node_mut(node_id) {
                    ui.add(egui::DragValue::new(value).speed(0.1));
                }
            }
            Some(label) => {
                ui.label(label);
            }
        }
        let color = match snarl.get_node(node_id) {
            Some(n) => pin_color(&output_kind_value(n)),
            None => Color32::GRAY,
        };
        PinInfo::circle().with_fill(color)
    }

    fn has_body(&mut self, node: &Node) -> bool {
        matches!(
            node,
            Node::Array { .. }
                | Node::Custom(_)
                | Node::LoadMonomer { .. }
                | Node::PreCoordinate { .. }
                | Node::Rosette { .. }
                | Node::OligoRosette { .. }
                | Node::MolArray { .. }
        )
    }

    fn show_body(
        &mut self,
        node: NodeId,
        _inputs: &[InPin],
        _outputs: &[OutPin],
        ui: &mut egui::Ui,
        snarl: &mut Snarl<Node>,
    ) {
        // Python node delegates to the ported body; the rest edit in place.
        if matches!(snarl.get_node(node), Some(Node::Custom(_))) {
            python_body(node, snarl, ui);
            return;
        }
        let Some(n) = snarl.get_node_mut(node) else {
            return;
        };
        match n {
            Node::Array { count, offset } => {
                ui.horizontal(|ui| {
                    ui.label("count");
                    ui.add(egui::DragValue::new(count).range(0..=1024));
                });
                ui.horizontal(|ui| {
                    ui.label("offset");
                    for c in offset.iter_mut() {
                        ui.add(egui::DragValue::new(c).speed(0.1));
                    }
                });
            }
            Node::LoadMonomer { path } => {
                let shown = std::path::Path::new(path)
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or(path.as_str())
                    .to_owned();
                ui.horizontal(|ui| {
                    ui.label("file:");
                    ui.monospace(shown);
                });
                if ui.button("Browse…").clicked() {
                    if let Some(picked) = rfd::FileDialog::new()
                        .add_filter("molecule", &["xyz", "mol2"])
                        .pick_file()
                    {
                        *path = picked.to_string_lossy().into_owned();
                    }
                }
            }
            Node::PreCoordinate { top, side, other } => {
                ui.horizontal(|ui| {
                    ui.label("top");
                    ui.add(egui::DragValue::new(top));
                    ui.label("side");
                    ui.add(egui::DragValue::new(side));
                    ui.label("other");
                    ui.add(egui::DragValue::new(other));
                });
            }
            Node::Rosette { n, size, angle, degree } => {
                ui.horizontal(|ui| {
                    ui.label("n");
                    ui.add(egui::DragValue::new(n).range(1..=256));
                });
                ui.horizontal(|ui| {
                    ui.label("size");
                    ui.add(egui::DragValue::new(size).speed(0.05));
                    ui.label("tilt");
                    ui.add(egui::DragValue::new(angle).speed(0.5));
                });
                ui.checkbox(degree, "degrees");
            }
            Node::OligoRosette { n, length, angle, slip, degree } => {
                ui.horizontal(|ui| {
                    ui.label("n");
                    ui.add(egui::DragValue::new(n).range(1..=256));
                    ui.label("length");
                    ui.add(egui::DragValue::new(length).speed(0.01));
                });
                ui.horizontal(|ui| {
                    ui.label("twist");
                    ui.add(egui::DragValue::new(angle).speed(0.5));
                    ui.label("slip");
                    ui.add(egui::DragValue::new(slip).speed(0.01));
                });
                ui.checkbox(degree, "degrees");
            }
            Node::MolArray { n, offset, euler_deg } => {
                ui.horizontal(|ui| {
                    ui.label("n");
                    ui.add(egui::DragValue::new(n).range(1..=512));
                });
                ui.horizontal(|ui| {
                    ui.label("offset");
                    for c in offset.iter_mut() {
                        ui.add(egui::DragValue::new(c).speed(0.05));
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("rot°");
                    for c in euler_deg.iter_mut() {
                        ui.add(egui::DragValue::new(c).speed(0.5));
                    }
                });
            }
            _ => {}
        }
    }

    fn connect(&mut self, from: &OutPin, to: &InPin, snarl: &mut Snarl<Node>) {
        // Each input takes a single wire.
        snarl.drop_inputs(to.id);
        snarl.connect(from.id, to.id);
    }

    fn has_graph_menu(&mut self, _pos: egui::Pos2, _snarl: &mut Snarl<Node>) -> bool {
        true
    }

    fn show_graph_menu(&mut self, pos: egui::Pos2, ui: &mut egui::Ui, snarl: &mut Snarl<Node>) {
        ui.label("Add node");
        for (name, node) in palette() {
            if ui.button(name).clicked() {
                snarl.insert_node(pos, node);
                ui.close();
            }
        }
    }

    fn has_node_menu(&mut self, _node: &Node) -> bool {
        true
    }

    fn show_node_menu(
        &mut self,
        node: NodeId,
        _inputs: &[InPin],
        _outputs: &[OutPin],
        ui: &mut egui::Ui,
        snarl: &mut Snarl<Node>,
    ) {
        ui.label("Node");
        if ui.button("Remove").clicked() {
            snarl.remove_node(node);
            ui.close();
        }
    }
}

/// Body of a Python custom node — ported from `graph_ui_rs/src/custom_ui.rs`.
fn python_body(node: NodeId, snarl: &mut Snarl<Node>, ui: &mut egui::Ui) {
    let Some(Node::Custom(c)) = snarl.get_node_mut(node) else {
        return;
    };

    ui.horizontal(|ui| {
        ui.label("name:");
        ui.add(egui::TextEdit::singleline(&mut c.name).desired_width(150.0));
    });
    ui.add(
        egui::TextEdit::multiline(&mut c.code)
            .code_editor()
            .desired_rows(4)
            .desired_width(220.0),
    );
    ui.horizontal(|ui| {
        ui.label("inputs");
        if ui.small_button("＋").clicked() {
            let n = c.inputs.len();
            c.inputs.push(format!("in{n}"));
        }
        if ui.small_button("－").clicked() {
            c.inputs.pop();
        }
    });
    for name in c.inputs.iter_mut() {
        ui.add(egui::TextEdit::singleline(name).desired_width(120.0));
    }
    ui.horizontal(|ui| {
        ui.label("outputs");
        if ui.small_button("＋").clicked() {
            let n = c.outputs.len();
            c.outputs.push(format!("out{n}"));
        }
        if ui.small_button("－").clicked() {
            c.outputs.pop();
        }
    });
    for name in c.outputs.iter_mut() {
        ui.add(egui::TextEdit::singleline(name).desired_width(120.0));
    }
    if ui.button("▶ Run").clicked() {
        let inputs = vec![Value::Scalar(0.0); c.inputs.len()];
        match c.run(&inputs) {
            Ok(outs) => {
                let summary = outs
                    .iter()
                    .zip(c.outputs.iter())
                    .map(|(v, name)| format!("{name} = {}", v.pretty()))
                    .collect::<Vec<_>>()
                    .join(", ");
                c.last_error = Some(if summary.is_empty() {
                    "ok".to_owned()
                } else {
                    format!("ok: {summary}")
                });
            }
            Err(e) => c.last_error = Some(e),
        }
    }
    if let Some(msg) = &c.last_error {
        let color = if msg.starts_with("ok") {
            egui::Color32::from_rgb(0x4c, 0xaf, 0x50)
        } else {
            egui::Color32::RED
        };
        ui.colored_label(color, msg);
    }
}
