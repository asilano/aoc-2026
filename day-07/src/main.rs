use std::{
    collections::{HashMap, HashSet, VecDeque},
    fmt::Debug,
    thread::sleep,
    time::Duration,
};

use input_curler::input_for;

const SAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

trait Determinable: Debug {
    fn determine(&self, known: &HashMap<String, (i32, i32)>) -> (i32, i32);
}

#[derive(Debug)]
struct Exact {
    exact: (i32, i32),
}
impl Determinable for Exact {
    fn determine(&self, _known: &HashMap<String, (i32, i32)>) -> (i32, i32) {
        self.exact
    }
}

#[derive(Debug)]
struct Offset {
    origin: String,
    offset: (i32, i32),
}
impl Determinable for Offset {
    fn determine(&self, known: &HashMap<String, (i32, i32)>) -> (i32, i32) {
        let origin_pt = known.get(&self.origin).expect("origin not calculated");
        (origin_pt.0 + self.offset.0, origin_pt.1 + self.offset.1)
    }
}

#[derive(Debug)]
struct Between {
    left: String,
    right: String,
}
impl Determinable for Between {
    fn determine(&self, known: &HashMap<String, (i32, i32)>) -> (i32, i32) {
        let (left_x, left_y) = known.get(&self.left).expect("left not calculated");
        let (right_x, right_y) = known.get(&self.right).expect("right not calculated");

        ((left_x + right_x) / 2, (left_y + right_y) / 2)
    }
}

type Calculations = HashMap<String, Box<dyn Determinable + 'static>>;
type Dependencies = HashMap<String, HashSet<String>>;

fn main() {
    let data = input_for(7).unwrap();

    let sample_one = part_one(SAMPLE, "SHOVEL");
    println!("Sample one: {:?}", sample_one);
    let answer_one = part_one(&data, "SHOVEL");
    println!("Answer one: {:?}", answer_one);
    let answer_two = part_one(&data, "X");
    println!("Answer two: {:?}", answer_two);
}

fn part_one(input: &str, target: &str) -> (i32, i32) {
    let (calculations, dependencies) = build_calculations(input);
    let mut interesting = interesting_nodes(&dependencies, target.to_string());
    let mut known: HashMap<String, (i32, i32)> = HashMap::new();

    while !interesting.is_empty() {
        let solvable: HashSet<String> = interesting
            .iter()
            .filter(|node| {
                dependencies
                    .get(*node)
                    .unwrap_or(&HashSet::new())
                    .iter()
                    .all(|dep| known.contains_key(dep))
            })
            .cloned()
            .collect();

        for node in solvable.iter() {
            let coords = calculations
                .get(node)
                .unwrap_or_else(|| panic!("No calculation for {}", node))
                .determine(&known);
            known.insert(node.clone(), coords);

            interesting.remove(node);
        }
    }

    *known.get(target).unwrap()
}

fn build_calculations(input: &str) -> (Calculations, Dependencies) {
    input.lines().fold(
        (
            HashMap::<String, Box<dyn Determinable>>::new(),
            HashMap::<String, HashSet<String>>::new(),
        ),
        |(mut calc, mut dep), line| {
            let (target, rest) = line.split_once(' ').expect("Malformed line");
            let (_is, rest) = rest.split_once(' ').expect("No is");

            if rest[0..2] == *"at" {
                let (_at, coords) = rest.split_once(' ').expect("at malformed");
                let (x, y) = coords.split_once(',').expect("Coords malformed");

                calc.insert(
                    target.to_string(),
                    Box::new(Exact {
                        exact: (x.parse().unwrap(), y.parse().unwrap()),
                    }),
                );
                dep.insert(target.to_string(), HashSet::new());
            } else if rest[0..7] == *"between" {
                let (_between, rest) = rest.split_once(' ').expect("between malformed");
                let (l, rest) = rest.split_once(' ').expect("left malformed");
                let (_and, r) = rest.split_once(' ').expect("and r malformed");
                let left = l.to_string();
                let right = r.to_string();

                dep.insert(
                    target.to_string(),
                    HashSet::from([left.clone(), right.clone()]),
                );
                calc.insert(target.to_string(), Box::new(Between { left, right }));
            } else {
                let (offset, rest) = rest.split_once(' ').expect("offset malformed");
                let (x, y) = offset.split_once(',').expect("offset coords malformed");
                let (_from, source) = rest.split_once(' ').expect("source malformed");

                calc.insert(
                    target.to_string(),
                    Box::new(Offset {
                        offset: (x.parse().unwrap(), y.parse().unwrap()),
                        origin: source.to_string(),
                    }),
                );
                dep.insert(target.to_string(), HashSet::from([source.to_string()]));
            }

            (calc, dep)
        },
    )
}

fn interesting_nodes(dependencies: &Dependencies, target: String) -> HashSet<String> {
    let mut searchfront = VecDeque::from([target]);
    let mut interesting = HashSet::new();

    while let Some(node) = searchfront.pop_front() {
        interesting.insert(node.clone());

        searchfront.extend(
            dependencies
                .get(&node)
                .unwrap_or(&HashSet::new())
                .iter()
                .cloned(),
        );
    }

    println!("{:?}", interesting);
    interesting
}
