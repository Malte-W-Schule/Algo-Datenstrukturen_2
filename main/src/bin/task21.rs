mod task2;
mod task21;

use std::fs::File;
use std::io::Write;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::arch::x86_64::_rdtsc;
use std::hint::black_box;

// ==========================================
// --- CONST ---
// ==========================================
const B_MAX_SIZE: usize = 64; // Maximale Kapazität des Puffers

// ==========================================
// --- BLATT ---
// ==========================================
pub struct BlockLeaf {
    // Array fasst die maximale Größe B_MAX_SIZE
    block_bits: [bool; B_MAX_SIZE],
    block_len: usize,   // Wie viele Bits sind aktuell gültig (z.B. 0..64)
    block_ones: usize,  // Wie viele davon true sind
}

impl BlockLeaf {
    // empty initialisation
    pub fn new() -> Self {
        Self {
            block_bits: [false; B_MAX_SIZE],
            block_len: 0,
            block_ones: 0,
        }
    }

    pub fn with_size(size: usize, probability: f64, rng: &mut StdRng) -> Self {
        assert!(size <= B_MAX_SIZE);

        let mut bits = [false; B_MAX_SIZE]; // <-- DAS HAT GEFEHLT!
        let mut ones: usize = 0;

        for bit in &mut bits[..size] {
            *bit = random_bool_with_probability(rng, probability);
            if *bit {
                ones += 1;
            }
        }

        Self {
            block_bits: bits,
            block_len: size,
            block_ones: ones,
        }
    }

    pub fn insert(&mut self, bit: bool, idx: usize) {
        // Noch platz in liste? einfügen verschieben
        if self.block_len < B_MAX_SIZE {
            // Verschiebt den Bereich [idx..block_len] ab Zielposition (idx + 1)
            self.block_bits.copy_within(idx..self.block_len, idx + 1);

            // Neues Bit an Position idx einfügen
            self.block_bits[idx] = bit;
            self.block_len += 1;
            if bit == true {
                self.block_ones += 1;
            }
        }
        else {
            // kein platz in liste -> splitten


        }

    }

}

// ==========================================
// --- KNOTEN (ENUM) ---
// ==========================================
enum Node {
    Leaf(BlockLeaf),
    Branch {
        left: Box<Node>,
        right: Box<Node>,
        sum_ones: usize,
        sum_sizes: usize,
    },
}

impl Node {
    // Hilfsmethode: Liefert die Gesamtgröße jedes Knotens
    pub fn size(&self) -> usize {
        match self {
            Node::Leaf(leaf) => leaf.block_len, // HIER greifst du auf block_len zu!
            Node::Branch { sum_sizes, .. } => *sum_sizes,
        }
    }

    // Hilfsmethode: Liefert die Anzahl der Einsen jedes Knotens
    pub fn ones(&self) -> usize {
        match self {
            Node::Leaf(leaf) => leaf.block_ones,
            Node::Branch { sum_ones, .. } => *sum_ones,
        }
    }

    // Rekursiver Zugriff
    fn access(&self, global_idx: usize) -> bool {
        match self {
            Node::Leaf(leaf) => {
                // Direkter Array-Zugriff im Blatt
                leaf.block_bits[global_idx]
            }
            Node::Branch { left, right, .. } => {
                // HIER: Größe des linken Kindes über die Hilfsmethode abfragen!
                let left_size = left.size();

                if global_idx < left_size {
                    // Links: Index bleibt unverändert
                    left.access(global_idx)
                } else {
                    // Rechts: Genau die Bits der linken Seite abziehen
                    right.access(global_idx - left_size)
                }
            }
        }
    }
}




// ==========================================
// --- BAUM-STRUKTUR ---
// ==========================================
pub struct BitTree {
    root: Option<Box<Node>>,
}

impl BitTree {
    pub fn new() -> Self {
        Self {
            root: Some(Box::new(Node::Leaf(BlockLeaf::new()))),
        }
    }

    // Gesamtlänge des Bitvektors
    pub fn len(&self) -> usize {
        self.root.as_ref().map_or(0, |r| r.size())
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    // access() gibt Option<bool> zurück
    pub fn access(&self, global_idx: usize) -> Option<bool> {
        if global_idx >= self.len() {
            return None;
        }

        // An die Wurzel übergeben
        self.root.as_ref().map(|root_node| root_node.access(global_idx))
    }
}

// ==========================================
// --- Random ---
// ==========================================
fn random_bool_with_probability(rng: &mut StdRng, p: f64) -> bool {
    rng.gen_bool(p)
}


// ==========================================
// --- get_Cycles ---
// ==========================================
#[inline(always)]
fn get_cycles() -> u64 {
    #[cfg(target_arch = "x86_64")]
    unsafe {
        _rdtsc()
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        std::time::Instant::now().elapsed().as_nanos() as u64
    }
}

// ==========================================
// --- Benchmark ---
// ==========================================
fn run_benchmark(
    filename: &str,
    schrittweite: usize,
    wiederholungen: u128,
    searched_val: bool,
    expected_prob: f64,
) -> std::io::Result<()> {

    let mut file = File::create(filename)?;
    writeln!(file, "index,cyclen,method")?;

    //writeln!(file, "{},{:.2},set", idx, median_cycles_set)?;


    println!("-> Fertig! Gespeichert in '{}'.", filename);
    Ok(())
}

// ==========================================
// --- Main ---
// ==========================================
fn main() -> std::io::Result<()> {
    let core_ids = core_affinity::get_core_ids().unwrap();
    if let Some(&core_id) = core_ids.get(1) {
        core_affinity::set_for_current(core_id);
    }

    let mut rng = StdRng::seed_from_u64(41);
    const BLOCKSIZE: usize = 32;
    let anzahl_bloecke = 5_000;
    let schrittweite = 1000;
    let wiederholungen = 500;

    // =======================================
    // --- different list types ---
    // =======================================


    println!("\nAlle Benchmarks erfolgreich abgeschlossen!");
    Ok(())
}