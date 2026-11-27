include!("day_setup.rs");

pub fn day01() {
    assert_eq!(solve(Part::Sample), 142);
    assert_eq!(solve(Part::First), 54990);
}

fn solve(part: Part) -> u32 {
    let input = read_file(1, part);
    let mut sum: u32 = 0;

    for line in input {
        let mut first: Option<char> = None;
        let mut last: Option<char> = None;
        for c in line.chars() {
            match as_number(c) {
                Some(n) => {
                    if first == None {
                        first = Some(n)
                    };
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
    if ('0'..='9').contains(&c) {
        return Some(c);
    } else {
        return None;
    }
}
