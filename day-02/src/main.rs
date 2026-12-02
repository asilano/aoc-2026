use std::collections::HashMap;

use input_curler::input_for;

const SAMPLES_ONE: [&str; 4] = ["obbvb", "roygbv", "vbgyor", "vvvvvv"];
const SAMPLES_TWO: [&str; 4] = ["rybryb", "vrvbvg", "groovyyoyo", "roygbvroygbvroygbv"];

fn main() {
    let data = input_for(2).unwrap();

    for sample in SAMPLES_ONE {
        let sample_one = part_one(sample);
        println!("Sample one: {:?}", sample_one);
    }
    let answer_one = part_one(data.trim());
    println!("Answer one: {:?}", answer_one);

    for sample in SAMPLES_TWO {
        let sample_two = part_two(sample);
        println!("Sample two: {:?}", sample_two);
    }
    let answer_two = part_two(data.trim());
    println!("Answer two: {:?}", answer_two);
}

fn waypoints() -> HashMap<char, usize> {
    HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)])
}

fn part_one(program: &str) -> usize {
    let waypoint_map = waypoints();
    program
        .chars()
        .map(|c| waypoint_map[&c])
        .fold(0, |position, next_waypoint| {
            let position_waypoint = position % 6;
            let mut distance = (next_waypoint + 6 - position_waypoint) % 6;
            distance = if distance == 0 { 6 } else { distance };
            position + distance
        })
}

fn part_two(program: &str) -> i32 {
    let counts = "oygbvr"
        .chars()
        .map(|c| program.chars().filter(|pc| *pc == c).count())
        .rev()
        .collect::<Vec<_>>();

    let big_steps = counts
        .iter()
        .filter(|&c| *c > 0)
        .map(|c| (*c as i32) - 1)
        .sum::<i32>()
        + 1;
    let waypoint_changes = (counts.iter().filter(|&c| *c != 0).count() as i32) - 1;
    let missing_waypoints = counts.iter().filter(|&c| *c == 0).count() as i32;
    let missing_end_waypoints = counts.iter().rev().take_while(|&c| *c == 0).count() as i32;

    6 * big_steps + 5 * waypoint_changes - missing_waypoints + missing_end_waypoints
}
