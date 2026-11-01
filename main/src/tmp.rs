




use rand::prelude::StdRng;
use crate::random_bool_with_probability;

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

