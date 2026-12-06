use std::fs::read_to_string;
use glob::glob;

struct Forest {
  map: Vec<Vec<char>>,
  rows: i64,
  cols: i64,
}
impl Forest {
  pub fn new(filename: &str) -> Self {
    let map: Vec<Vec<char>> = read_to_string(filename)
      .unwrap()  
      .lines()  
      .map(|line: &str| line.chars().collect::<Vec<char>>() )
      .collect();

    let rows = map[0].len() as i64;
    let cols = map.len() as i64;

    Self { map, cols, rows }
  }

  pub fn at(&self, row: i64, col: i64) -> char {
    let (Ok(row), Ok(col)) = (usize::try_from(row), usize::try_from(col))
    else { return '.'; };

    self.map
      .get(row)
      .and_then(|row| row.get(col))
      .copied()
      .unwrap_or('.')
  }
  
  pub fn aligned(&self) -> i64 {
    let mut count: i64 = 0;
    let maxsize = self.rows.min(self.cols);

    for row in 0..self.rows {
      for col in 0..self.cols {
        for size in 1..maxsize {
          if self.at(row, col) != '#' { continue; }
          if self.at(row, col+ size) != '#' { continue; }
          if self.at(row + size, col) != '#' { continue; }
          if self.at(row + size, col + size) != '#' { continue; }
          count += 1;
        }
      }
    }
    count
  }

  fn index(&self, r: i64, c: i64) -> i64 {
    self.cols * r + c
  }

  pub fn unaligned(&self) -> i64 {
    let mut count: i64 = 0;
    for r1 in 0..self.rows {
      for c1 in 0..self.cols {
        if self.at(r1, c1) != '#' { continue; }

        for r2 in 0..self.rows {
          for c2 in 0..self.cols {
            if self.at(r2, c2) != '#' { continue; }

            let dr = r2 - r1;
            let dc = c2 - c1;

            if dr == 0 && dc == 0 {
              continue;
            }

            // println!("d: {},{}", dr, dc);
            
            let r3 = r2 - dc;
            let c3 = c2 + dr;
            let r4 = r1 - dc;
            let c4 = c1 + dr;
            // println!("{},{} - {},{} - {},{} - {},{}", r1, c1, r2, c2, r3, c3, r4, c4);
            if self.at(r3, c3) == '#' && self.at(r4, c4) == '#' {
              count += 1;
              // println!("= {}", count);
            }
          }
        }
      }
    }
    count / 4
  }
}

fn solve(path: &str) {
  let forest = Forest::new(path);
  println!("{}: aligned: {}, unaligned: {}", path, forest.aligned(), forest.unaligned());
}
fn main() {
  for entry in glob("inputs/03*.txt").expect("invalid glob pattern") {
    match entry {
      Ok(path) => {
        if path.is_file() {
          solve(path.to_str().expect("not a file?"));
        }
      }
      Err(e) => eprintln!("Glob error: {e}"),
    }
  }
}
