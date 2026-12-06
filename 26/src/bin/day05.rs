use std::collections::HashSet;
use std::collections::HashMap;
use std::{fs::read_to_string};
use glob::glob;
use std::time::Instant;

#[derive(Debug, Eq, PartialEq, Hash)]
enum Instruction {
  Press{ n: u64 },
  Mult { factor: u64 },
  Div { divisor: u64 },
  Modify { from: String, to: String },
  Oct,
  Bksp,
}

#[derive(Default)]
struct Machine {
  nodes: HashSet<u64>,
  capped: bool,
}

impl Machine {
  pub fn new() -> Self {
    Self { nodes: HashSet::new(), capped: false }
  }
  
  pub fn build_capped(&mut self, instructions: &Vec<Instruction>) {
    self.capped = true;
    let mut frontier: HashSet<u64> = HashSet::new();
    frontier.insert(0);

    while frontier.len() > 0 {
      if let Some(&state) = frontier.iter().next() {
        frontier.remove(&state);

        for instr in instructions {
          let v = self.apply(state, instr);          
          if !self.nodes.contains(&v) {
            frontier.insert(v);
          }
          self.nodes.insert(v);
        }
      }
    }
  }

  pub fn build_shallow(&mut self, instructions: &Vec<Instruction>, max_depth: u64) {
    self.nodes.insert(0);
    for _ in 0..max_depth {
      for u in self.nodes.iter().copied().collect::<Vec<_>>() {
        for instr in instructions {
          let v = self.apply(u, instr);          
          self.nodes.insert(v);
        }
      }
    }
  }

  fn cap(&self, old: u64, new: u64) -> u64 {
    if !self.capped || new < 10000 { new } else { old }
  }

  fn apply(&self, state: u64, instr: &Instruction) -> u64 {
    match instr {
      Instruction::Press{ n } => self.cap(state, state * 10 + n),
      Instruction::Mult { factor } => self.cap(state, state * factor),
      Instruction::Div { divisor } => state.div_euclid(*divisor),
      Instruction::Modify { from, to} => state.to_string().replace(from, to).parse::<u64>().unwrap_or_else(|err| { panic!("could not parse {state:?} after {from:?} -> {to:?} as u64: {err}") }),
      Instruction::Oct => self.cap(state, format!("{:o}", state).parse::<u64>().unwrap_or_else(|err| { panic!("could not convert {state:?} to octal: {err}") })),
      Instruction::Bksp => state.div_euclid(10),
    }
  }
}

fn solve(path: &str) {
  let instructions: Vec<Instruction> = read_to_string(path)
    .unwrap()
    .split('[')
    .skip(1)
    .filter_map(|token| {
      let (op, _) = token.split_once(']')?;
      let instr = match op.chars().next()? {
        '*' => Instruction::Mult { factor: op[1..].parse().ok()? },
        '/' => Instruction::Div { divisor: op[1..].parse().ok()? },
        'o' => Instruction::Oct,
        'b' => Instruction::Bksp,
        _ => {
          if let Some((from, to)) = op.split_once("->") {
            Instruction::Modify { from: from.to_owned(), to: to.to_owned() }
          }
          else {
            Instruction::Press { n: op.parse().ok()? }
          }
        },
      };
      Some(instr)
    })
    .collect();
  
  let mut start = Instant::now();
  let mut m = Machine::new();
  m.build_shallow(&instructions, 3);
  println!("part 1 {:?}: {:?} ({:?})", path, m.nodes.iter().copied().sum::<u64>(), start.elapsed());

  start = Instant::now();
  m = Machine::new();
  m.build_capped(&instructions);
  println!("part 2 {:?}: {:?} ({:?})", path, m.nodes.iter().copied().sum::<u64>(), start.elapsed());
}

fn main() {
  for entry in glob("inputs/05*.txt").expect("invalid glob pattern") {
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
