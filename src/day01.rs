use crate::day_setup::Part;
use crate::day_setup::read_file;

pub fn day01() {
    assert_eq!(solve(Part::SampleFirst, false), 142);
    assert_eq!(solve(Part::First, false), 54990);
    assert_eq!(solve(Part::SampleSecond, true), 281);
    assert_eq!(solve(Part::Second, true), 54473);
}

fn solve(part: Part, spelled_out: bool) -> u32 {
    let input = read_file(1, part);
    let mut sum: u32 = 0;

    for line in input {
        let line_width_digits = if spelled_out {
            convert_digits(&line)
        } else {
            line
        };
        let mut first: Option<char> = None;
        let mut last: Option<char> = None;
        for c in line_width_digits.chars() {
            match as_number(c) {
                Some(n) => {
                    if first == None {
                        first = Some(n)
                    }
                    last = Some(n)
                }
                None => {}
            }
        }
        let number = format!("{}{}", first.unwrap(), last.unwrap())
            .parse::<u32>()
            .unwrap();
        sum += number;
    }
    println!("Result: {}", sum);
    return sum;
}

fn as_number(c: char) -> Option<char> {
    return ('0'..='9').contains(&c).then_some(c);
}

const DIGITS: [(&str, char); 9] = [
    ("one", '1'),
    ("two", '2'),
    ("three", '3'),
    ("four", '4'),
    ("five", '5'),
    ("six", '6'),
    ("seven", '7'),
    ("eight", '8'),
    ("nine", '9'),
];

fn convert_digits(line: &str) -> String {
    let mut new_line: String = String::from("");
    for (i, c) in line.char_indices() {
        let mut next_char: Option<char> = as_number(c);
        if next_char.is_none() {
            for (w, d) in &DIGITS {
                let next = line.match_indices(w).filter(|(idx, _)| idx == &i).next();
                match next {
                    None => {}
                    Some(_) => next_char = Some(*d),
                }
            }
        }
        match next_char {
            None => {}
            Some(c) => new_line.push(c),
        }
    }

    return new_line;
}
