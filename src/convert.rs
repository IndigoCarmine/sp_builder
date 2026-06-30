//! Boundary conversion: the graph's `MolData` geometry (Å, f64) into the 3D
//! viewer's `Molecule` (nm, f32, `lin_alg::Vec3`), inferring display bonds.

use graph_engine::MolData;
use lin_alg::f32::Vec3;
use moleucle_3dview_rs::molecule::{Atom, Bond, Element, Molecule};

/// XYZ coordinates are Ångström; the viewer works in nanometers.
const ANGSTROM_TO_NM: f32 = 0.1;
/// Distance bond-inference cutoff (nm). ~1.8 Å catches typical covalent bonds.
const BOND_CUTOFF_NM: f32 = 0.18;
/// Above this atom count, skip O(N²) bond inference (just show atoms).
const MAX_INFER_ATOMS: usize = 4000;

fn atom_of(i: usize, a: &graph_engine::MolAtom) -> Atom {
    Atom {
        position: Vec3::new(
            a.pos[0] as f32 * ANGSTROM_TO_NM,
            a.pos[1] as f32 * ANGSTROM_TO_NM,
            a.pos[2] as f32 * ANGSTROM_TO_NM,
        ),
        element: Element::new(&a.symbol),
        id: i,
        meta: None,
    }
}

/// Convert the evaluated graph geometry into a renderable molecule.
pub fn moldata_to_molecule(m: &MolData) -> Molecule {
    let atoms: Vec<Atom> = m.atoms.iter().enumerate().map(|(i, a)| atom_of(i, a)).collect();

    if !m.bonds.is_empty() {
        let bonds = m
            .bonds
            .iter()
            .filter(|(a, b)| *a < atoms.len() && *b < atoms.len())
            .map(|(a, b)| Bond {
                atom_a: *a,
                atom_b: *b,
                order: 1,
            })
            .collect();
        Molecule::from_atoms_bonds(atoms, bonds)
    } else if atoms.len() <= MAX_INFER_ATOMS {
        Molecule::from_atoms_inferred_bonds(atoms, BOND_CUTOFF_NM)
    } else {
        Molecule::from_atoms_bonds(atoms, Vec::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_snarl::{InPinId, OutPinId, Snarl};
    use graph_engine::{evaluate_input, Node, Value};

    /// The default Load Monomer → Rosette → Oligo Rosette → Output pipeline
    /// evaluates to a real assembly and converts to a bonded viewer molecule.
    #[test]
    fn default_pipeline_builds_assembly() {
        let mut snarl = Snarl::<Node>::new();
        let p = egui::pos2(0.0, 0.0);
        let path = format!("{}/assets/benzene.xyz", env!("CARGO_MANIFEST_DIR"));
        let load = snarl.insert_node(p, Node::LoadMonomer { path });
        let ros = snarl.insert_node(p, Node::Rosette { n: 6, size: 2.0, angle: 30.0, degree: true });
        let oligo = snarl.insert_node(
            p,
            Node::OligoRosette { n: 6, length: 0.5, angle: 30.0, slip: 0.0, degree: true },
        );
        let out = snarl.insert_node(p, Node::MoleculeOutput);
        snarl.connect(OutPinId { node: load, output: 0 }, InPinId { node: ros, input: 0 });
        snarl.connect(OutPinId { node: ros, output: 0 }, InPinId { node: oligo, input: 0 });
        snarl.connect(OutPinId { node: oligo, output: 0 }, InPinId { node: out, input: 0 });

        let m = match evaluate_input(&snarl, out, 0) {
            Value::Molecule(m) => m,
            other => panic!("expected Molecule, got {other:?}"),
        };
        // benzene (12 atoms) × rosette(6) × oligo(6) layers.
        assert_eq!(m.atoms.len(), 12 * 6 * 6);

        let mol = moldata_to_molecule(&m);
        assert_eq!(mol.atoms.len(), 12 * 6 * 6);
        assert!(!mol.bonds.is_empty(), "covalent bonds should be inferred");
    }
}
