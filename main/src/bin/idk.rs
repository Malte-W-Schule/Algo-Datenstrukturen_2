

// ==========================================
// --- IMPORTS
// ==========================================
use std::fs::File;
use std::io::Write;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::arch::x86_64::_rdtsc;
use std::hint::black_box;
use std::ops::{Deref, DerefMut};

// ==========================================
// --- TRAIT
// ==========================================

pub trait BitVector {
    fn set(&mut self, global_index: usize, value: bool);

    fn insert(&mut self,global_index: usize, value: bool);
    fn flip(&mut self, global_index: usize)->bool;
    fn access(&self, idx: usize) -> Option<bool>;
    fn select(&self, rank: usize, value: bool) -> Option<usize>;
    fn rank(&self, global_index: usize, value: bool) -> Option<usize>;
    fn len(&self) -> usize;
}

// ==========================================
// --- BitList default
// ==========================================

pub struct BlockList<const N:usize>{
    // BLOCKS
    pub blocks: Vec<[bool;N]>
}


impl<const N: usize> crate::BlockList<N> {

    fn new() -> Self {
        crate::BlockList {
            blocks: Vec::new(),
        }
    }

    fn add_empty_block(&mut self) {
        self.add_block(false);
    }

    fn add_block(&mut self, default_value: bool) {
        self.blocks.push([default_value; N]);
    }

    fn add_random_block(&mut self, rng: &mut StdRng, p: f64) {
        let mut block = [false; N];
        for bit in &mut block {
            *bit = random_bool_with_probability(rng, p);
        }
        self.blocks.push(block);
    }
}

// ==========================================
// --- Random ---
// ==========================================
fn random_bool_with_probability(rng: &mut StdRng, p: f64) -> bool {
    rng.gen_bool(p)
}

impl<const N:usize> BitVector for BlockList<N> {

    fn set(&mut self, global_index: usize, value: bool) {
        let block_idx = global_index / N;
        let bit_idx = global_index % N;
        self.blocks[block_idx][bit_idx] = value;
    }

    fn insert(&mut self, global_index: usize, value: bool) {
        if global_index > self.len() {
            return;
        }

        // 1. Einen leeren Block am Ende anhängen, um den Überlauf aufzufangen
        self.add_empty_block();

        let block_idx = global_index / N;
        let bit_idx = global_index % N;

        // 2. Das Bit merken, das aus dem Zielblock herausfällt (letzter Index ist N - 1)
        let mut carry = self.blocks[block_idx][N - 1];

        // Im Zielblock: Alles ab bit_idx um 1 nach rechts schieben und neuen Wert setzen
        self.blocks[block_idx].copy_within(bit_idx..N - 1, bit_idx + 1);
        self.blocks[block_idx][bit_idx] = value;

        // 3. Durch alle nachfolgenden Blöcke wandern und den Überlauf durchreichen
        for b in (block_idx + 1)..self.blocks.len() {
            let next_carry = self.blocks[b][N - 1];
            // Ganzen Block um 1 nach rechts schieben
            self.blocks[b].copy_within(0..N - 1, 1);
            // Das herausgefallene Bit des vorherigen Blocks vorne einsetzen
            self.blocks[b][0] = carry;
            carry = next_carry;
        }
    }


    fn flip(&mut self, global_index: usize)->bool {
        if let Some(value) = self.access(global_index) {
            self.set(global_index, !value);
            return value;
        }
        false

    }

    fn access(&self, global_index: usize) -> Option<bool> {
        let block_idx = global_index / N;
        let bit_idx = global_index % N;
        self.blocks.get(block_idx).map(|block| block[bit_idx])
    }

    fn select(&self, rank: usize, value: bool) -> Option<usize> {
        if rank == 0 {
            return None;
        }
        let mut count = 0;

        for (block_idx, block) in self.blocks.iter().enumerate() {
            for bit in 0..N {
                if block[bit] == value {
                    count += 1;
                    if count == rank {
                        return Some(block_idx * N + bit);
                    }
                }
            }
        }
        None
    }

    /// rank (count)
    fn rank(&self, global_index: usize, value: bool) -> Option<usize> {
        let target_block = global_index / N;
        let target_bit = global_index % N;

        if target_block >= self.blocks.len() {
            return None;
        }

        let mut count: usize = 0;

        for block in &self.blocks[..target_block] {
            for &bit in block {
                if bit == value {
                    count += 1;
                }
            }
        }

        let target_block_data = &self.blocks[target_block];
        for bit in 0..=target_bit {
            if target_block_data[bit] == value {
                count += 1;
            }
        }

        Some(count)
    }

    fn len(&self) -> usize {
        (self.blocks.len()*N)
    }

}

// ==========================================
// --- Extended BlockBitVector ---
// ==========================================
pub struct BlockListExtended<const N: usize> {
    // Kapselt die Basisstruktur (keine Code-Duplizierung)
    pub base: BlockList<N>,
    pub name: String,
    pub amountTrue: Vec<u32>,
    pub sumTrue: Vec<u32>,
}

impl<const N: usize> Deref for BlockListExtended<N> {
    type Target = BlockList<N>;
    fn deref(&self) -> &Self::Target {
        &self.base
    }
}

impl<const N: usize> DerefMut for BlockListExtended<N> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.base
    }
}

impl<const N:usize> BlockListExtended<N> {
    pub fn new(name: &str) -> Self {
        Self {
            base: BlockList::new(),
            name: name.to_string(),
            amountTrue: Vec::new(),
            sumTrue: Vec::new(),
        }
    }

    /// # Helperfunction
    ///
    fn index_block(&mut self){
        let mut amount = 0;
        if let Some(last_block) = self.base.blocks.last(){
            for i in 0..last_block.len(){
                if last_block[i] == true
                {
                    amount += 1;
                }
            }
        }

        self.amountTrue.push(amount);
        let prev_sum = self.sumTrue.last().copied().unwrap_or(0);
        self.sumTrue.push(prev_sum + amount);
    }

    pub fn add_empty_block(&mut self) {
        self.base.add_empty_block();
        self.index_block();
    }

    pub fn add_random_block(&mut self, rng: &mut StdRng, p: f64) {
        self.base.add_random_block(rng, p);
        self.index_block();
    }


}

impl<const N: usize> BitVector for BlockListExtended<N> {

    fn set(&mut self, global_index: usize, value: bool) {
        let old_val = self.base.access(global_index).unwrap_or(value);
        self.base.set(global_index, value);

        // Nur aktualisieren, wenn sich der Wert tatsächlich geändert hat
        if old_val != value {
            let block_idx = global_index / N;
            if value {
                self.amountTrue[block_idx] += 1;
            } else {
                self.amountTrue[block_idx] -= 1;
            }

            // Präfixsummen ab diesem Block aktualisieren
            let mut running_sum = if block_idx > 0 { self.sumTrue[block_idx - 1] } else { 0 };
            for i in block_idx..self.amountTrue.len() {
                running_sum += self.amountTrue[i];
                self.sumTrue[i] = running_sum;
            }
        }
    }

    fn insert(&mut self, global_index: usize, value: bool) {
        self.base.insert(global_index, value);
    }

    fn flip(&mut self, global_index: usize)->bool {
        self.base.flip(global_index)
    }

    fn access(&self, global_index: usize) -> Option<bool> {
        self.base.access(global_index)
    }

    fn select(&self, rank: usize, value: bool) -> Option<usize> {
        if rank == 0 || self.blocks.is_empty() {
            return None;
        }

        let mut target_block = None;
        let mut count = 0;

        // 1. Richtigen Block finden
        for (block_idx, &sum_true) in self.sumTrue.iter().enumerate() {
            // Wie viele gesuchte Werte (true oder false) gibt es bis zum ENDE dieses Blocks?
            let total_val_until_here = if value {
                sum_true as usize
            } else {
                // Gesamte Bits bis einschließlich dieses Blocks minus alle True-Bits
                ((block_idx + 1) * N) - (sum_true as usize)
            };

            if rank <= total_val_until_here {
                target_block = Some(block_idx);

                // Wie viele Werte hatten wir VOR Beginn dieses Blocks?
                if block_idx > 0 {
                    let prev_sum = self.sumTrue[block_idx - 1] as usize;
                    count = if value {
                        prev_sum
                    } else {
                        (block_idx * N) - prev_sum
                    };
                } else {
                    count = 0; // Wir sind im ersten Block
                }
                break;
            }
        }

        // Falls rank größer ist als alle vorhandenen Werte in der gesamten Liste
        let target_block = match target_block {
            Some(b) => b,
            None => return None,
        };

        // 2. Den Ziel-Block bitweise durchlaufen
        let target_block_data = &self.blocks[target_block];
        for bit_idx in 0..N {
            if target_block_data[bit_idx] == value {
                count += 1;
                if count == rank {
                    return Some(target_block * N + bit_idx);
                }
            }
        }

        None
    }

    fn rank(&self, global_index: usize, value: bool) -> Option<usize> {
        let target_block = global_index / N;
        let target_bit = global_index % N;

        if target_block >= self.blocks.len() {
            return None;
        }

        let mut count: usize = 0;

        // sum value of blocks till that block
        if target_block > 0 {
            let prev_sum = self.sumTrue[target_block - 1] as usize;
            count = if value {
                prev_sum
            } else {
                (target_block * N) - prev_sum
            };
        }

        // count amount of true values till index
        let target_block_data = &self.blocks[target_block];
        for bit in 0..=target_bit {
            if target_block_data[bit] == value {
                count += 1;
            }
        }

        Some(count)
    }

    fn len(&self) -> usize {
        self.base.len()
    }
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
fn run_benchmark<T: BitVector>(
    liste: &mut T,
    filename: &str,
    schrittweite: usize,
    wiederholungen: u128,
    searched_val: bool,
    expected_prob: f64,
) -> std::io::Result<()> {

    let total_bits = liste.len();
    let mut file = File::create(filename)?;
    writeln!(file, "index,cyclen,method")?;

    println!("Starte Benchmark für '{}' ({} Bits)...", filename, total_bits);

    for idx in (0..total_bits).step_by(schrittweite) {
        // Anzahl an Mess-Stichproben (am besten ungerade Zahl, z. B. 21)
        const SAMPLES: usize = 21;

        // --- 1. access() ---
        let mut access_samples = [0u64; SAMPLES];
        for sample in access_samples.iter_mut() {
            let start = get_cycles();
            for _ in 0..wiederholungen {
                black_box(liste.access(black_box(idx)));
            }
            *sample = get_cycles().saturating_sub(start);
        }
        access_samples.sort_unstable();
        let median_cycles_access = access_samples[SAMPLES / 2] as f64 / wiederholungen as f64;
        writeln!(file, "{},{:.2},access", idx, median_cycles_access)?;

        // --- 2. rank() ---
        let mut rank_samples = [0u64; SAMPLES];
        for sample in rank_samples.iter_mut() {
            let start = get_cycles();
            for _ in 0..wiederholungen {
                black_box(liste.rank(black_box(idx), black_box(searched_val)));
            }
            *sample = get_cycles().saturating_sub(start);
        }
        rank_samples.sort_unstable();
        let median_cycles_rank = rank_samples[SAMPLES / 2] as f64 / wiederholungen as f64;
        writeln!(file, "{},{:.2},rank", idx, median_cycles_rank)?;

        // --- 3. select() ---
        let target_rank = ((idx as f64 * expected_prob) as usize).max(1);

        let mut select_samples = [0u64; SAMPLES];
        for sample in select_samples.iter_mut() {
            let start = get_cycles();
            for _ in 0..wiederholungen {
                black_box(liste.select(black_box(target_rank), black_box(searched_val)));
            }
            *sample = get_cycles().saturating_sub(start);
        }
        select_samples.sort_unstable();
        let median_cycles_select = select_samples[SAMPLES / 2] as f64 / wiederholungen as f64;
        writeln!(file, "{},{:.2},select", idx, median_cycles_select)?;

        // --- 4. set() ---
        let mut set_samples = [0u64; SAMPLES];
        for sample in set_samples.iter_mut() {
            let start = get_cycles();
            for _ in 0..wiederholungen {
                black_box(liste.set(black_box(idx), black_box(true)));
            }
            *sample = get_cycles().saturating_sub(start);
        }
        set_samples.sort_unstable();
        let median_cycles_set = set_samples[SAMPLES / 2] as f64 / wiederholungen as f64;
        writeln!(file, "{},{:.2},set", idx, median_cycles_set)?;

        // --- 5. access() ---
        let mut access_samples = [0u64; SAMPLES];
        for sample in access_samples.iter_mut() {
            let start = get_cycles();
            for _ in 0..wiederholungen {
                black_box(liste.insert(black_box(idx),black_box(true)));
            }
            *sample = get_cycles().saturating_sub(start);
        }
        access_samples.sort_unstable();
        let median_cycles_access = access_samples[SAMPLES / 2] as f64 / wiederholungen as f64;
        writeln!(file, "{},{:.2},insert", idx, median_cycles_access)?;

    }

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
    let schrittweite = 2000;
    let wiederholungen = 200;

    // =======================================
    // --- different list types ---
    // =======================================

    // ===== 00% =====
    let mut liste_00_random = BlockList::<BLOCKSIZE>::new();
    for _ in 0..anzahl_bloecke {
        liste_00_random.add_empty_block();
    }
    run_benchmark(&mut liste_00_random, "benchmark_00_true.csv", schrittweite, wiederholungen, true, 0.0)?;

    // extended 00%
    let mut ext_liste_00_random = BlockListExtended::<BLOCKSIZE>::new("Erweiterte Version");
    for _ in 0..anzahl_bloecke {
        ext_liste_00_random.add_empty_block();
    }
    run_benchmark(&mut ext_liste_00_random, "extended_benchmark_00_true.csv", schrittweite, wiederholungen, true, 0.0)?;

    // ===== 10% =====
    let mut liste_10_random = BlockList::<BLOCKSIZE>::new();
    for _ in 0..anzahl_bloecke {
        liste_10_random.add_random_block(&mut rng, 0.1);
    }
    run_benchmark(&mut liste_10_random, "benchmark_10_true.csv", schrittweite, wiederholungen, true, 0.1)?;

    // extended 10%
    let mut ext_liste_10_random = BlockListExtended::<BLOCKSIZE>::new("Erweiterte Version");
    for _ in 0..anzahl_bloecke {
        ext_liste_10_random.add_random_block(&mut rng, 0.1);
    }
    run_benchmark(&mut ext_liste_10_random, "extended_benchmark_10_true.csv", schrittweite, wiederholungen, true, 0.1)?;

    // ===== 50% =====
    let mut liste_50_random = BlockList::<BLOCKSIZE>::new();
    for _ in 0..anzahl_bloecke {
        liste_50_random.add_random_block(&mut rng, 0.5);
    }
    run_benchmark(&mut liste_50_random, "benchmark_50_true.csv", schrittweite, wiederholungen, true, 0.5)?;

    // extended 50%
    let mut ext_liste_50_random = BlockListExtended::<BLOCKSIZE>::new("Erweiterte Version");
    for _ in 0..anzahl_bloecke {
        ext_liste_50_random.add_random_block(&mut rng, 0.5);
    }
    run_benchmark(&mut ext_liste_50_random, "extended_benchmark_50_true.csv", schrittweite, wiederholungen, true, 0.5)?;




    println!("\nAlle Benchmarks erfolgreich abgeschlossen!");
    Ok(())
}