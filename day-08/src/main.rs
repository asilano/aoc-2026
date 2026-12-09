use input_curler::input_for;

const SAMPLE: &str = "Seed: abcde
Password start: 60
Password length: 8";

fn main() {
    let data = input_for(8).unwrap();

    let (seed, start, length) = parse_data(SAMPLE);
    let full_pattern = part_one(seed, start, length);
    let password = &full_pattern[(start - 1)..(start + length - 1)];
    println!("Sample password: {}", password);

    let (seed, start, length) = parse_data(&data);
    let full_pattern = part_one(seed, start, length);
    let password = &full_pattern[(start - 1)..(start + length - 1)];
    println!("Part one password: {}", password);
}

fn parse_data<'a>(input: &'a str) -> (&'a str, usize, usize) {
    let mut lines = input.lines();
    let (_, seed) = lines.next().unwrap().split_once(": ").unwrap();
    let (_, start) = lines.next().unwrap().split_once(": ").unwrap();
    let (_, length) = lines.next().unwrap().split_once(": ").unwrap();

    (seed, start.parse().unwrap(), length.parse().unwrap())
}

fn part_one(seed: &str, start: usize, length: usize) -> String {
    let mut extension: String = seed.chars().collect();
    extension.reserve(start + length);
    let mut step = 1;

    while extension.len() < start + length {
        let portion = extension[(step - 1)..(step * 2 - 1)]
            .chars()
            .rev()
            .collect::<String>();
        extension.extend(portion.chars());
        step += 1;
    }

    extension
}
