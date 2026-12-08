// use std::collections::HashSet;
use std::collections::HashMap;
use std::{fs::read_to_string};
use glob::glob;
use itertools::Itertools;
// use std::time::Instant;
use petgraph::graph::{UnGraph, NodeIndex};
use petgraph::algo::dijkstra;
// use petgraph::dot::{Config, Dot};

#[derive(Default, Debug)]
struct Light {
  id: i64,
  row: i64,
  col: i64,
}

#[derive(Default)]
struct Lights {
  graph: UnGraph::<Light, ()>,
  nodes: HashMap<i64, NodeIndex>,
}

fn orient(row: i64, col: i64, orientation: usize) -> (i64, i64) {
  match orientation {
    0 => (row, col),
    1 => (col, -row),
    2 => (-row, -col),
    3 => (-col, row),
    4 => (row, -col),
    5 => (-col, -row),
    6 => (-row, col),
    7 => (col, row),
    _ => unreachable!(),
  }
}

impl Lights {
  pub fn new() -> Self {
    Self { graph: UnGraph::<Light, ()>::new_undirected(), nodes: HashMap::new() }
  }
  
  pub fn node(&mut self, node: i64) -> NodeIndex {
    *self.nodes
      .entry(node)
      .or_insert_with(|| self.graph.add_node(Light { id: node, row: 0, col: 0} ))
  }
  
  pub fn edge(&mut self, u: i64, v: i64) {
    let u = self.node(u);
    let v = self.node(v);
    
    if !self.graph.contains_edge(u, v) {
      self.graph.add_edge(u, v, ());
    }
  }
}

fn solve(path: &str) {
  let mut g = Lights::new();
  
  for conn in read_to_string(path).unwrap().lines() {
    if let Some((u, vs)) = conn.split_once('-') {
      let u:i64 = u.parse().expect("not a number");
      for v in vs.split(',') {
        let v:i64 = v.parse().expect("not a number");
        g.edge(u, v);
      }
    }
  }
  
  let mut placed: Vec<NodeIndex> = g.graph
    .node_indices()
    .filter(|idx| g.graph.edges(*idx).count() == 2)
    .collect();

  
  while placed.len() != g.graph.node_count() {
    let layer: Vec<NodeIndex> = placed
      .iter()
      .copied()
      .flat_map(|u| g.graph.neighbors(u))
      .collect();

    for v in layer {
      if !placed.contains(&v) {
        placed.push(v);
      }
    }
  }
  
  let middle = *placed.last().unwrap();
  println!("part 1: {}: {:?}", path, g.graph[middle].id);
  
  let topleft = *placed.first().unwrap();
  let tl_distance = dijkstra(&g.graph, topleft, None, |_edge| 1);
  let topright: NodeIndex = placed[1..4]
    .iter().copied()
    .map(|corner: NodeIndex| (corner, tl_distance[&corner]))
    .sorted_by_key(|(_, dist)| *dist)
    .map(|(corner, _)| corner)
    .next()
    .expect("topright not found");
  let tr_distance = dijkstra(&g.graph, topright, None, |_edge| 1);
  let width = i64::try_from(tl_distance[&topright]).expect("not a number") + 1;

  let placed = placed
    .iter().copied()
    .sorted_by_key(|node| (tl_distance[node] + tr_distance[node], tl_distance[node]))
    .enumerate()
    .collect::<Vec<_>>();
  for (pos, idx) in placed {
    if let Some(node) = g.graph.node_weight_mut(idx) {
      let pos = i64::try_from(pos).expect("not a number?");
      node.row = pos.div_euclid(width);
      node.col = pos % width;
    }
  }

  let known: [[i64; 2]; 3] = [
    if path.contains("sample") { [11,20]} else { [47, 30] },
    if path.contains("sample") { [10,22]} else { [29, 59] },
    if path.contains("sample") { [12,20]} else { [56, 35] },
  ];
  let home = if path.contains("sample") { 7 } else { 2026 };

  let (orientation, dr, dc) = (0..8)
    .find_map(|orientation| {
      let light = &g.graph[g.nodes[&1]];
      let (row, col) = orient(light.row, light.col, orientation);
      let (dr, dc) = (known[0][0] - row, known[0][1] - col);
      let matches = (2_i64..4).enumerate().all(|(idx, id)| {
        let light = &g.graph[g.nodes[&id]];
        let (row, col) = orient(light.row, light.col, orientation);
        (row + dr, col + dc) == (known[idx+1][0], known[idx+1][1])
      });
      if matches {
        Some((orientation, dr, dc))
      } else {
        None
      }
    })
    .expect("no orientation matches");

  let light = &g.graph[g.nodes[&home]];
  let (row, col) = orient(light.row, light.col, orientation);
  println!("orientation {}, node {home}: ({},{})", orientation, row + dr, col + dc);
}

fn main() {
  for entry in glob("inputs/06*.txt").expect("invalid glob pattern") {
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
