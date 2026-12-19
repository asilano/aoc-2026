use std::collections::HashSet;

use input_curler::input_for;
use regex::Regex;

const SAMPLE: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

// acc = sign * prev + summand => prev = (acc - summand) * sign

struct Calculation {
    acc_multi: i64,
    summand: i64,
    condition: Box<dyn Fn(i64) -> bool>,
}
impl Calculation {
    pub fn apply(&self, acc: i64) -> i64 {
        if (self.condition)(acc) {
            acc * self.acc_multi + self.summand
        } else {
            acc
        }
    }

    pub fn unapply(&self, acc: i64) -> HashSet<i64> {
        // The only way to get here is to have performed the addition, so long as the pre-acc satisfies the
        // condition; or to not perform the addition so long as the current acc doesn't satisfy the condition
        let previous = (acc - self.summand) * self.acc_multi;

        let mut response = HashSet::new();
        if (self.condition)(previous) {
            response.insert(previous);
        }
        if !(self.condition)(acc) {
            response.insert(acc);
        }
        response
    }
}

fn main() {
    let data = input_for(11).unwrap();

    let calculations = parse_code(SAMPLE);
    let result = calculations.iter().fold(2026, |acc, calc| calc.apply(acc));
    println!("Sample one: {}", result);
    let result = part_two(&calculations);
    println!("Sample two: {}", result);

    let calculations = parse_code(&data);
    let result = calculations.iter().fold(2026, |acc, calc| calc.apply(acc));
    println!("Answer one: {}", result);
    let result = part_two(&calculations);
    println!("Answer two: {}", result);
}

fn parse_code(input: &str) -> Vec<Calculation> {
    let add_re = Regex::new(r"^acc = acc \+ (-?\d+)( if acc (<|>) (-?\d+))?$").unwrap();
    let subtract_re = Regex::new(r"^acc = (-?\d+) - acc( if acc (<|>) (-?\d+))?$").unwrap();
    input
        .lines()
        .map(|line| {
            if let Some(add_captures) = add_re.captures(line) {
                let summand = add_captures
                    .get(1)
                    .unwrap()
                    .as_str()
                    .parse::<i64>()
                    .expect("Couldn't parse summand");
                let condition: Box<dyn Fn(i64) -> bool> = if add_captures.get(2).is_some() {
                    let gt = match add_captures.get(3).unwrap().as_str() {
                        "<" => false,
                        ">" => true,
                        _ => panic!("Comparison operator unexpected"),
                    };
                    let comparator = add_captures
                        .get(4)
                        .unwrap()
                        .as_str()
                        .parse::<i64>()
                        .unwrap();

                    Box::new(move |acc: i64| {
                        if gt {
                            acc > comparator
                        } else {
                            acc < comparator
                        }
                    })
                } else {
                    Box::new(|_: i64| true)
                };

                Calculation {
                    acc_multi: 1,
                    summand,
                    condition,
                }
            } else if let Some(subtract_captures) = subtract_re.captures(line) {
                let summand = subtract_captures
                    .get(1)
                    .unwrap()
                    .as_str()
                    .parse::<i64>()
                    .expect("Couldn't parse summand");
                let condition: Box<dyn Fn(i64) -> bool> = if subtract_captures.get(2).is_some() {
                    let gt = match subtract_captures.get(3).unwrap().as_str() {
                        "<" => false,
                        ">" => true,
                        _ => panic!("Comparison operator unexpected"),
                    };
                    let comparator = subtract_captures
                        .get(4)
                        .unwrap()
                        .as_str()
                        .parse::<i64>()
                        .unwrap();

                    Box::new(move |acc: i64| {
                        if gt {
                            acc > comparator
                        } else {
                            acc < comparator
                        }
                    })
                } else {
                    Box::new(|_: i64| true)
                };

                Calculation {
                    acc_multi: -1,
                    summand,
                    condition,
                }
            } else {
                panic!("{} Doesn't match either type!", line)
            }
        })
        .collect()
}

fn part_two(calculations: &[Calculation]) -> usize {
    calculations
        .iter()
        .rev()
        .fold(HashSet::from([2026i64]), |working_list, calc| {
            working_list
                .iter()
                .fold(HashSet::new(), |mut next_list, &num| {
                    next_list.extend(&calc.unapply(num));
                    next_list
                })
        })
        .len()
}
