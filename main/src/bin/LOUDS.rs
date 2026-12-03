
pub struct Baum
{
    baum: u64,
    pos: u32,
}


impl Baum{

    pub fn new() -> Baum {
        Self{
            baum: 1, // 000 01b0
            pos: 2   // __| __
        }
    }

    pub fn parent(&self,node_index:u32)->Option<u32>{
        if node_index <= 1 {
            return None; // Wurzel hat keinen Vater
        }
        // 1. Finde die `node_index`-te Eins (unsere eigene eingehende Kante)
        let pos_of_one = self.select1(node_index)?;

        // 2. Zähle, wie viele Nullen bis hierhin schon da waren (= Vater-ID!)
        // Da von Index 0 bis `pos_of_one` insgesamt `pos_of_one + 1` Bits liegen
        // und davon genau `node_index` Stück Einsen sind, ist der Rest die Anzahl der Nullen:
        let zeros_before = (pos_of_one + 1) - node_index;

        Some(zeros_before)
    }


    pub fn print_baum(&self){
        println!("Baum: {0:0b}\n", self.baum);
    }
    pub fn add_element(&mut self,count:u32){
        if count > 0{
            let mut startmask = 1u64 << self.pos;
            for _i in 0..count{

                // set
                self.baum = self.baum | startmask;
                startmask = startmask << 1;
            }
        }
        self.pos += count+1;
    }

    pub fn rank1(&self,index:u32)->u32{

        let mask = if index >= 63 {
            u64::MAX
        } else {
            (1u64 << (index + 1)) - 1
        };
        (self.baum & mask).count_ones()
    }

    pub fn is_degree(&self,_node_index: u32)->bool{

        true
    }
    pub fn is_leaf(&self, node_index: u32) -> bool {
        // Wir suchen die Null VOR dem Knoten und die Null AM ENDE des Knotens
        if let (Some(start_zero), Some(end_zero)) = (
            self.select0(node_index),
            self.select0(node_index + 1),
        ) {
            // Wenn end_zero - start_zero == 1 ist, stehen zwei Nullen direkt nebeneinander -> Blatt!
            end_zero - start_zero == 1
        } else {
            // Fallback, falls node_index ungültig ist
            false
        }
    }
    // Hilfsfunktion: arbeitet auf einem beliebigen u64-Bitvektor
    fn select1_in(bits: u64, amount: u32) -> Option<u32> {
        if amount == 0 || amount > bits.count_ones() {
            return None;
        }

        let mut start: u32 = 0;
        let mut end: u32 = 63;

        while start <= end {
            let mid = start + (end - start) / 2;
            let mask = if mid >= 63 { u64::MAX } else { (1u64 << (mid + 1)) - 1 };
            let count = (bits & mask).count_ones();

            if count >= amount {
                if mid == 0 {
                    return Some(0);
                }
                end = mid - 1;
            } else {
                start = mid + 1;
            }
        }
        Some(start)
    }

    // Dein normales select1:
    pub fn select1(&self, amount: u32) -> Option<u32> {
        Self::select1_in(self.baum, amount)
    }

    // Dein select0 – ruft einfach select1 auf dem invertierten Baum (!self.baum) auf!
    pub fn select0(&self, amount: u32) -> Option<u32> {
        // Wichtig: `!self.baum` macht auch die ungenutzten Bits ab `self.pos` zu 1en!
        // Deshalb begrenzen wir das Ergebnis auf den gültigen Bereich (< self.pos):
        let idx = Self::select1_in(!self.baum, amount)?;
        if idx < self.pos {
            Some(idx)
        } else {
            None
        }
    }

}


fn main() {
    let mut baum = Baum::new();
    baum.print_baum();
    baum.add_element(3);
    baum.print_baum();

    baum.add_element(2);
    baum.print_baum();

    baum.add_element(3);
    baum.print_baum();

    baum.add_element(1);
    baum.print_baum();

}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parent() {
        let mut baum = Baum::new();
        // Dein Beispielbaum:
        //       1 (a)
        //     / | \
        //    2  3  4  (b, c, d)
        //      / \
        //     5   6   (f, g)
        baum.add_element(3); // Knoten 1 (a): 3 Kinder
        baum.add_element(0); // Knoten 2 (b): 0 Kinder
        baum.add_element(2); // Knoten 3 (c): 2 Kinder
        baum.add_element(0); // Knoten 4 (d): 0 Kinder
        baum.add_element(0); // Knoten 5 (f): 0 Kinder
        baum.add_element(0); // Knoten 6 (g): 0 Kinder

        // Wurzel & ungültige IDs haben keinen Vater:
        assert_eq!(baum.parent(0), None);
        assert_eq!(baum.parent(1), None);

        // Kinder von 1 (a):
        assert_eq!(baum.parent(2), Some(1));
        assert_eq!(baum.parent(3), Some(1));
        assert_eq!(baum.parent(4), Some(1));

        // Kinder von 3 (c):
        assert_eq!(baum.parent(5), Some(3));
        assert_eq!(baum.parent(6), Some(3));

        // Knoten existiert gar nicht im Baum:
        assert_eq!(baum.parent(7), None);
    }
    #[test]
    fn test_empty_tree(){
        let baum = Baum::new();
        assert_eq!(baum.pos, 2);
    }

    #[test]
    fn test_is_leaf(){

        let mut baum = Baum::new();
        // 0b01
        baum.add_element(1);
        // 01 01
        baum.add_element(2);
        // 011 01 01
        baum.add_element(0);
        // 0 011 01 01

        assert_eq!(baum.is_leaf(0), false);
        assert_eq!(baum.is_leaf(1), false);
        assert_eq!(baum.is_leaf(2), false);
        assert_eq!(baum.is_leaf(3), true);


    }
    #[test]
    fn test_add_element(){

        let mut baum = Baum::new();
        // 01
        assert_eq!(baum.pos, 2);
        baum.add_element(3);
        // 0111 01
        assert_eq!(baum.pos, 6);

        baum.print_baum();
        assert_eq!(baum.baum,0b11101);
        baum.print_baum();

        // 011 0111 01
        baum.add_element(2);
        assert_eq!(baum.pos, 9);
        baum.print_baum();
        assert_eq!(baum.baum,0b11011101);

        baum.add_element(0);
        baum.print_baum();
        assert_eq!(baum.baum,0b0011011101);
        // 0 011 0111 01
    }

    #[test]
    fn test_rank1(){

        let mut baum = Baum::new();
        // 01
        // rank1 (10) = 1
        assert_eq!(baum.rank1(10), 1);
        baum.add_element(3);
        // 011101
        // rank1 (10) = 4
        assert_eq!(baum.rank1(10),4);
        assert_eq!(baum.rank1(1),1);
    }
    #[test]
    fn test_select1() {
        let mut baum = Baum::new();
        // Binär (rechts nach links): 01 -> Bit 0 = 1, Bit 1 = 0
        assert_eq!(baum.select1(1), Some(0));

        baum.add_element(3);
        // Binär (rechts nach links): 011101
        // Bit 0 = 1 (1. Eins)
        // Bit 1 = 0
        // Bit 2 = 1 (2. Eins)
        // Bit 3 = 1 (3. Eins)
        // Bit 4 = 1 (4. Eins)
        // Bit 5 = 0
        assert_eq!(baum.select1(2), Some(2));
        assert_eq!(baum.select1(3), Some(3));
        assert_eq!(baum.select1(4), Some(4));
        assert_eq!(baum.select1(5), None);
    }

    #[test]
    fn test_select0() {
        let mut baum = Baum::new();
        // Binär (rechts nach links): 01 -> Bit 0 = 1, Bit 1 = 0
        println!("1");
        assert_eq!(baum.select1(1), Some(0));

        baum.add_element(3);
        // Binär (rechts nach links): 011101
        // Bit 0 = 1
        // Bit 1 = 0 (1.)
        // Bit 3 = 1
        // Bit 4 = 1
        // Bit 5 = 0 (2.)
        println!("2");
        assert_eq!(baum.select0(1), Some(1));
        println!("3");
        assert_eq!(baum.select0(2), Some(5));
        println!("4");
        assert_eq!(baum.select0(5), None);
    }

    #[test]
    fn test_allways_true() {
        assert_eq!(1,1);
    }
}