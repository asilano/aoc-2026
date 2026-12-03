use std::{cmp::min, collections::HashSet};

use input_curler::input_for;

fn main() {
    let data = input_for(3).unwrap().trim().to_owned();

    for (input, expected) in sample_one_checks() {
        let sample = input.trim();
        let (max_x, max_y) = extents(sample);
        let positions = input_to_positions(sample);
        let sample_one = part_one(&positions, max_x, max_y);

        println!("Sample: {}", sample_one);
        assert_eq!(sample_one, expected);
    }

    let (max_x, max_y) = extents(&data);
    let positions = input_to_positions(&data);
    let answer_one = part_one(&positions, max_x, max_y);

    println!("Answer one: {}", answer_one);

    for (input, expected) in sample_two_checks() {
        let sample = input.trim();
        let (max_x, max_y) = extents(sample);
        let positions = input_to_positions(sample);
        let sample_two = part_two(&positions, max_x, max_y);

        println!("Sample: {}", sample_two);
        assert_eq!(sample_two, expected);
    }

    let answer_two = part_two(&positions, max_x, max_y);

    println!("Answer two: {}", answer_two);
}

fn sample_one_checks() -> Vec<(&'static str, usize)> {
    vec![
        (
            "
#...#
.....
.....
.....
#...#
",
            1,
        ),
        (
            "
#.###
.##.#
##.##
.#.#.
.##.#
",
            1,
        ),
        (
            "
#..#
.##.
.##.
#..#",
            2,
        ),
        (
            "
#.#.#
.....
#.#.#
.....
#.#.#",
            5,
        ),
        (
            "
#####
#####
#####
#####
#####",
            30,
        ),
    ]
}

fn sample_two_checks() -> Vec<(&'static str, usize)> {
    vec![
        (
            "
.#...
....#
.....
#....
...#.",
            1,
        ),
        (
            "
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
            6,
        ),
        (
            "
#.###
.##.#
##.##
.#.#.
.##.#",
            5,
        ),
        (
            "
#######
#######
#######
#######
#######
#######
#######",
            196,
        ),
    ]
}

fn extents(input: &str) -> (usize, usize) {
    (
        input.lines().next().unwrap().chars().count(),
        input.lines().count(),
    )
}

fn input_to_positions(input: &str) -> HashSet<(usize, usize)> {
    input
        .lines()
        .enumerate()
        .flat_map(|(y, row)| {
            row.chars()
                .enumerate()
                .filter(|(_, c)| *c == '#')
                .map(move |(x, _)| (x, y))
        })
        .collect()
}

fn part_one(positions: &HashSet<(usize, usize)>, max_x: usize, max_y: usize) -> usize {
    let mut count = 0usize;

    for &(left, top) in positions.iter() {
        let max_size = min(max_x - left, max_y - top);
        count += (1..max_size + 1)
            .filter(|size| {
                [
                    (left + size, top),
                    (left, top + size),
                    (left + size, top + size),
                ]
                .iter()
                .all(|check| positions.contains(check))
            })
            .count();
    }

    count
}

fn part_two(positions: &HashSet<(usize, usize)>, max_x: usize, max_y: usize) -> usize {
    let mut count = 0usize;

    // Consider each tree as the most top-left tree
    for &(left, top) in positions.iter() {
        // Next tree clockwise can't be more than the grid away in x...
        let max_x_size = max_x - left;

        for x_size in 1..max_x_size + 1 {
            // ...and can't be further away in y than this tree's x position (or it would swing off the grid left),
            // or further away in y than would make the sum of the sides extend off the bottom
            let max_y_size = left;
            count += (0..max_y_size + 1)
                .filter(|y_size| {
                    if top + x_size + y_size >= max_y {
                        false
                    } else {
                        [
                            (left + x_size, top + y_size),
                            (left - y_size, top + x_size),
                            (left + x_size - y_size, top + x_size + y_size),
                        ]
                        .iter()
                        .all(|check| positions.contains(check))
                    }
                })
                .count()
        }
    }

    count
}
