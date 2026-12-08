use std::{
    collections::{HashMap, HashSet, VecDeque},
    fmt::Debug,
    ops::{Add, Mul, Sub},
};

use input_curler::input_for;
use rational::Rational;

const SAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

#[derive(Debug, Copy, Clone, PartialEq)]
struct Point {
    pub x: Rational,
    pub y: Rational,
}
impl Point {
    fn zero() -> Self {
        Self {
            x: Rational::zero(),
            y: Rational::zero(),
        }
    }
}
impl Add for Point {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}
impl Sub for Point {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}
impl Mul<Rational> for Point {
    type Output = Self;
    fn mul(self, other: Rational) -> Self {
        Self {
            x: self.x * other,
            y: self.y * other,
        }
    }
}
type Calculations = Vec<(HashMap<String, Rational>, Point)>;

fn main() {
    let data = input_for(7).unwrap();

    let mut sample_matrix = build_matrix(SAMPLE);
    to_row_echelon(&mut sample_matrix);
    let solved = back_solve(&sample_matrix);
    let shovel = solved.get("SHOVEL").unwrap();
    println!(
        "Sample SHOVEL at: {},{}",
        shovel.x.numerator(),
        shovel.y.numerator()
    );

    let mut data_matrix = build_matrix(&data);
    println!("Built matrix");
    to_row_echelon(&mut data_matrix);
    println!("Converted to row echelon");
    let solved = back_solve(&data_matrix);
    let shovel = solved.get("SHOVEL").unwrap();
    println!(
        "Answer SHOVEL at: {},{}",
        shovel.x.numerator(),
        shovel.y.numerator()
    );
    let x_mark = solved.get("X").unwrap();
    println!(
        "Answer X at: {},{}",
        x_mark.x.numerator(),
        x_mark.y.numerator()
    );
}

fn build_matrix(input: &str) -> Calculations {
    input
        .lines()
        .map(|line| {
            let (target, rest) = line.split_once(' ').expect("Malformed line");
            let (_is, rest) = rest.split_once(' ').expect("No is");

            if rest[0..2] == *"at" {
                let (_at, coords) = rest.split_once(' ').expect("at malformed");
                let (x, y) = coords.split_once(',').expect("Coords malformed");

                (
                    HashMap::from([(target.to_string(), Rational::one())]),
                    Point {
                        x: Rational::from(x.parse::<i32>().unwrap()),
                        y: Rational::from(y.parse::<i32>().unwrap()),
                    },
                )
            } else if rest[0..7] == *"between" {
                let (_between, rest) = rest.split_once(' ').expect("between malformed");
                let (l, rest) = rest.split_once(' ').expect("left malformed");
                let (_and, r) = rest.split_once(' ').expect("and r malformed");
                let left = l.to_string();
                let right = r.to_string();

                (
                    HashMap::from([
                        (target.to_string(), Rational::from(-2)),
                        (left.to_string(), Rational::one()),
                        (right.to_string(), Rational::one()),
                    ]),
                    Point::zero(),
                )
            } else {
                let (offset, rest) = rest.split_once(' ').expect("offset malformed");
                let (x, y) = offset.split_once(',').expect("offset coords malformed");
                let (_from, source) = rest.split_once(' ').expect("source malformed");

                (
                    HashMap::from([
                        (target.to_string(), Rational::one()),
                        (source.to_string(), -Rational::one()),
                    ]),
                    Point {
                        x: Rational::from(x.parse::<i32>().unwrap()),
                        y: Rational::from(y.parse::<i32>().unwrap()),
                    },
                )
            }
        })
        .collect()
}

fn to_row_echelon(matrix: &mut Calculations) {
    let mut all_columns = Vec::<String>::from_iter(matrix.iter().fold(
        HashSet::<String>::new(),
        |acc, (row, _)| {
            let row_keys = HashSet::<String>::from_iter(row.keys().cloned());

            acc.union(&row_keys).cloned().collect()
        },
    ));

    all_columns.sort();

    let mut row = 0usize;
    let mut col = 0usize;
    let height = matrix.len();
    let width = all_columns.len();
    while row < height && col < width {
        // Pivot row is the row with the largest-absolute value in this column
        let column_header = &all_columns[col];

        let pivot = matrix
            .iter()
            .enumerate()
            .filter(|&(r, _)| r >= row)
            .max_by_key(|&(_, (values, _))| {
                (*values.get(column_header).unwrap_or(&Rational::zero())).abs()
            })
            .unwrap()
            .0;

        if *matrix[pivot]
            .0
            .get(column_header)
            .unwrap_or(&Rational::zero())
            == Rational::zero()
        {
            col += 1;
        } else {
            let tmp = matrix[row].clone();
            matrix[row] = matrix[pivot].clone();
            matrix[pivot] = tmp;

            let pivot_row = matrix[row].clone();

            let denominator = *matrix[row].0.get(column_header).expect("Column unset");

            for update_row in matrix[row + 1..].iter_mut() {
                let factor =
                    update_row.0.get(column_header).unwrap_or(&Rational::zero()) / denominator;

                update_row.0.insert(column_header.clone(), Rational::zero());
                for later_header in all_columns[col + 1..].iter() {
                    let subtractand =
                        pivot_row.0.get(later_header).unwrap_or(&Rational::zero()) * factor;
                    update_row
                        .0
                        .entry(later_header.clone())
                        .and_modify(|entry| *entry -= subtractand)
                        .or_insert(-subtractand);

                    // And the scalar column
                }
                let scalar_subtractand = pivot_row.1 * factor;
                update_row.1 = update_row.1 - scalar_subtractand;
            }

            row += 1;
            col += 1;
        }
    }
}

fn back_solve(matrix: &Calculations) -> HashMap<String, Point> {
    matrix.iter().rev().fold(HashMap::new(), |mut known, row| {
        let unknown = row
            .0
            .iter()
            .filter(|&(header, value)| *value != Rational::zero() && !known.contains_key(header))
            .collect::<Vec<_>>();

        if unknown.len() == 1 {
            let known_sum = row.1
                - row.0.iter().fold(Point::zero(), |sum, (header, value)| {
                    sum + *known.get(header).unwrap_or(&Point::zero()) * *value
                });
            let factor = row.0.get(unknown[0].0).unwrap();

            known.insert(unknown[0].0.clone(), known_sum * factor.inverse());
        }
        known
    })
}
