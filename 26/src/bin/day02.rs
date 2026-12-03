use std::collections::HashMap;

static SEGMENT: &str = "roygbv";
static CYCLE: usize = SEGMENT.len();

#[derive(Default)]
struct State {
  pos: usize,
  cycles: usize,
}

impl State {
  fn move_to(&mut self, waypoint: usize) {
    self.pos += 1;
    if self.pos >= CYCLE {
      self.cycles += 1;
      self.pos = 0;
    }
    
    if self.pos > waypoint {
      self.cycles += 1;
    }
    self.pos = waypoint;
  }
  
  fn moved(self) -> usize {
    (self.cycles * CYCLE) + self.pos
  }
}
fn main() {
  let program = "rgoogrovyrvrrgyorvrrgroryorvyvrrovyroggoogogoygrovyyogyoovogrvrorogyrogggygooyvvvgygvvygoogoorvoroyovorryorrryryvyygrvrvgrrgoyrgooyovvgggvyrrgoyrrgyvvryrgvyovryogrryrrovyrvoyroovrvgorygyyrgggooggyrryyyygovvoyoyrroryvoorygvgvrryyggrrrvggoovrovyyvgrrygvvygoyyygooyyrroyoyoogggyggyvryvyoggyryvrgoygrogyovvrryyrogrgyvyvoggyryyggyyyryvrgoyvyoygryygorgogygooyrrvggryyyvrrryogvyrgvyggyvyorggoygorrovyyryyyyrogryygvyyvggyvygyogyryoyvggrryorovyyvroyygvgvgryrygggyyyyvggogvgovrovoggvrgyogyvorvroroorrrrrrvryyyyoyvgrgoooggggogryyygrororyvygoorvvyoygyygoyvyygryryvvoooyorrgyovroyorygrrrgrooyooryvyyoogovyyvgrgyyryoroyrgryggvrvyygvggroggyyyrgyovooogyoogvgrroroogyvyryrrgrvoggoryygvvrooorvgyryyvrrrorvgvrygyoogvygyoooryoooyrogoyyovgvrryrgrgyggoygryyoyrggrvgrvyyyggvvrgrvvorvyoyrrooyooooyyoygryrrrgogoggorroovyggyvyygggyggoygovyyyogryyoyvrgyygyoooryyorygrvyvgyyoygyyyyyyovygoyrvygyyvvvvrgyorgyrvrgyryyyoovogggovvyvorrgrogrgorgvgyvygvgggogyrgrrvvyyrvgorgyvorgyryggvgoyvooygrvyrrvrrrvyvyovvyyvoyygyrryrororgrgorvyryoyryryrgyyrgyyyyryovygrrogyovrygyovggygrrvryrovyygrgvyrvgyrorrggvrgovyyoyvogryvg"
    .chars()
    .map(|w| SEGMENT.find(w).expect("unexpected waypoint"))
    .collect::<Vec<usize>>();

  let mut state = State::default();
  for &wp in &program {
    state.move_to(wp);
  }
  println!("{:#?}", state.moved());
  
  let moves = program.len();
  let mut program: HashMap<usize, usize> = program
    .iter()
    .fold(HashMap::<usize, usize>::new(), |mut acc, n| {
      *acc.entry(*n).or_insert(0) += 1;
      acc
    });
  
  let mut state = State::default();
  for _ in 0..moves {
    for wp in (0..CYCLE).into_iter().map(|m| (CYCLE + state.pos - m) % CYCLE) {
      if let Some(remaining) = program.get(&wp) {
        state.move_to(wp);
        if *remaining > 1 {
          program.insert(wp, *remaining - 1);
        }
        else {
          program.remove(&wp);
        }
        break;
      }
    }
  }
  println!("{:#?}", state.moved());
}
