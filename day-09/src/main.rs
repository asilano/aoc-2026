use std::{
    collections::{HashMap, HashSet},
    thread::sleep,
    time::Duration,
};

use input_curler::input_for;

use crate::{CellType::*, Direction::*, Possibility::*};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum CellType {
    Obstacle,
    Blank,
    Vertical,
    Horizontal,
    UpRight,
    RightDown,
    DownLeft,
    LeftUp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Possibility {
    Must,
    May,
    Cannot,
}

#[derive(Debug, Clone, Copy)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy)]
struct Cell {
    left: usize,
    top: usize,
    cell_type: CellType,
    strand_id: usize,
}

type Board = HashMap<(usize, usize), Cell>;
// Walls between cells, keyed by the cell left/above the wall, and whether or not the wall is horizontal
type Walls = HashMap<(usize, usize, bool), Possibility>;

// const SAMPLE: &str = "..........
// .|.F..|...
// ..|....-..
// ...L.F-..J
// L...#...-.
// .....-...|
// ..7#L..|..
// |.........
// ..||..-.-.
// ..........";

const SAMPLE: &str = "F..#..
......
F...F.
L..7..
......
...#..";

fn main() {
    let data = input_for(9).unwrap();

    println!("Sample:");
    repair_traces(SAMPLE);

    println!("Answer:");
    repair_traces(&data);
}

fn repair_traces(input: &str) {
    let mut board = parse_board(input);
    let mut walls = build_walls(&board);

    solve_board(&mut board, &mut walls);

    colour_board(&mut board);
    let cost = cost_board(&board);
    // display_board(&board);
    println!("Part one: {}", cost);

    let mut work_done = true;
    while work_done {
        walls = build_walls(&board);
        prevent_small_loops(&board, &mut walls);

        let added_cells = solve_board(&mut board, &mut walls);
        work_done = !added_cells.is_empty();
    }

    if board.values().any(|c| c.cell_type == Blank) {
        let (left, top, direction) = find_starting_cell(&board);
        let blank_count = board
            .iter()
            .filter(|(_, cell)| cell.cell_type == Blank)
            .count();
        board = form_single_loop(&board, left, top, direction, blank_count)
            .expect("Couldn't solve single loop");
    }
    let cost = cost_board(&board);
    println!("Part two: {}", cost);
}

fn parse_board(input: &str) -> Board {
    let mut board = Board::new();
    for (top, line) in input.lines().enumerate() {
        for (left, cell) in line.chars().enumerate() {
            let cell_type = match cell {
                '#' => Obstacle,
                '.' => Blank,
                '|' => Vertical,
                '-' => Horizontal,
                'L' => UpRight,
                'F' => RightDown,
                '7' => DownLeft,
                'J' => LeftUp,
                _ => panic!("Unexpected character"),
            };

            board.insert(
                (left, top),
                Cell {
                    left,
                    top,
                    cell_type,
                    strand_id: 0,
                },
            );
        }
    }

    board
}

fn solve_board(board: &mut Board, walls: &mut Walls) -> Vec<Cell> {
    let mut work_done = true;
    let mut added_cells = Vec::<Cell>::new();

    while work_done {
        work_done = false;

        let new_cells = board
            .values()
            .filter_map(
                |&Cell {
                     left,
                     top,
                     cell_type,
                     strand_id,
                 }| {
                    if cell_type != Blank {
                        None
                    } else {
                        let left_edge = if left == 0 {
                            Cannot
                        } else {
                            *walls.get(&(left - 1, top, false)).unwrap()
                        };
                        let right_edge = *walls.get(&(left, top, false)).unwrap();
                        let up_edge = if top == 0 {
                            Cannot
                        } else {
                            *walls.get(&(left, top - 1, true)).unwrap()
                        };
                        let down_edge = *walls.get(&(left, top, true)).unwrap();

                        if [left_edge, right_edge, up_edge, down_edge]
                            .iter()
                            .filter(|&e| *e == Must)
                            .count()
                            == 2
                        {
                            let new_type = match (left_edge, right_edge, up_edge, down_edge) {
                                (Must, Must, _, _) => Horizontal,
                                (Must, _, Must, _) => LeftUp,
                                (Must, _, _, Must) => DownLeft,
                                (_, Must, Must, _) => UpRight,
                                (_, Must, _, Must) => RightDown,
                                (_, _, Must, Must) => Vertical,
                                _ => panic!(),
                            };

                            Some(Cell {
                                left,
                                top,
                                cell_type: new_type,
                                strand_id,
                            })
                        } else if [left_edge, right_edge, up_edge, down_edge]
                            .iter()
                            .filter(|&e| *e == Cannot)
                            .count()
                            == 2
                        {
                            let new_type = match (left_edge, right_edge, up_edge, down_edge) {
                                (_, _, Cannot, Cannot) => Horizontal,
                                (_, Cannot, _, Cannot) => LeftUp,
                                (_, Cannot, Cannot, _) => DownLeft,
                                (Cannot, _, _, Cannot) => UpRight,
                                (Cannot, _, Cannot, _) => RightDown,
                                (Cannot, Cannot, _, _) => Vertical,
                                _ => panic!(),
                            };

                            Some(Cell {
                                left,
                                top,
                                cell_type: new_type,
                                strand_id,
                            })
                        } else {
                            None
                        }
                    }
                },
            )
            .collect::<Vec<_>>();

        if !new_cells.is_empty() {
            work_done = true;
            for cell in new_cells {
                board.insert((cell.left, cell.top), cell);
                added_cells.push(cell);

                // Update walls
                if cell.left != 0 {
                    match cell.cell_type {
                        Vertical | UpRight | RightDown => {
                            walls.insert((cell.left - 1, cell.top, false), Cannot);
                        }
                        Horizontal | DownLeft | LeftUp => {
                            walls.insert((cell.left - 1, cell.top, false), Must);
                        }
                        Blank | Obstacle => panic!(),
                    };
                }
                match cell.cell_type {
                    Vertical | LeftUp | DownLeft => {
                        walls.insert((cell.left, cell.top, false), Cannot);
                    }
                    Horizontal | RightDown | UpRight => {
                        walls.insert((cell.left, cell.top, false), Must);
                    }
                    Blank | Obstacle => panic!(),
                };
                if cell.top != 0 {
                    match cell.cell_type {
                        Horizontal | DownLeft | RightDown => {
                            walls.insert((cell.left, cell.top - 1, true), Cannot);
                        }
                        Vertical | LeftUp | UpRight => {
                            walls.insert((cell.left, cell.top - 1, true), Must);
                        }
                        Blank | Obstacle => panic!(),
                    };
                }
                match cell.cell_type {
                    Horizontal | LeftUp | UpRight => {
                        walls.insert((cell.left, cell.top, true), Cannot);
                    }
                    Vertical | DownLeft | RightDown => {
                        walls.insert((cell.left, cell.top, true), Must);
                    }
                    Blank | Obstacle => panic!(),
                };
            }
        }
    }

    added_cells
}

fn cost_board(board: &Board) -> u64 {
    board
        .values()
        .map(
            |Cell {
                 left,
                 top,
                 cell_type,
                 strand_id: _,
             }| {
                let base = match cell_type {
                    Vertical => 2,
                    Horizontal => 3,
                    RightDown => 5,
                    DownLeft => 7,
                    UpRight => 11,
                    LeftUp => 13,
                    _ => 0,
                };
                base * (1 + top + left * 1000) as u64
            },
        )
        .sum()
}

fn build_walls(board: &Board) -> Walls {
    board
        .values()
        .flat_map(|cell| {
            let right_wall = if let Some(right) = board.get(&(cell.left + 1, cell.top)) {
                if cell.cell_type != Blank && right.cell_type != Blank {
                    // Both sides of this wall are complete anyway
                    Cannot
                } else if cell.cell_type == Obstacle || right.cell_type == Obstacle {
                    Cannot
                } else {
                    match (cell.cell_type, right.cell_type) {
                        (Vertical, _)
                        | (LeftUp, _)
                        | (DownLeft, _)
                        | (_, Vertical)
                        | (_, UpRight)
                        | (_, RightDown) => Cannot,
                        (Horizontal, _)
                        | (UpRight, _)
                        | (RightDown, _)
                        | (_, Horizontal)
                        | (_, LeftUp)
                        | (_, DownLeft) => Must,
                        (Blank, Blank) => May,
                        (a, b) => panic!("{:?} {:?}", a, b),
                    }
                }
            } else {
                Cannot
            };
            let down_wall = if let Some(down) = board.get(&(cell.left, cell.top + 1)) {
                if cell.cell_type != Blank && down.cell_type != Blank {
                    // Both sides of this wall are complete anyway
                    Cannot
                } else if cell.cell_type == Obstacle || down.cell_type == Obstacle {
                    Cannot
                } else {
                    match (cell.cell_type, down.cell_type) {
                        (Horizontal, _)
                        | (LeftUp, _)
                        | (UpRight, _)
                        | (_, Horizontal)
                        | (_, RightDown)
                        | (_, DownLeft) => Cannot,
                        (Vertical, _)
                        | (RightDown, _)
                        | (DownLeft, _)
                        | (_, Vertical)
                        | (_, LeftUp)
                        | (_, UpRight) => Must,
                        (Blank, Blank) => May,
                        (a, b) => panic!("{:?} {:?}", a, b),
                    }
                }
            } else {
                Cannot
            };

            [
                ((cell.left, cell.top, false), right_wall),
                ((cell.left, cell.top, true), down_wall),
            ]
        })
        .collect()
}

fn colour_board(board: &mut Board) {
    let filled_cells = board
        .iter()
        .filter(|&(loc, cell)| cell.cell_type != Blank && cell.cell_type != Obstacle)
        .map(|(k, v)| (k.0, k.1, v.cell_type))
        .collect::<Vec<_>>();

    let mut last_colour = 0;
    for (left, top, cell_type) in filled_cells {
        let entry_direction = match cell_type {
            Vertical | UpRight | LeftUp => Up,
            RightDown | DownLeft => Down,
            Horizontal => Left,
            _ => panic!(),
        };
        let used_colour = colour_strand(board, left, top, entry_direction, last_colour);

        // And colour the other direction...
        let entry_direction = match cell_type {
            Vertical => Down,
            UpRight | RightDown | Horizontal => Right,
            LeftUp | DownLeft => Left,
            _ => panic!(),
        };
        let (mut next_left, mut next_top, mut next_direction) =
            step_cell(left, top, entry_direction, cell_type);
        while let Some(cell) = board.get_mut(&(next_left, next_top))
            && cell.cell_type != Blank
        {
            cell.strand_id = used_colour;
            (next_left, next_top, next_direction) =
                step_cell(next_left, next_top, next_direction, cell.cell_type);
        }

        last_colour = last_colour.max(used_colour);
    }
}

fn colour_strand(
    board: &mut Board,
    left: usize,
    top: usize,
    entry_direction: Direction,
    last_colour: usize,
) -> usize {
    let cell = board.get(&(left, top)).unwrap();

    if cell.cell_type == Blank {
        // Don't colour this cell; colour the stack with the next colour
        return last_colour + 1;
    }

    if cell.strand_id != 0 {
        // Found a coloured cell in this strand; colour the stack the same colour
        return cell.strand_id;
    }

    let (next_left, next_top, next_direction) =
        step_cell(left, top, entry_direction, cell.cell_type);
    let used_colour = colour_strand(board, next_left, next_top, next_direction, last_colour);
    board
        .entry((left, top))
        .and_modify(|cell| cell.strand_id = used_colour);

    used_colour
}

fn prevent_small_loops(board: &Board, walls: &mut Walls) {
    for cell in board.values().filter(|c| c.cell_type == Blank) {
        let maybe_forced_cell_and_entry = if cell.left != 0
            && *walls.get(&(cell.left - 1, cell.top, false)).unwrap() == Must
        {
            Some((cell.left - 1, cell.top, Right))
        } else if cell.top != 0 && *walls.get(&(cell.left, cell.top - 1, true)).unwrap() == Must {
            Some((cell.left, cell.top - 1, Down))
        } else if *walls.get(&(cell.left, cell.top, false)).unwrap() == Must {
            Some((cell.left + 1, cell.top, Left))
        } else if *walls.get(&(cell.left, cell.top, true)).unwrap() == Must {
            Some((cell.left, cell.top + 1, Up))
        } else {
            None
        };

        if let Some((left, top, entry)) = maybe_forced_cell_and_entry {
            let cell_type = board.get(&(left, top)).unwrap().cell_type;
            let mut other_end = step_cell(left, top, entry, cell_type);

            while board.get(&(other_end.0, other_end.1)).unwrap().cell_type != Blank {
                let cell_type = board.get(&(other_end.0, other_end.1)).unwrap().cell_type;
                other_end = step_cell(other_end.0, other_end.1, other_end.2, cell_type);
            }

            // Check if other end is a May-wall away from us
            if other_end.0 == cell.left
                && other_end.1 + 1 == cell.top
                && *walls.get(&(cell.left, cell.top - 1, true)).unwrap() == May
            {
                walls.insert((cell.left, cell.top - 1, true), Cannot);
            } else if other_end.0 == cell.left
                && other_end.1 == cell.top + 1
                && *walls.get(&(cell.left, cell.top, true)).unwrap() == May
            {
                walls.insert((cell.left, cell.top, true), Cannot);
            } else if other_end.0 + 1 == cell.left
                && other_end.1 == cell.top
                && *walls.get(&(cell.left - 1, cell.top, false)).unwrap() == May
            {
                walls.insert((cell.left - 1, cell.top, false), Cannot);
            } else if other_end.0 == cell.left + 1
                && other_end.1 == cell.top
                && *walls.get(&(cell.left, cell.top, false)).unwrap() == May
            {
                walls.insert((cell.left, cell.top, false), Cannot);
            }
        }
    }
}

fn find_starting_cell(board: &Board) -> (usize, usize, Direction) {
    let mut test_cell = board
        .iter()
        .find(|(_, cell)| cell.cell_type != Blank && cell.cell_type != Obstacle)
        .unwrap()
        .1;

    // Pick an entry direction for the cell in test
    let mut entry_direction = match test_cell.cell_type {
        Vertical | UpRight | LeftUp => Up,
        RightDown | DownLeft => Down,
        Horizontal => Left,
        _ => panic!(),
    };

    while test_cell.cell_type != Blank {
        let (left, top, next_direction) = step_cell(
            test_cell.left,
            test_cell.top,
            entry_direction,
            test_cell.cell_type,
        );

        test_cell = board.get(&(left, top)).unwrap();
        entry_direction = next_direction;
    }

    (test_cell.left, test_cell.top, entry_direction)
}

fn form_single_loop(
    board: &Board,
    mut blank_left: usize,
    mut blank_top: usize,
    mut entry_direction: Direction,
    blank_count: usize,
) -> Option<Board> {
    // clearscreen::clear();
    // println!("{}", blank_count);

    let mut working_cell = board.get(&(blank_left, blank_top)).unwrap();
    while working_cell.cell_type != Blank {
        (blank_left, blank_top, entry_direction) = step_cell(
            blank_left,
            blank_top,
            entry_direction,
            working_cell.cell_type,
        );
        working_cell = board.get(&(blank_left, blank_top)).unwrap();
    }

    // Recursively guess a blank cell at the end of a section
    let cell_type_choices = valid_choices(board, blank_left, blank_top);

    for cell_type in cell_type_choices {
        let mut tentative_board = board.clone();
        let guessed_cell = Cell {
            left: blank_left,
            top: blank_top,
            strand_id: 0,
            cell_type,
        };
        tentative_board.insert((blank_left, blank_top), guessed_cell);

        // display_board(&tentative_board);

        let (next_left, next_top, next_entry) =
            step_cell(blank_left, blank_top, entry_direction, cell_type);

        // Check whether the new cell forms a complete loop - is the next cell already filled?
        let next_cell = board.get(&(next_left, next_top)).unwrap();
        if next_cell.cell_type != Blank && blank_count == 1 {
            // Closed two sections, this was the last blank to fill - solved
            return Some(tentative_board);
        } else if !cell_in_loop(&tentative_board, blank_left, blank_top, cell_type) {
            // Stepped into another blank cell - recurse
            let solved = form_single_loop(
                &tentative_board,
                next_left,
                next_top,
                next_entry,
                blank_count - 1,
            );
            if solved.is_some() {
                return solved;
            }
        }
    }

    None
}

fn valid_choices(board: &Board, left: usize, top: usize) -> Vec<CellType> {
    let mut cell_types =
        HashSet::from([Vertical, Horizontal, UpRight, RightDown, DownLeft, LeftUp]);

    let left_edge = if left == 0 {
        Cannot
    } else {
        let left_cell = board.get(&(left - 1, top)).expect("Can't move left");
        match left_cell.cell_type {
            Obstacle | Vertical | DownLeft | LeftUp => Cannot,
            Horizontal | UpRight | RightDown => Must,
            Blank => May,
        }
    };
    let right_edge = match board.get(&(left + 1, top)) {
        None => Cannot,
        Some(right_cell) => match right_cell.cell_type {
            Obstacle | Vertical | UpRight | RightDown => Cannot,
            Horizontal | DownLeft | LeftUp => Must,
            Blank => May,
        },
    };
    let up_edge = if top == 0 {
        Cannot
    } else {
        let up_cell = board.get(&(left, top - 1)).expect("Can't move up");
        match up_cell.cell_type {
            Obstacle | Horizontal | UpRight | LeftUp => Cannot,
            Vertical | DownLeft | RightDown => Must,
            Blank => May,
        }
    };
    let down_edge = match board.get(&(left, top + 1)) {
        None => Cannot,
        Some(down_cell) => match down_cell.cell_type {
            Obstacle | Horizontal | DownLeft | RightDown => Cannot,
            Vertical | UpRight | LeftUp => Must,
            Blank => May,
        },
    };

    if up_edge == Cannot || down_edge == Cannot || left_edge == Must || right_edge == Must {
        cell_types.remove(&Vertical);
    }
    if up_edge == Must || down_edge == Must || left_edge == Cannot || right_edge == Cannot {
        cell_types.remove(&Horizontal);
    }
    if up_edge == Cannot || down_edge == Must || left_edge == Must || right_edge == Cannot {
        cell_types.remove(&UpRight);
    }
    if up_edge == Must || down_edge == Cannot || left_edge == Must || right_edge == Cannot {
        cell_types.remove(&RightDown);
    }
    if up_edge == Must || down_edge == Cannot || left_edge == Cannot || right_edge == Must {
        cell_types.remove(&DownLeft);
    }
    if up_edge == Cannot || down_edge == Must || left_edge == Cannot || right_edge == Must {
        cell_types.remove(&LeftUp);
    }

    cell_types.into_iter().collect()
}

fn step_cell(
    left: usize,
    top: usize,
    entry_direction: Direction,
    cell_type: CellType,
) -> (usize, usize, Direction) {
    match (entry_direction, cell_type) {
        (Down, Vertical) | (Right, UpRight) | (Left, LeftUp) => (left, top - 1, Down),
        (Up, Vertical) | (Right, RightDown) | (Left, DownLeft) => (left, top + 1, Up),
        (Up, UpRight) | (Down, RightDown) | (Left, Horizontal) => (left + 1, top, Left),
        (Up, LeftUp) | (Down, DownLeft) | (Right, Horizontal) => (left - 1, top, Right),
        _ => panic!(),
    }
}

fn cell_in_loop(board: &Board, left: usize, top: usize, cell_type: CellType) -> bool {
    // Pick an entry direction for the cell in test
    let mut entry_direction = match cell_type {
        Vertical | UpRight | LeftUp => Up,
        RightDown | DownLeft => Down,
        Horizontal => Left,
        _ => panic!(),
    };
    let mut next_left = left;
    let mut next_top = top;
    let mut next_cell_type = cell_type;
    let mut visited_count = 0usize;
    let trace_spaces = board
        .iter()
        .filter(
            |(
                _,
                Cell {
                    cell_type: ct,
                    left: _,
                    top: _,
                    strand_id: _,
                },
            )| *ct != Obstacle,
        )
        .count();

    loop {
        (next_left, next_top, entry_direction) = match (entry_direction, next_cell_type) {
            (Down, Vertical) | (Right, UpRight) | (Left, LeftUp) => (next_left, next_top - 1, Down),
            (Up, Vertical) | (Right, RightDown) | (Left, DownLeft) => (next_left, next_top + 1, Up),
            (Up, UpRight) | (Down, RightDown) | (Left, Horizontal) => {
                (next_left + 1, next_top, Left)
            }
            (Up, LeftUp) | (Down, DownLeft) | (Right, Horizontal) => {
                (next_left - 1, next_top, Right)
            }
            _ => panic!(),
        };
        visited_count += 1;

        if next_left == left && next_top == top {
            return visited_count != trace_spaces;
        }

        next_cell_type = board
            .get(&(next_left, next_top))
            .expect("Off the board")
            .cell_type;
        if next_cell_type == Blank {
            return false;
        }
    }
}

fn display_board(board: &Board) {
    // clearscreen::clear();
    let mut row = 0;

    while board.contains_key(&(0, row)) {
        let mut col = 0;
        while let Some(cell) = board.get(&(col, row)) {
            let character = match cell.cell_type {
                Blank => '.',
                Obstacle => '#',
                Horizontal => '─',
                Vertical => '│',
                UpRight => '└',
                RightDown => '┌',
                DownLeft => '┐',
                LeftUp => '┘',
            };
            let colour = match cell.strand_id {
                1 => "31",
                2 => "32",
                3 => "33",
                4 => "34",
                5 => "35",
                6 => "36",
                7 => "91",
                8 => "92",
                9 => "93",
                10 => "94",
                11 => "95",
                12 => "96",
                13 => "97",
                _ => "0",
            };
            print!("\x1b[{}m{}", colour, character);

            col += 1;
        }
        println!("\x1b[0m");
        row += 1;
    }

    println!();
    // sleep(Duration::from_millis(500));
}
