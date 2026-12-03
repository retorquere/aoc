use std::collections::HashMap;
use itertools::Itertools;

fn main() {
  let crates: Vec<u32> = include_str!("../../inputs/01.txt")
    .lines()
    .map(|n| n.parse().unwrap())
    .collect();

  let freq: Vec<(u32, u32)> = crates
    .iter()
    .fold(HashMap::<u32, u32>::new(), |mut acc, n| {
      *acc.entry(*n).or_insert(0) += 1;
      acc
    })
    .iter()
    .map(|(&k, &v)| (k, v))
    .collect();

  let most = freq
    .clone()
    .into_iter()
    .sorted_by_key(|&(_, v)| std::cmp::Reverse(v))
    .take(3)
    .map(|(k, _)| k)
    .product::<u32>();
  let least = freq
    .clone()
    .into_iter()
    .sorted_by_key(|&(_, v)| v)
    .take(3)
    .map(|(k, _)| k)
    .product::<u32>();

  println!("{:#?}", most);
  println!("{:#?}", least);
}
