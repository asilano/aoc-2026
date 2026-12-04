use input_curler::input_for;

const SAMPLE: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

const SAMPLE_TWO: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

fn main() {
    let data = input_for(4).unwrap();

    let sample_one = part_one(SAMPLE);
    println!("Sample one: {}", sample_one);

    let answer_one = part_one(&data);
    println!("Answer one: {}", answer_one);

    let sample_two = part_one(&SAMPLE_TWO.replace("\n", ""));
    println!("Sample two: {}", sample_two);

    let answer_two = part_one(&data.replace("\n", ""));
    println!("Answer two: {}", answer_two);
}

fn part_one(input: &str) -> usize {
    input
        .lines()
        .map(|line| {
            (1..line.len() + 1)
                .find(|&len| {
                    (0..len).all(|modulus| {
                        if let Some((_, exemplar)) = line
                            .char_indices()
                            .find(|&(i, c)| i % len == modulus && c != '?')
                        {
                            line.char_indices()
                                .all(|(i, c)| i % len != modulus || c == '?' || c == exemplar)
                        } else {
                            true
                        }
                    })
                })
                .unwrap()
        })
        .sum()
}
