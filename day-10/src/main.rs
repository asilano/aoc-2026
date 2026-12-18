use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
    fmt::Debug,
    hash::Hash,
    iter::zip,
};

use input_curler::input_for;

use crate::Direction::*;

const SAMPLE: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

type Section = (
    HashSet<(usize, usize)>,
    Vec<((usize, usize), (usize, usize))>,
);

#[derive(Clone, Copy, Debug)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}
const DIRECTIONS: [Direction; 4] = [Up, Down, Left, Right];

fn main() {
    let data = input_for(10).unwrap();

    let sections = parse_input(SAMPLE);
    let answer = part_one(&sections);
    println!("Sample part one: {}", answer);

    let full_sections = parse_input(&data);
    let answer = part_one(&full_sections);
    println!("Answer part one: {}", answer);

    let answer = part_two(&sections);
    println!("Sample part two: {}", answer);

    let answer = part_two(&full_sections);
    println!("Answer part two: {}", answer);
}

// A visual check shows that each Robot is in a vertical slice - it can only reach the next shelter to its right.
// Therefore, robots pair with shelters as both are read left-to-right
//
// Additionally, the ring of walls around the edges means no path can have a 0 component, which makes bounds
// checking easier.
fn parse_input(input: &str) -> Vec<Section> {
    input
        .split("\n\n")
        .map(|section| {
            let mut paths = HashSet::new();
            let mut robots = Vec::new();
            let mut shelters = Vec::new();
            for (y, row) in section.lines().enumerate() {
                row.chars().enumerate().for_each(|(x, c)| match c {
                    '.' => {
                        paths.insert((x, y));
                    }
                    '@' => {
                        paths.insert((x, y));
                        robots.push((x, y));
                    }
                    'S' => {
                        paths.insert((x, y));
                        shelters.push((x, y));
                    }
                    _ => (),
                })
            }
            (paths, zip(robots, shelters).collect())
        })
        .collect::<Vec<_>>()
}

fn part_one(sections: &[Section]) -> usize {
    sections
        .iter()
        .map(|section| {
            let move_fn = move |from: &(usize, usize), direction: Direction| -> (usize, usize) {
                let next = match direction {
                    Up => (from.0, from.1 - 1),
                    Down => (from.0, from.1 + 1),
                    Left => (from.0 - 1, from.1),
                    Right => (from.0 + 1, from.1),
                };

                if section.0.contains(&next) {
                    next
                } else {
                    *from
                }
            };

            let heuristic = |from: &(usize, usize), goal: &(usize, usize)| -> usize {
                from.0.abs_diff(goal.0) + from.1.abs_diff(goal.1)
            };
            section
                .1
                .iter()
                .map(|(robot, shelter)| {
                    let result = a_star(*robot, *shelter, move_fn, heuristic);
                    // println!("{} for ({}, {})", result, robot.0, robot.1);
                    result
                })
                .sum::<usize>()
        })
        .product()
}

fn part_two(sections: &[Section]) -> usize {
    sections
        .iter()
        .map(|section| {
            let move_fn =
                move |from: &Vec<(usize, usize)>, direction: Direction| -> Vec<(usize, usize)> {
                    from.iter()
                        .map(|&location| {
                            let next = match direction {
                                Up => (location.0, location.1 - 1),
                                Down => (location.0, location.1 + 1),
                                Left => (location.0 - 1, location.1),
                                Right => (location.0 + 1, location.1),
                            };

                            if section.0.contains(&next) {
                                next
                            } else {
                                location
                            }
                        })
                        .collect()
                };

            // TODO: Heuristic needs to be more exact. Visually, a BFS / flood-fill from the Shelter outward will
            // be quick, and nearly optimal
            let mut dist_from_shelter = HashMap::<(usize, usize), usize>::new();
            for (_, shelter) in section.1.iter() {
                let mut searchfront = VecDeque::from([(*shelter, 0)]);
                while let Some((location, dist)) = searchfront.pop_front() {
                    dist_from_shelter.insert(location, dist);

                    for direction in DIRECTIONS {
                        let next = match direction {
                            Up => (location.0, location.1 - 1),
                            Down => (location.0, location.1 + 1),
                            Left => (location.0 - 1, location.1),
                            Right => (location.0 + 1, location.1),
                        };

                        if section.0.contains(&next) && !dist_from_shelter.contains_key(&next) {
                            searchfront.push_back((next, dist + 1));
                        }
                    }
                }
            }

            let heuristic = |from: &Vec<(usize, usize)>, _goal: &Vec<(usize, usize)>| -> usize {
                *from
                    .iter()
                    .map(|location| dist_from_shelter.get(location).unwrap())
                    .max()
                    .unwrap()
            };

            let all_robots = section.1.iter().map(|&(r, _)| r).collect::<Vec<_>>();
            let all_shelters = section.1.iter().map(|&(_, s)| s).collect::<Vec<_>>();

            let result = a_star(all_robots, all_shelters, move_fn, heuristic);
            // println!("{} for Section", result);
            result
        })
        .product()
}

#[derive(PartialOrd, Ord, PartialEq, Eq, Debug)]
struct FScore<T> {
    pub f_score: usize, // comparable field first, so derive Ord works
    pub state: T,
}

fn a_star<State, Move, Heur>(start: State, end: State, move_fn: Move, heuristic: Heur) -> usize
where
    State: Clone + Ord + Eq + Hash + Debug,
    Move: Fn(&State, Direction) -> State,
    Heur: Fn(&State, &State) -> usize,
{
    let mut open_set = BinaryHeap::new();
    open_set.push(Reverse(FScore {
        f_score: 0,
        state: start.clone(),
    }));
    let mut cheapest_from_start = HashMap::from([(start, 0usize)]);

    let mut came_from = HashMap::<State, (State, Direction)>::new();

    while let Some(Reverse(node)) = open_set.pop() {
        let cheapest_to_here = *cheapest_from_start
            .get(&node.state)
            .expect("No g-value for node");

        if node.state == end {
            // walk_came_from(&came_from, &end);
            return cheapest_to_here;
        }

        for direction in DIRECTIONS {
            let neighbour = move_fn(&node.state, direction);
            if neighbour == node.state {
                continue;
            }

            let cheapest_to_neighbour = *cheapest_from_start.get(&neighbour).unwrap_or(&usize::MAX);

            if cheapest_to_here + 1 < cheapest_to_neighbour {
                came_from.insert(neighbour.clone(), (node.state.clone(), direction));
                cheapest_from_start.insert(neighbour.clone(), cheapest_to_here + 1);
                open_set.retain(|Reverse(check)| check.state != neighbour);
                open_set.push(Reverse(FScore {
                    f_score: cheapest_to_here + 1 + heuristic(&neighbour, &end),
                    state: neighbour.clone(),
                }));
            }
        }
    }
    usize::MAX
}

fn walk_came_from<State>(came_from: &HashMap<State, (State, Direction)>, goal: &State)
where
    State: Eq + Hash + Clone,
{
    let mut route = "".to_string();

    let mut step = goal.clone();
    while let Some(from) = came_from.get(&step) {
        route.push(match from.1 {
            Up => 'U',
            Down => 'D',
            Left => 'L',
            Right => 'R',
        });

        step = from.0.clone();
    }

    println!("Route: {}", route.chars().rev().collect::<String>());
}
