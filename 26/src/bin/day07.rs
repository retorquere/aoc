// use std::collections::HashSet;
use std::collections::HashMap;
use std::{fs::read_to_string};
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
}

fn solve(path: &str) {
  let mut p = Program::default();
  
  for stmt in read_to_string(path).unwrap().lines() {
    p.statement(stmt);
  }
  let secondary = if path.contains("sample") { "D" } else { "X" };
  for target in ["SHOVEL", secondary] {
    let reachable: Vec<_> = Bfs::new(&p.graph, p.nodes[target]).iter(&p.graph).collect();

    let order: Vec<_> = algo::toposort(&p.graph, None).expect("Graph contains cycles")
      .into_iter()
      .filter(|idx| reachable.contains(idx))
      .rev()
      .collect();
    let mut code: String = order
      .iter()
      .map(|i| p.graph[*i].as_ref().expect("missing statement"))
      .join("\n");
    code.push_str(&format!("\n{target}"));
    println!("{}", code);

    let pos = Engine::new().eval::<Array>(&code).expect("failed to evaluate position");
    println!("path: {}, target: {}, pos: {:?}", path, target, pos);
  }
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
