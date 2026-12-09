use input_curler::input_for;

const SAMPLE: &str = "Seed: abcde
Password start: 60
Password length: 8";

fn main() {
    let data = input_for(8).unwrap();

    let (seed, start, length) = parse_data(SAMPLE);
    let password = calc_password(seed, start - 1, length);
    println!("Sample password: {}", password);

    let (seed, start, length) = parse_data(&data);
    let password = calc_password(seed, start - 1, length);
    println!("Part one password: {}", password);

    let password = calc_password(seed, start + 100000000000000 - 1, length);
    println!("Part two password: {}", password);
}

fn parse_data(input: &str) -> (&str, usize, usize) {
    let mut lines = input.lines();
    let (_, seed) = lines.next().unwrap().split_once(": ").unwrap();
    let (_, start) = lines.next().unwrap().split_once(": ").unwrap();
    let (_, length) = lines.next().unwrap().split_once(": ").unwrap();

    (seed, start.parse().unwrap(), length.parse().unwrap())
}

fn calc_password(seed: &str, start: usize, length: usize) -> String {
    let seed_len = seed.len();

    (start..start + length)
        .map(|mut position| {
            // Lengthening the seed involves attaching 1, 2, 3, ... characters onto the end - that is, the extra
            // length increases as the triangular numbers; and the nth extension uses the characters from
            // n to 2n reversed
            while position >= seed_len {
                // Determine which triangular-numbered extension this letter position is in. Since Tn = n(n+1)/2,
                // sqrt(2p) is a reasonable guess for n. In fact, it will always be sqrt(2p) or sqrt(2p) - 1.
                let working = (position - seed_len) as u64;
                let mut triangle_n = (2.0 * working as f64).sqrt().floor() as u64;
                if triangle_n * (triangle_n + 1) > 2 * working {
                    triangle_n -= 1;
                }

                let triangle = triangle_n * (triangle_n + 1) / 2;
                let offset = working - triangle;

                // So this position's character is the same as the one at 2n - (the distance it is above Tn)
                // That might not be in the original string, so loop until it is.
                position = (2 * triangle_n - offset) as usize;
            }

            &seed[position..position + 1]
        })
        .collect()
}
