use crate::day_setup::Part;
use crate::day_setup::read_file;

pub fn day02() {
    assert_eq!(solve(Part::SampleFirst), 8);
    assert_eq!(solve(Part::First), 2512);
}

#[derive(Clone, Copy)]
enum Color {
    Red,
    Green,
    Blue,
}

impl Color {
    const ALL: [Self; 3] = [Color::Red, Color::Green, Color::Blue];
    fn name(self) -> &'static str {
        match self {
            Color::Red => "red",
            Color::Green => "green",
            Color::Blue => "blue",
        }
    }

    fn max_count(self) -> u32 {
        match self {
            Color::Red => 12,
            Color::Green => 13,
            Color::Blue => 14,
        }
    }
}

fn solve(part: Part) -> u32 {
    let lines = read_file(2, part);

    let mut sum: u32 = 0;
    for line in lines {
        let elements: Vec<&str> = line.split(&[':', ';', ',']).collect();
        let id = elements[0].replace("Game ", "").parse::<u32>().unwrap();
        let mut possible = true;
        for color in Color::ALL {
            if possible
                && elements
                    .iter()
                    .filter(|&&x| x.contains(color.name()))
                    .map(|&x| color_count(x, color))
                    .any(|c| c > color.max_count())
            {
                possible = false;
            }
        }
        if possible {
            sum += id;
        }
    }

    println!("Result: {sum}");

    return sum;
}

// 6 red -> 6
fn color_count(segment: &str, color: Color) -> u32 {
    return segment
        .trim_end_matches(color.name())
        .trim()
        .parse::<u32>()
        .unwrap();
}
