fn main() {
    let mut k2tree = K2Tree::new(8);

    println!(" ");
    println!("Check 0");
    k2tree.check(7, 7);

    println!("Check 1");
    k2tree.check(7, 0);

    println!(" ");
    println!("neighbour 0");
    k2tree.neighbours(0);
    println!("neighbour 1");
    k2tree.neighbours(1);
    println!("neighbour 2");
    k2tree.neighbours(2);
    println!("neighbour 3");
    k2tree.neighbours(3);
    println!("neighbour 4");
    k2tree.neighbours(4);
    println!("neighbour 5");
    k2tree.neighbours(5);
    println!("neighbour 6");
    k2tree.neighbours(6);
    println!("neighbour 7");
    k2tree.neighbours(7);
    // check
}

fn create_leaf(quadrant: &[u8; 4]) -> Option<Node> {
    let sum = quadrant[0] + quadrant[1] + quadrant[2] + quadrant[3];
    if sum == 0 {
        return None;
    }
    Some(Node::Leaf(Leaf::new(
        quadrant[0],
        quadrant[1],
        quadrant[2],
        quadrant[3],
    )))
}

pub struct K2Tree {
    max_size: usize,
    root: Option<Box<Node>>,
}

impl K2Tree {
    fn new(max_size: usize) -> K2Tree {
        let n = 8;
        let k = 2;
        let kn = n / k; // 4

        let input_array: [u8; 64] = [
            1, 1, 1, 0, 0, 0, 0, 1, // row 0
            1, 0, 0, 1, 0, 0, 0, 0, // row 1
            1, 0, 0, 0, 0, 0, 0, 0, // row 2
            0, 0, 0, 0, 0, 0, 0, 0, // row 3
            0, 0, 0, 0, 1, 0, 0, 0, // row 4
            0, 0, 0, 0, 0, 0, 0, 0, // row 5
            0, 0, 0, 0, 0, 0, 0, 0, // row 6
            0, 0, 0, 0, 0, 0, 1, 1, // row 7
        ];

        // 1. Die 16 Leafs (je 2x2) im 4x4-Grid erzeugen
        let mut leafs: [Option<Box<Node>>; 16] = std::array::from_fn(|_| None);

        let mut block_i = 0;
        for y in 0..kn {
            for x in 0..kn {
                let start_x = x * k;
                let start_y = y * k;

                // Zeile = y, Spalte = x -> Index = y * n + x
                let top_left = input_array[start_y * n + start_x];
                let top_right = input_array[start_y * n + (start_x + 1)];
                let bottom_left = input_array[(start_y + 1) * n + start_x];
                let bottom_right = input_array[(start_y + 1) * n + (start_x + 1)];

                let leaf_block = [top_left, top_right, bottom_left, bottom_right];
                leafs[block_i] = create_leaf(&leaf_block).map(Box::new);
                block_i += 1;
            }
        }

        // 2. Die 4 mittleren Branches (je 4x4) aus dem 4x4-Leaf-Grid bauen
        let mut middle_branches: [Option<Box<Node>>; 4] = [None, None, None, None];

        let mut i = 0;
        for y in 0..k {
            for x in 0..k {
                let start_x = x * k;
                let start_y = y * k;

                let top_left = leafs[start_y * kn + start_x].take();
                let top_right = leafs[start_y * kn + (start_x + 1)].take();
                let bottom_left = leafs[(start_y + 1) * kn + start_x].take();
                let bottom_right = leafs[(start_y + 1) * kn + (start_x + 1)].take();

                middle_branches[i] =
                    Branch::new(top_left, top_right, bottom_left, bottom_right).map(Box::new);
                i += 1;
            }
        }

        // 3. Wurzel aus den 4 mittleren Branches bauen
        let [b0, b1, b2, b3] = middle_branches;
        let root = Branch::new(b0, b1, b2, b3);

        K2Tree {
            max_size,
            root: root.map(Box::new),
        }
    }

    fn check(&mut self, x: u8, y: u8) {
        if let Some(root) = self.root.as_mut() {
            root.check(x, y, self.max_size as u8);
        }
    }

    fn neighbours(&mut self, row_x: u8) {
        if let Some(root) = self.root.as_mut() {
            root.neigbours(row_x, self.max_size as u8, 0);
        }
    }
}

enum Node {
    Leaf(Leaf),
    Branch(Branch),
}

impl Node {
    pub fn neigbours(&mut self, x: u8, size: u8, add: u8) {
        let new_size = size / 2;
        let new_add = add + new_size;
        match self {
            Node::Leaf(leaf) => {
                if x >= new_size {
                    if leaf.value_1 > 0 { println!("({})", add) }
                    if leaf.value_3 > 0 { println!("({})", add + 1) }
                } else {
                    if leaf.value_0 > 0 { println!("({})", add) }
                    if leaf.value_2 > 0 { println!("({})", add + 1) }
                }
            }
            Node::Branch(branch) => {
                if x >= new_size {
                    // check right 1 and 3
                    // X 1
                    // X 3
                    if let Some(b1) = &mut branch.branch_1 {
                        b1.neigbours(x - new_size, new_size, add);
                    }
                    if let Some(b3) = &mut branch.branch_3 {
                        b3.neigbours(x - new_size, new_size, new_add);
                    }
                } else {
                    // check left 0 and 2
                    // 0 X
                    // 2 X
                    if let Some(b0) = &mut branch.branch_0 {
                        b0.neigbours(x, new_size, add);
                    }
                    if let Some(b2) = &mut branch.branch_2 {
                        b2.neigbours(x, new_size, new_add);
                    }
                }
            }
        }
    }

    pub fn check(&mut self, x: u8, y: u8, size: u8) -> u8 {
        // size = 8 first run
        match self {
            Node::Leaf(leaf) => {
                let value = if x == 0 && y == 0 {
                    leaf.value_0
                } else if x == 1 && y == 0 {
                    leaf.value_1
                } else if x == 0 && y == 1 {
                    leaf.value_2
                } else {
                    leaf.value_3
                };

                println!("check: {} {} {}", x, y, value);
                value
            }
            Node::Branch(branch) => {
                let new_size = size / 2;
                println!("check: {} {} {}", x, y, new_size);
                if x < new_size && y < new_size {
                    // top left
                    if let Some(b0) = &mut branch.branch_0 {
                        b0.check(x, y, new_size)
                    } else {
                        println!("check 0");
                        0
                    }
                } else if x >= new_size && y < new_size {
                    // top right
                    if let Some(b1) = &mut branch.branch_1 {
                        b1.check(x - new_size, y, new_size)
                    } else {
                        println!("check 0");
                        0
                    }
                } else if x < new_size && y >= new_size {
                    // bottom left
                    if let Some(b2) = &mut branch.branch_2 {
                        b2.check(x, y - new_size, new_size)
                    } else {
                        println!("check 0");
                        0
                    }
                } else {
                    // bottom right
                    if let Some(b3) = &mut branch.branch_3 {
                        b3.check(x - new_size, y - new_size, new_size)
                    } else {
                        println!("check 0");
                        0
                    }
                }
            }
        }
    }

    pub fn draw(&self, mut detph: u8) {
        match self {
            Node::Leaf(leaf) => {
                print!(
                    "[{};{};{};{}]",
                    leaf.value_0, leaf.value_1, leaf.value_2, leaf.value_3
                );
            }
            Node::Branch(branch) => {
                println!("[({}) ", detph);
                detph += 1;
                // Muster: Some(neuer_variablenname) = der_option_wert
                if let Some(b0) = &branch.branch_0 {
                    // Hier drin existiert `child` und ist ausgepackt!
                    b0.draw(detph);
                } else {
                    print!("[_0]");
                }
                if let Some(b1) = &branch.branch_1 {
                    b1.draw(detph);
                } else {
                    print!("[_1]");
                }
                if let Some(b2) = &branch.branch_2 {
                    b2.draw(detph);
                } else {
                    print!("[_2]");
                }
                if let Some(b3) = &branch.branch_3 {
                    b3.draw(detph);
                } else {
                    println!("[_3]");
                }

                print!(" ({})]", detph - 1);
            }
        }
    }

    fn draw_children(&self, prefix: &str, _is_last: bool) {}
}

pub struct Leaf {
    value_0: u8,
    value_1: u8,
    value_2: u8,
    value_3: u8,
}

impl Leaf {
    fn new(value_0: u8, value_1: u8, value_2: u8, value_3: u8) -> Leaf {
        Self {
            value_0,
            value_1,
            value_2,
            value_3,
        }
    }
}

pub struct Branch {
    branch_0: Option<Box<Node>>,
    branch_1: Option<Box<Node>>,
    branch_2: Option<Box<Node>>,
    branch_3: Option<Box<Node>>,
}

impl Branch {
    fn new(
        b0: Option<Box<Node>>,
        b1: Option<Box<Node>>,
        b2: Option<Box<Node>>,
        b3: Option<Box<Node>>,
    ) -> Option<Node> {
        //return none if child is empty
        if b0.is_none() && b1.is_none() && b2.is_none() && b3.is_none() {
            return None;
        }

        Some(Node::Branch(Self {
            branch_0: b0,
            branch_1: b1,
            branch_2: b2,
            branch_3: b3,
        }))
    }
}