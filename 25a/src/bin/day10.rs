use std::collections::VecDeque;

type Joltage = u32;
type Joltages = Vec<Joltage>;
type Bitmap = u32;
type Button = Bitmap; // of lights it toggles
type ButtonEnabled = bool;
type ButtonCombo = Vec<ButtonEnabled>;

#[derive(Debug)]
pub struct Machine {
    pub lights: Bitmap,
    pub buttons: Vec<Button>,
    pub joltage: Joltages,
}

#[derive(Debug)]
struct State {
    state: u32,
    steps: u32,
}

fn parse_machine(input: &str) -> Machine {
    let mut lights: Bitmap = 0;
    let mut buttons: Vec<Button> = Vec::new();
    let mut joltage: Vec<Joltage> = Vec::new();

    for part in input.split_whitespace() {
        if part.starts_with('[') {
            lights = part
                .trim_matches(['[', ']'])
                .chars()
                .rev()
                .fold(0u32, |acc, c| if c == '.' { acc << 1 } else { (acc << 1) | 1 });
        }
        else if part.starts_with('(') {
            let button: u32 = part
                .trim_matches(['(', ')'])
                .split(',')
                .map(|s| 1 << s.parse::<u32>().unwrap())
                .sum();
            buttons.push(button);
        }
        else if part.starts_with('{') {
            joltage = part
                .trim_matches(['{', '}'])
                .split(',')
                .map(|s| s.parse().unwrap())
                .collect();
        }
    }

    Machine { lights, buttons, joltage }
}

/*
fn solve_b(machine: &Machine) {
    let nbuttons = machine.buttons.len();
    let permutations: Vec<Permutation> = (1u32.. 1u32 << nbuttons)
        .map(|i| (0..nbuttons).rev().map(|bit| (i >> bit) & 1).collect())
        .collect();
    println!("{:#?}", permutations);
}
*/

fn solve_a(machine: &Machine) -> Option<u32> {
    if machine.lights == 0 {
        return Some(0);
    }

    let mut queue = VecDeque::new();
    queue.push_back(State { state: 0, steps: 0 });

    while let Some(head) = queue.pop_front() {
        for &button in &machine.buttons {
            if head.state ^ button == machine.lights {
                return Some(head.steps + 1);
            }
            else {
                queue.push_back(State { state: head.state ^ button, steps: head.steps + 1 });
            }
        }
    }

    None
}

fn main() {
    let machines: Vec<Machine> = include_str!("../../inputs/10.txt")
        .lines()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .map(parse_machine)
        .collect();

    let summed: u32 = machines
        .iter()
        .map(|m| solve_a(&m).unwrap())
        .sum();

    println!("{:#?}", summed);
    
    for machine in &machines {
        solve_b(machine);
    }
}
