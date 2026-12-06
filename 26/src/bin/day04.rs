use std::fs::read_to_string;
use glob::glob;
use std::time::Instant;

fn solve(path: &str, collapse: bool) {
  let mut barcodes: Vec<String> = read_to_string(path)
    .unwrap()  
    .lines()  
    .map(str::to_owned)
    .collect();

  if collapse {
    barcodes = vec![barcodes.concat()];
  }

  let start = Instant::now();
  // println!("-----------------------------------");
  let mut cost = 0;
  for barcode in barcodes {
    // println!("solving {:?}", barcode);
    'candidate: for l in 1..(barcode.len() + 1) {
      let mut pattern = std::iter::repeat("?").take(l).collect::<String>();
      for (bi, bc) in barcode.chars().enumerate() {
        if bc == '?' { continue }

        let pi = bi % l;
        match pattern.chars().nth(pi) {
          Some(pc) => {
            if pc == '?' {
              pattern.replace_range(pi..pi+1, &bc.to_string());
              // println!("pattern update: {:?}", pattern);
            }
            else if pc == bc {
              // pass
            }
            else {
              // collision
              // println!("collision: barcode {:?}, pattern {:?}", barcode[..bi+1].to_string(), pattern);
              continue 'candidate
            }
          }
          None => {}
        }
      }

      // println!("{:?} fits {:?}, cost {}", pattern, barcode, pattern.len());
      cost += pattern.len();
      break;
    }
  }
  println!("elapsed: {:?}, collapsed: {}, total cost: {}", start.elapsed(), collapse, cost);
}
fn main() {
  for entry in glob("inputs/04*.txt").expect("invalid glob pattern") {
    match entry {
      Ok(path) => {
        if path.is_file() {
          solve(path.to_str().expect("not a file?"), false);
          solve(path.to_str().expect("not a file?"), true);
        }
      }
      Err(e) => eprintln!("Glob error: {e}"),
    }
  }
}
