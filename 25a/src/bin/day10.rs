use std::collections::VecDeque;

type Joltage = u32;
type Joltages = Vec<Joltage>;
type Lights = Vec<bool>;
type Button = Vec<bool>;
type ButtonEnabled = bool;
type ButtonCombo = Vec<ButtonEnabled>;

/// A phase-one subset and its cost: one press per enabled button.
#[derive(Debug)]
struct Combination {
    buttons: ButtonCombo,
    presses: u32,
}

#[derive(Debug)]
pub struct Machine {
    pub lights: Lights,
    pub buttons: Vec<Button>,
    pub joltage: Joltages,
}

#[derive(Debug)]
struct State {
    state: Lights,
    steps: u32,
}

fn parse_machine(input: &str) -> Machine {
    let mut lights: Lights = Vec::new();
    let mut buttons: Vec<Button> = Vec::new();
    let mut joltage: Vec<Joltage> = Vec::new();

    for part in input.split_whitespace() {
        if part.starts_with('[') {
            lights = part
                .trim_matches(['[', ']'])
                .chars()
                .map(|light| light != '.')
                .collect();
        }
        else if part.starts_with('(') {
            let mut button = vec![false; lights.len()];
            for index in part.trim_matches(['(', ')']).split(',') {
                button[index.parse::<usize>().unwrap()] = true;
            }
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

fn apply(joltages: &Joltages, buttons: &ButtonCombo, machine: &Machine) -> Option<Joltages> {
    let mut result = joltages.clone();
    for (button, &enabled) in buttons.iter().enumerate() {
        if enabled {
            for (joltage, &toggle) in machine.buttons[button].iter().enumerate() {
                if toggle {
                    if result[joltage] == 0 {
                        return None
                    }
                    result[joltage] -= 1;
                }
            }
        }
    }
    
    let all_even = result.iter().all(|&j| j % 2 == 0);
    
    if all_even { Some(result) } else { None }
}

fn minimum(joltages: &Joltages, machine: &Machine, combinations: &[Combination]) -> Option<u32> {
    if joltages.iter().all(|&joltage| joltage == 0) {
        return Some(0);
    }
    let mut best: Option<u32> = None;
    for combination in combinations {
        let Some(mut remainder) = apply(joltages, &combination.buttons, machine) else {
            // overshoot or uneven
            continue;
        };

        // To strip all-even, a button combo must exist that can be applied twice
        for joltage in &mut remainder {
            *joltage /= 2;
        }
        if let Some(remaining) = minimum(&remainder, machine, combinations) {
            let total = combination.presses + 2 * remaining;
            best = if let Some(previous_best) = best {
                Some(previous_best.min(total))
            } else {
                Some(total)
            };
        }
    }

    best
}

fn solve_b(machine: &Machine) -> Option<u32> {
    let nbuttons = machine.buttons.len();
    let combinations: Vec<Combination> = (0usize..1usize << nbuttons)
        .map(|mask| {
            let buttons = (0..nbuttons)
                .map(|bit| ((mask >> bit) & 1) == 1)
                .collect();
            Combination { buttons, presses: u32::from(mask.count_ones()) }
        })
        .collect();

    minimum(&machine.joltage, machine, &combinations)
}

/// Finds the fewest button presses from an all-off light array.
fn solve_a(machine: &Machine) -> Option<u32> {
    if machine.lights.iter().all(|light| !light) {
        return Some(0);
    }

    let mut queue = VecDeque::new();
    queue.push_back(State { state: vec![false; machine.lights.len()], steps: 0 });

    while let Some(head) = queue.pop_front() {
        for button in &machine.buttons {
            let mut state = head.state.clone();
            for (light, toggles) in state.iter_mut().zip(button) {
                if *toggles {
                    *light = !*light;
                }
            }
            if state == machine.lights {
                return Some(head.steps + 1);
            }
            else {
                queue.push_back(State { state, steps: head.steps + 1 });
            }
        }
    }

    None
}

/// Prints the summed minimum button presses for the puzzle input.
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
    
    let summed_b: u32 = machines
        .iter()
        .map(|machine| solve_b(machine).expect("machine has no joltage solution"))
        .sum();
    println!("{:#?}", summed_b);
}

