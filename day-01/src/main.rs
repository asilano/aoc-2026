use std::collections::HashMap;

use input_curler::input_for;

const SAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

fn main() {
    let data = input_for(1).unwrap();

    let sample_one = both_parts(SAMPLE);
    println!("Sample one: {:?}", sample_one);
    let answer_one = both_parts(data.as_str());
    println!("Answer one: {:?}", answer_one);
}

fn parse_list(parts_list: &str) -> Vec<i32> {
    parts_list
        .lines()
        .map(|l| l.parse::<i32>().unwrap())
        .collect()
}

fn both_parts(parts_list: &str) -> (i32, i32) {
    let mut counts = parse_list(parts_list)
        .iter()
        .fold(HashMap::<i32, usize>::new(), |mut counts, &elem| {
            if let Some(val) = counts.get_mut(&elem) {
                *val += 1;
            } else {
                counts.insert(elem, 1);
            }
            counts
        })
        .into_iter()
        .collect::<Vec<(i32, usize)>>();

    counts.sort_by_key(|(_, count)| *count);
    let min = counts.iter().take(3).map(|(val, _)| *val).product();

    counts.reverse();
    let max = counts.iter().take(3).map(|(val, _)| *val).product();
    (max, min)
}
