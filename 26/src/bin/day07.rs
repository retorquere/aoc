use std::collections::{HashMap, HashSet};
use std::{fs::read_to_string};
use std::path::Path;
use glob::glob;
use itertools::Itertools;
// use std::time::Instant;
use petgraph::graph::{DiGraph, NodeIndex};
use petgraph::{algo};
use petgraph::visit::{Bfs, Walker};
use rhai::{Array, Engine};

#[derive(Default)]
struct Program {
  graph: DiGraph::<Option<String>, ()>,
  nodes: HashMap<String, NodeIndex>,
  z3_source: String,
  z3_points: HashSet<String>,
}

impl Program {
  pub fn statement(&mut self, stmt: &str) {
    if self.is_at(stmt) { return }
    if self.is_from(stmt) { return }
    if self.is_between(stmt) { return }
    panic!("unrecognized statement {stmt:?}");
  }
  
  fn is_at(&mut self, stmt: &str) -> bool {
    if let Some((var, pos)) = stmt.split_once(" is at ") {
      if let Some((row, col)) = pos.split_once(',') {
        let code = format!("let {} = [{}.0, {}.0];", var, row, col);
        self.code(&var.to_string(), &code);
        self.z3_point(var);
        self.z3_source.push_str(&format!(
          "(assert (= {var}_row {}))\n(assert (= {var}_col {}))\n",
          self.z3_num(row),
          self.z3_num(col),
        ));
        return true
      }
    }
    false
  }

  fn is_from(&mut self, stmt: &str) -> bool {
    if let Some((var, shift)) = stmt.split_once(" is ") {
      if let Some((delta, reference)) = shift.split_once(" from ") {
        if let Some((dr, dc)) = delta.split_once(',') {
          let code = format!("let {} = [{}[0] + {}.0, {}[1] + {}.0];", var, reference, dr, reference, dc);
          self.code(&var.to_string(), &code);
          self.z3_point(var);
          self.z3_point(reference);
          self.z3_source.push_str(&format!(
            "(assert (= {var}_row (+ {reference}_row {})))\n\
             (assert (= {var}_col (+ {reference}_col {})))\n",
            self.z3_num(dr),
            self.z3_num(dc),
          ));
          let var = self.node(&var.to_string());
          let reference = self.node(&reference.to_string());
          self.graph.add_edge(var, reference, ());
          return true
        }
      }
    }
    false
  }

  fn is_between(&mut self, stmt: &str) -> bool {
    if let Some((var, references)) = stmt.split_once(" is between ") {
      if let Some((one, two)) = references.split_once(" and ") {
        let code = format!("let {} = [ ({}[0] + {}[0])/2.0, ({}[1] + {}[1])/2.0 ];", var, one, two, one, two);
        self.code(&var.to_string(), &code);
        self.z3_point(var);
        self.z3_point(one);
        self.z3_point(two);
        self.z3_source.push_str(&format!(
          "(assert (= (* 2.0 {var}_row) (+ {one}_row {two}_row)))\n\
           (assert (= (* 2.0 {var}_col) (+ {one}_col {two}_col)))\n",
        ));
        let var = self.node(&var.to_string());
        let one = self.node(&one.to_string());
        let two = self.node(&two.to_string());
        self.graph.add_edge(var, one, ());
        self.graph.add_edge(var, two, ());
        return true
      }
    }
    false
  }
  
  fn node(&mut self, node: &String) -> NodeIndex {
    let node = node.clone();
    *self.nodes
      .entry(node)
      .or_insert_with(|| self.graph.add_node(None))
  }
  
  fn code(&mut self, var: &String, code: &String) {
    let var = self.node(&var);
    self.graph[var] = Some(code.to_owned());
  }

  fn z3_point(&mut self, name: &str) {
    if self.z3_points.insert(name.to_string()) {
      self.z3_source.push_str(&format!(
        "(declare-const {name}_row Real)\n(declare-const {name}_col Real)\n"
      ));
    }
  }

  fn z3_num(&self, value: &str) -> String {
    let value = value.strip_prefix('+').unwrap_or(value);
    if let Some(value) = value.strip_prefix('-') {
      format!("(- {value}.0)")
    } else {
      format!("{value}.0")
    }
  }

  pub fn z3_script(&self, secondary: &str) -> String {
    let mut script = self.z3_source.clone();
    script.push_str(&format!(
      "(check-sat)\n(get-value ({secondary}_row {secondary}_col))\n"
    ));
    script
  }
}



fn solve(path: &str) {
  let mut p = Program::default();
  p.z3_source.push_str("(set-logic QF_LRA)\n");
  
  for stmt in read_to_string(path).unwrap().lines() {
    p.statement(stmt);
  }
  let reachable: Vec<_> = Bfs::new(&p.graph, p.nodes["SHOVEL"]).iter(&p.graph).collect();

  let order: Vec<_> = algo::toposort(&p.graph, None).expect("Graph contains cycles")
    .into_iter()
    .filter(|idx| reachable.contains(idx))
    .rev()
    .collect();
  let mut code: String = order
    .iter()
    .map(|i| p.graph[*i].as_ref().expect("missing statement"))
    .join("\n");
  code.push_str("\nSHOVEL");
  println!("{}", code);

  let pos = Engine::new().eval::<Array>(&code).expect("failed to evaluate position");
  println!("path: {}, target: SHOVEL, pos: {:?}", path, pos);

  let secondary = if path.contains("sample") { "D" } else { "X" };
  let input_name = Path::new(path)
    .file_stem()
    .and_then(|name| name.to_str())
    .expect("input path has no file name");
  let script_path = format!("{input_name}-{secondary}.smt2");
  std::fs::write(&script_path, p.z3_script(secondary))
    .expect("failed to write Z3 script");
}

fn main() {
  for entry in glob("inputs/07*.txt").expect("invalid glob pattern") {
    println!("{:?}", entry);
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
