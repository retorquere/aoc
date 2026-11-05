use ndarray::{Array2, Axis};

#[derive(Debug)]
struct Present {
    shape: Array2<i32>,
}

impl Present {
    /// Returns unique rotations and reflections of this present's shape.
    pub fn get_unique_transformations(&self) -> Vec<Array2<i32>> {
        let arr = &self.shape;
        let mut unique = Vec::new();

        // 0 degrees: preserve the original orientation.
        let rot0 = arr.clone();
        // 90 degrees clockwise: transpose, then reverse columns.
        let mut rot90 = arr.t().to_owned();
        rot90.invert_axis(Axis(1));
        // 180 degrees: reverse both rows and columns.
        let mut rot180 = arr.clone();
        rot180.invert_axis(Axis(0));
        rot180.invert_axis(Axis(1));
        // 270 degrees clockwise: transpose, then reverse rows.
        let mut rot270 = arr.t().to_owned();
        rot270.invert_axis(Axis(0));

        // Horizontal flip: left-right mirror, or reflection across a vertical axis.
        let mut flip_h = arr.clone();
        flip_h.invert_axis(Axis(1));
        // 90-degree rotation of the horizontal flip: reflection across one diagonal.
        let mut flip_rot90 = flip_h.t().to_owned();
        flip_rot90.invert_axis(Axis(1));
        // 180-degree rotation of the horizontal flip: top-bottom mirror (vertical flip).
        let mut flip_rot180 = flip_h.clone();
        flip_rot180.invert_axis(Axis(0));
        flip_rot180.invert_axis(Axis(1));
        // 270-degree rotation of the horizontal flip: reflection across the other diagonal.
        let mut flip_rot270 = flip_h.t().to_owned();
        flip_rot270.invert_axis(Axis(0));

        let candidates = [
            rot0,
            rot90,
            rot180,
            rot270,
            flip_h,
            flip_rot90,
            flip_rot180,
            flip_rot270,
        ];

        for matrix in candidates {
            if !unique.contains(&matrix) {
                unique.push(matrix);
            }
        }

        unique
    }
}

#[derive(Debug)]
struct Tree {
    dimensions: Vec<usize>,
    presents: Vec<usize>,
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
            trees.push(Tree {
                dimensions: dimensions
                    .split('x')
                    .map(|dimension| dimension.parse().expect("invalid tree dimension"))
                    .collect(),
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
    let _ = trees;
    println!("{presents:#?}");
}

#[cfg(test)]
mod tests {
    use super::Present;
    use ndarray::array;

    /// Checks that an asymmetric shape produces all eight distinct orientations.
    #[test]
    fn transformations_include_rotations_and_reflections() {
        let present = Present {
            shape: array![[1, 2, 3], [4, 5, 6]],
        };

        assert_eq!(present.get_unique_transformations().len(), 8);
    }

    /// Checks that identical orientations of a symmetric shape are deduplicated.
    #[test]
    fn transformations_deduplicate_symmetric_shapes() {
        let present = Present {
            shape: array![[1, 1], [1, 1]],
        };

        let transformations = present.get_unique_transformations();
        assert_eq!(transformations.len(), 1, "{transformations:?}");
    }
}
