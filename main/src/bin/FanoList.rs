use std::fs::File;
use std::io::Write;
use std::mem;
use rand::prelude::*;

fn print_binary(_value: u32) {
    for i in (0..32).rev() {
        let _is_set = print_binary_index(_value, i);
    }
    println!("::{_value}");
}

fn print_binary_index(_value: u32, index: u32) -> bool {
    let bit_mask = 1u32 << index;
    let index_value = _value & bit_mask;
    if index_value != 0 {
        print!(":1");
        true
    } else {
        print!(":0");
        false
    }
}

// Elias Fano Struct
#[derive(Debug)]
struct FanoList {
    low_bit_list: Vec<u64>,
    high_bit_buckets: Vec<u64>,
    l: usize,
    n: usize,
}

impl FanoList {
    pub fn select(&self, index: usize) -> u32 {
        let high_bit = self.get_high_bit(index);
        let low_bit = self.get_low_bit(index);

        // high bit shiften
        ((high_bit << self.l) | low_bit) as u32
    }

    /// # Counts amount of value, till index
    pub fn rank(&mut self, _index: usize) -> u64 {
        0
    }

    pub fn new(l: usize) -> Self {
        FanoList {
            low_bit_list: Vec::new(),
            high_bit_buckets: Vec::new(),
            l,
            n: 0,
        }
    }

    /// Befüllt die Struktur vollständig über ein Slice von u32-Werten
    pub fn set_list(&mut self, values: &[u32]) {
        self.n = values.len();

        for (i, &value) in values.iter().enumerate() {
            self.set_low_bit(value as u64, i);
        }
        self.set_high_bit(values);
    }

    fn set_low_bit(&mut self, value: u64, index: usize) {
        if self.l == 0 {
            return;
        }

        let absolute_start_pos = index * self.l;
        let block_idx = absolute_start_pos / 64;
        let bit_offset = absolute_start_pos % 64;

        while self.low_bit_list.len() <= block_idx {
            self.low_bit_list.push(0);
        }

        let mask = (1u64 << self.l) - 1;
        let clean_value = value & mask;

        if bit_offset + self.l <= 64 {
            self.low_bit_list[block_idx] |= clean_value << bit_offset;
        } else {
            let bits_in_first = 64 - bit_offset;
            self.low_bit_list[block_idx] |= clean_value << bit_offset;

            if self.low_bit_list.len() <= block_idx + 1 {
                self.low_bit_list.push(0);
            }
            self.low_bit_list[block_idx + 1] |= clean_value >> bits_in_first;
        }
    }

    /// Gibt den exakten Speicherverbrauch (in Bytes) auf Heap + Stack zurück
    pub fn size_in_bytes(&self) -> usize {
        // Stack-Größe des Structs selbst (FanoList Header)
        let stack_size = mem::size_of::<Self>();

        // Heap-Speicher der Low-Bit Liste (Kapazität * 8 Bytes pro u64)
        let low_heap_size = self.low_bit_list.capacity() * mem::size_of::<u64>();

        // Heap-Speicher der High-Bit Liste (Kapazität * 8 Bytes pro u64)
        let high_heap_size = self.high_bit_buckets.capacity() * mem::size_of::<u64>();

        stack_size + low_heap_size + high_heap_size
    }

    pub fn get_low_bit(&self, index: usize) -> u64 {
        if self.l == 0 {
            return 0;
        }

        let absolute_start_position = index * self.l;
        let block_idx = absolute_start_position / 64;
        let idx_offset = absolute_start_position % 64;

        let mask = (1u64 << self.l) - 1;

        if idx_offset + self.l <= 64 {
            (self.low_bit_list[block_idx] >> idx_offset) & mask
        } else {
            let bits_in_first_word = 64 - idx_offset;
            let bits_in_second_word = self.l - bits_in_first_word;

            let part1 = self.low_bit_list[block_idx] >> idx_offset;
            let part2 = self.low_bit_list[block_idx + 1] & ((1u64 << bits_in_second_word) - 1);

            (part1 | (part2 << bits_in_first_word)) & mask
        }
    }

    fn set_high_bit_at(&mut self, bit_pos: usize) {
        let block_idx = bit_pos / 64;
        let bit_offset = bit_pos % 64;

        while self.high_bit_buckets.len() <= block_idx {
            self.high_bit_buckets.push(0);
        }

        self.high_bit_buckets[block_idx] |= 1u64 << bit_offset;
    }

    fn set_high_bit(&mut self, values: &[u32]) {
        let mut current_bucket: u64 = 0;
        let mut bit_pos: usize = 0;

        for &value in values {
            let target_bucket = (value >> self.l) as u64;

            // Nullen schreiben für Bucket-Sprünge
            while current_bucket < target_bucket {
                bit_pos += 1;
                current_bucket += 1;
            }

            // Eins setzen für das Element
            self.set_high_bit_at(bit_pos);
            bit_pos += 1;
        }
    }

    pub fn print_buckets(&self) {
        println!("\n=================== FanoList Buckets ===================");
        println!("Parameter: N = {}, L = {} Bits", self.n, self.l);

        // 1. Low-Bits ausgeben
        println!("\n[Low-Bits Stream]");
        if self.low_bit_list.is_empty() {
            println!(" (leer)");
        } else {
            for (i, &word) in self.low_bit_list.iter().enumerate() {
                println!(" Block [{i}]: {:064b}", word);
            }
        }

        // 2. High-Bits ausgeben
        println!("\n[High-Bits Stream (Unary: 1=Element, 0=Bucket-Sprung)]");
        if self.high_bit_buckets.is_empty() {
            println!(" (leer)");
        } else {
            for (i, &word) in self.high_bit_buckets.iter().enumerate() {
                println!(" Block [{i}]: {:064b}", word);
            }
        }

        // 3. Rekonstruierte Bit-Sequenz für die Elemente anzeigen
        print!("\n[Low-Bits pro Element]: ");
        for i in 0..self.n {
            let val = self.get_low_bit(i);
            print!("[Idx {i}: {val:0width$b}] ", width = self.l);
        }
        println!("\n========================================================");
    }

    /// Dynamisches Auslesen des High-Bit-Werts über Bit-Counting
    pub fn get_high_bit(&self, index: usize) -> u64 {
        let mut ones_seen = 0;
        let mut zeros_seen = 0;
        let mut total_bit_pos = 0;

        loop {
            let block_idx = total_bit_pos / 64;
            let bit_offset = total_bit_pos % 64;

            if block_idx >= self.high_bit_buckets.len() {
                break;
            }

            // Prüfen, ob das Bit an Stelle total_bit_pos eine 1 ist
            let is_set = (self.high_bit_buckets[block_idx] & (1u64 << bit_offset)) != 0;

            if is_set {
                if ones_seen == index {
                    // Wir haben die (index)-te Eins gefunden!
                    return zeros_seen;
                }
                ones_seen += 1;
            } else {
                zeros_seen += 1;
            }

            total_bit_pos += 1;
        }

        0
    }

    /// Führt einen Benchmark für select() in CPU-Zyklen aus
    /// und schreibt die Ergebnisse in eine CSV-Datei.
    pub fn csv_test() {
        let n_sizes = [20, 2000, 20000];
        let iterations = 50;
        let file_path = "fano_select_cycles.csv";

        let mut file = File::create(file_path).expect("Konnte CSV-Datei nicht erstellen");

        // CSV-Header mit Zyklen-Spalte
        writeln!(file, "N,Durchlauf,Selected_Index,Cycles")
            .expect("Fehler beim Schreiben des Headers");

        let mut rng = rand::thread_rng();

        for &n in &n_sizes {
            // 1. Zufällige, sortierte Daten erzeugen
            let mut daten: Vec<u32> = (0..n)
                .map(|_| rng.gen_range(0..=(n * 10) as u32))
                .collect();
            daten.sort_unstable();

            // 2. L berechnen & FanoList aufbauen
            let u = *daten.last().unwrap_or(&0);
            let n_u32 = n as u32;
            let l = if u >= n_u32 && n_u32 > 0 {
                (u / n_u32).ilog2() as usize
            } else {
                0
            };

            let mut fano = FanoList::new(l);
            fano.set_list(&daten);

            // 3. 50 Durchläufe messen (in CPU-Zyklen via _rdtsc)
            for i in 1..=iterations {
                let random_index = rng.gen_range(0..n);

                let start_cycles = unsafe { std::arch::x86_64::_rdtsc() };
                let _wert = fano.select(random_index);
                let end_cycles = unsafe { std::arch::x86_64::_rdtsc() };

                let cycles = end_cycles - start_cycles;

                writeln!(file, "{},{},{},{}", n, i, random_index, cycles)
                    .expect("Fehler beim Schreiben des Datenpunkts");
            }

            println!("✅ Benchmark für N = {} abgeschlossen.", n);
        }

        println!("\n💾 CPU-Zyklen erfolgreich in '{}' gespeichert!", file_path);
    }
}

fn main() {
    let mut daten: Vec<u32> = vec![39, 7, 12, 3, 5, 8, 7, 20, 13, 205, 1235, 123, 456, 27, 134];
    daten.sort_unstable();

    let mut l: usize = 0;

    if let Some(&u) = daten.last() {
        let n = daten.len() as u32;
        print!("U:{u} ");
        print!("N:{n} ");

        let calculated_l = if u >= n { (u / n).ilog2() } else { 0 };
        l = calculated_l as usize;
        println!("L:{l}");
    }

    let mut fano_list = FanoList::new(l);
    fano_list.set_list(&daten);

    println!("\nFanoList Zustand: {:?}", fano_list);

    println!("\n--- Rekonstruierte Werte ---");
    for i in 0..daten.len() {
        println!(
            "Index {i}: Original = {}, Ausgelesen = {}",
            daten[i],
            fano_list.select(i)
        );
    }
    fano_list.print_buckets();
    let fano_bytes = fano_list.size_in_bytes();
    println!("Size: {fano_bytes}");

    // Aufruf der Mess-Methode
    println!("\nStarte CPU-Zyklen Benchmark...");
    FanoList::csv_test();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_set_and_get_low_bit_simple() {
        let mut fano = FanoList::new(3);

        fano.set_low_bit(3, 0);
        fano.set_low_bit(7, 1);
        fano.set_low_bit(4, 2);

        assert_eq!(fano.get_low_bit(0), 3);
        assert_eq!(fano.get_low_bit(1), 7);
        assert_eq!(fano.get_low_bit(2), 4);
    }

    #[test]
    fn test_set_list_with_u32_slice() {
        let mut fano = FanoList::new(3);
        let daten: Vec<u32> = vec![3, 7, 12, 39];

        fano.set_list(&daten);

        // Low-Bits prüfen
        assert_eq!(fano.get_low_bit(0), 3);
        assert_eq!(fano.get_low_bit(1), 7);
        assert_eq!(fano.get_low_bit(2), 4);
        assert_eq!(fano.get_low_bit(3), 7);

        // High-Bits prüfen (0, 0, 1, 4)
        assert_eq!(fano.get_high_bit(0), 0);
        assert_eq!(fano.get_high_bit(1), 0);
        assert_eq!(fano.get_high_bit(2), 1);
        assert_eq!(fano.get_high_bit(3), 4);

        // Vollständige Rekonstruktion prüfen
        assert_eq!(fano.select(0), 3);
        assert_eq!(fano.select(1), 7);
        assert_eq!(fano.select(2), 12);
        assert_eq!(fano.select(3), 39);
    }

    #[test]
    fn test_large_gap_values() {
        let daten: Vec<u32> = vec![10, 500, 10_000, 1_000_000];
        let u = *daten.last().unwrap();
        let n = daten.len() as u32;
        let l = (u / n).ilog2() as usize;

        let mut fano = FanoList::new(l);
        fano.set_list(&daten);

        for (i, &expected) in daten.iter().enumerate() {
            assert_eq!(fano.select(i), expected);
        }
    }

    #[test]
    fn test_l_is_zero() {
        let mut fano = FanoList::new(0);
        fano.set_low_bit(5, 0);

        assert_eq!(fano.get_low_bit(0), 0);
    }
}