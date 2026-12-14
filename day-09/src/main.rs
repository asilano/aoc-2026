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
struct Cell {
    left: usize,
    top: usize,
    cell_type: CellType,
}

type Board = HashMap<(usize, usize), Cell>;

const SAMPLE: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

fn main() {
    let data = input_for(9).unwrap();

    let mut sample_board = parse_board(SAMPLE);
    solve_board(&mut sample_board);
    let cost = cost_board(&sample_board);
    println!("Sample one: {}", cost);
    let (left, top, direction) = find_starting_cell(&sample_board);
    let blank_count = sample_board
        .iter()
        .filter(|(_, cell)| cell.cell_type == Blank)
        .count();
    sample_board = form_single_loop(&sample_board, left, top, direction, blank_count)
        .expect("Couldn't solve single loop");
    let cost = cost_board(&sample_board);
    println!("Sample two: {}", cost);

    let mut board = parse_board(&data);
    solve_board(&mut board);
    let cost = cost_board(&board);
    println!("Answer one: {}", cost);
    display_board(&board);
    let (left, top, direction) = find_starting_cell(&board);
    let blank_count = board
        .iter()
        .filter(|(_, cell)| cell.cell_type == Blank)
        .count();
    board = form_single_loop(&board, left, top, direction, blank_count)
        .expect("Couldn't solve single loop");
    let cost = cost_board(&board);
    println!("Answer two: {}", cost);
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
                },
            );
        }
    }

    board
}

fn solve_board(board: &mut Board) -> Vec<Cell> {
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
                 }| {
                    if cell_type != Blank {
                        None
                    } else {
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

#[derive(Clone, Copy)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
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
    clearscreen::clear();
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
            print!("{}", character);

            col += 1;
        }
        println!();
        row += 1;
    }

    // sleep(Duration::from_millis(500));
}
