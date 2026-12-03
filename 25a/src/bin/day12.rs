use ndarray::{Array2};

#[derive(Debug)]
struct Present {
    shape: Array2<i32>,
}

impl Present {
    /// Counts occupied cells in this present's shape.
    pub fn area(&self) -> usize {
        self.shape.iter().filter(|&&cell| cell == 1).count()
    }
}

#[derive(Debug)]
struct Tree {
    dimensions: (usize, usize),
    presents: Vec<usize>,
}

impl Tree {
    fn area(&self) -> usize {
        self.dimensions.0 * self.dimensions.1
    }
  }
/// Parses the present shapes and tree requirements from the puzzle input.
fn parse_input(input: &str) -> (Vec<Present>, Vec<Tree>) {
    let mut presents = Vec::new();
    let mut trees = Vec::new();
    let mut shape_rows: Vec<Vec<i32>> = Vec::new();

    for line in input.lines().map(str::trim).filter(|line| !line.is_empty()) {
        if line.contains('x') {
            let (dimensions, quantities) = line
                .split_once(": ")
                .expect("tree row must contain dimensions and quantities");
            let (width, height) = dimensions
                .split_once('x')
                .expect("tree dimensions must contain width and height");
            trees.push(Tree {
                dimensions: (
                    width.parse().expect("invalid tree width"),
                    height.parse().expect("invalid tree height"),
                ),
                presents: quantities
                    .split_whitespace()
                    .map(|quantity| quantity.parse().expect("invalid present quantity"))
                    .collect(),
            });
        } else if line.contains(':') {
            if !shape_rows.is_empty() {
                presents.push(finalize_present(&mut shape_rows));
            }
        } else {
            shape_rows.push(
                line.chars()
                    .map(|cell| match cell {
                        '#' => 1,
                        '.' => 0,
                        _ => panic!("invalid present cell: {cell}"),
                    })
                    .collect(),
            );
        }
    }

    if !shape_rows.is_empty() {
        presents.push(finalize_present(&mut shape_rows));
    }

    (presents, trees)
}

/// Converts accumulated row-major cells into an ndarray matrix.
fn finalize_present(rows: &mut Vec<Vec<i32>>) -> Present {
    let row_count = rows.len();
    let column_count = rows.first().expect("present must have rows").len();
    let cells: Vec<i32> = rows.drain(..).flatten().collect();

    Present {
        shape: Array2::from_shape_vec((row_count, column_count), cells)
            .expect("present rows must have consistent lengths"),
    }
}

/// Prints the parsed present shapes, matching the exploratory Python script.
fn main() {
    let (presents, trees) = parse_input(include_str!("../../inputs/12.txt"));

    let mut unfit = 0;
    let mut trivial = 0;
    for tree in &trees {
        let minimum: usize = tree
            .presents
            .iter()
            .enumerate()
            .map(|(index, &quantity)| quantity * presents[index].area())
            .sum();
        if minimum > tree.area() {
            unfit += 1;
        }

        let units: usize = tree
            .presents
            .iter()
            .sum();
        if units <= (tree.dimensions.0 / 3) * (tree.dimensions.1 / 3) {
            trivial += 1;
        }
    }
    println!("Unfit trees: {}", unfit);
    println!("Trivial trees: {}", trivial);
}
