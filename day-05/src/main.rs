use std::collections::HashMap;

use divrem::DivRem;
use input_curler::input_for;

trait Button {
    fn press(&self, input: u32) -> u32;
}

struct Append {
    value: u32,
}
impl Button for Append {
    fn press(&self, input: u32) -> u32 {
        input * 10 + self.value
    }
}

struct Multiply {
    value: u32,
}
impl Button for Multiply {
    fn press(&self, input: u32) -> u32 {
        input * self.value
    }
}

struct Divide {
    value: u32,
}
impl Button for Divide {
    fn press(&self, input: u32) -> u32 {
        input / self.value
    }
}

struct DigitReplace {
    from: char,
    to: char,
}
impl Button for DigitReplace {
    fn press(&self, input: u32) -> u32 {
        input
            .to_string()
            .replace(self.from, &self.to.to_string())
            .parse()
            .unwrap()
    }
}

struct Octify {}
impl Button for Octify {
    fn press(&self, input: u32) -> u32 {
        if input == 0 {
            return 0;
        }

        let mut octal = Vec::<char>::new();
        let mut working = input;

        while working != 0 {
            let (div, rem) = working.div_rem(8);
            octal.push(char::from_digit(rem, 10).unwrap());
            working = div;
        }

        octal.iter().rev().collect::<String>().parse().unwrap()
    }
}

struct Backspace {}
impl Button for Backspace {
    fn press(&self, input: u32) -> u32 {
        input / 10
    }
}

type Buttons = Vec<Box<dyn Button>>;

const SAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

fn main() {
    let data = input_for(5).unwrap();

    let sample_btns = parse_buttons(SAMPLE);
    let sample_one = part_one(&sample_btns);
    println!("Sample part one: {}", sample_one);

    let real_btns = parse_buttons(&data);
    let answer_one = part_one(&real_btns);
    println!("Answer part one: {}", answer_one);

    let sample_two = part_two(&sample_btns);
    println!("Sample part two: {}", sample_two);
    let answer_two = part_two(&real_btns);
    println!("Answer part two: {}", answer_two);
}

fn parse_buttons(input: &str) -> Buttons {
    input
        .split(" ")
        .map(|part| {
            if part.chars().nth(2) == Some(']') {
                Box::new(Append {
                    value: part.chars().nth(1).unwrap().to_digit(10).unwrap(),
                }) as Box<dyn Button>
            } else if part.chars().nth(1) == Some('*') {
                Box::new(Multiply {
                    value: part.chars().nth(2).unwrap().to_digit(10).unwrap(),
                }) as Box<dyn Button>
            } else if part.chars().nth(1) == Some('/') {
                Box::new(Divide {
                    value: part.chars().nth(2).unwrap().to_digit(10).unwrap(),
                }) as Box<dyn Button>
            } else if part.chars().nth(2) == Some('-') {
                Box::new(DigitReplace {
                    from: part.chars().nth(1).unwrap(),
                    to: part.chars().nth(4).unwrap(),
                }) as Box<dyn Button>
            } else if part == "[oct]" {
                Box::new(Octify {}) as Box<dyn Button>
            } else if part == "[bksp]" {
                Box::new(Backspace {}) as Box<dyn Button>
            } else {
                panic!("Couldn't parse")
            }
        })
        .collect()
}

fn part_one(buttons: &Buttons) -> u32 {
    let mut reachable_by_presses = HashMap::<u32, usize>::from([(0, 0)]);

    press_buttons(buttons, &mut reachable_by_presses, 0, 0, Some(3));

    reachable_by_presses.keys().sum()
}

fn part_two(buttons: &Buttons) -> u32 {
    let mut reachable_by_presses = HashMap::<u32, usize>::from([(0, 0)]);

    press_buttons(buttons, &mut reachable_by_presses, 0, 0, None);

    reachable_by_presses.keys().sum()
}

fn press_buttons(
    buttons: &Buttons,
    reachable: &mut HashMap<u32, usize>,
    current: u32,
    length: usize,
    ttl: Option<usize>,
) {
    if ttl == Some(0) {
        return;
    }

    for button in buttons {
        let new = button.press(current);
        let previous = reachable.get(&new);
        if new < 10000 && (previous.is_none() || (ttl.is_some() && previous.unwrap() > &length)) {
            reachable.insert(new, length + 1);
            press_buttons(buttons, reachable, new, length + 1, ttl.map(|t| t - 1));
        }
    }
}
