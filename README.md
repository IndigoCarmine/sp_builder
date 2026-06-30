# sp_builder

A node-based **supramolecular assembly builder** — a pure-Rust desktop app where
a Blender Geometry-Nodes-style graph drives a live 3D molecular viewport.

It is built by combining three existing crates:

| Crate | Role |
| --- | --- |
| [`moleucle_3dview_rs`](https://github.com/IndigoCarmine/moleucle_3dview_rs) | Embedded 3D molecule viewport (egui + wgpu, orbit/zoom/pick) |
| [`graph_engine`](https://github.com/IndigoCarmine/graph_ui_rs) (from `graph_ui_rs`) | Node graph model + pull-based evaluator, drawn via `egui-snarl` |
| [`build_md_rs`](https://github.com/IndigoCarmine/build_md_rs) | Structure builders — rosette / oligo-rosette assembly, `FastStruct` arrays |

The design mock (`MolNode.dc.html`) inspired the Blender-style chrome; the node
palette reflects the real `build_md_rs` domain.

## What it does

The node graph evaluates to a molecular aggregate that renders live in the
viewport. Editing any node parameter rebuilds the structure immediately.

Pipeline nodes (teal "geometry" pins):

- **Load Monomer** — read a monomer from XYZ / MOL2 (defaults to `assets/benzene.xyz`)
- **Pre-Coordinate** — orient the monomer by three reference atom indices
- **Rosette** — `n` copies on a circle (diameter `size`, tilt `angle`)
- **Oligo Rosette** — stack `n` layers along z (spacing `length`, twist `angle`, helical `slip`)
- **Mol Array** — Blender "Array modifier": replicate `n` with a per-copy linear offset + rotation
- **Molecule Output** — the sink rendered in the viewport

The original scalar/vector nodes (Constant, Add, Array, MakeVec3, …) and the
embedded-Python **Custom** node are also available.

## Run

```sh
cargo run
```

- **Viewport**: drag to orbit, scroll to dolly, click to pick atoms.
- **Editor**: right-click the canvas (or the **Add** menu) to add nodes; drag
  between sockets to wire; right-click a node to remove it.
- **View menu**: swap the split orientation (分割を切り替え), toggle workspace
  tabs, switch theme (Classic / Amber / Studio / Violet / Lime / Holo / Blueprint).
- **File menu**: New, Open/Save graph (JSON), Export XYZ.

## Notes

- **egui 0.34 + wgpu** are pinned so all crates share one egui; the app runs the
  `wgpu` renderer (`eframe::Renderer::Wgpu`).
- The **Custom** node embeds CPython via `pyo3`. `.cargo/config.toml` pins
  `PYO3_PYTHON` and bakes an rpath to `libpython3.13.dylib`; adjust both if your
  Python lives elsewhere.
- During development, `graph_engine` and `moleucle_3dview_rs` are referenced as
  git dependencies but overridden to local clones via `[patch]` in `Cargo.toml`
  (those two crates carry the molecule-pipeline additions). Once those edits are
  pushed upstream, the `[patch]` block can be removed.
