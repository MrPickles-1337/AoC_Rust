#[derive(Debug, PartialEq, Clone)]
pub enum Color {
    Red(i16),
    Orange(i16),
    Yellow(i16),
    Green(i16),
    Blue(i16),
    Vieolet(i16),
}

impl Color {
    fn d(&self) -> i16 {
        match self {
            Color::Red(d) => *d,
            Color::Orange(d) => *d,
            Color::Yellow(d) => *d,
            Color::Green(d) => *d,
            Color::Blue(d) => *d,
            Color::Vieolet(d) => *d,
        }
    }
    pub fn distance_to(&self, next: &Color) -> i16 {
        let d = if self == next {
            6
        } else {
            match self {
                Color::Red(_) => next.d() - 1,
                Color::Orange(_) => next.d() - 2,
                Color::Yellow(_) => next.d() - 3,
                Color::Green(_) => next.d() - 4,
                Color::Blue(_) => next.d() - 5,
                Color::Vieolet(_) => next.d(),
            }
        };
        if d < 0 { 6 - d.abs() } else { d }
    }
}

#[aoc_generator(day2)]
pub fn input_generator(input: &str) -> Vec<Color> {
    // println!("yep");
    input
        .chars()
        .map(|c| match c {
            'r' => Color::Red(1),
            'o' => Color::Orange(2),
            'y' => Color::Yellow(3),
            'g' => Color::Green(4),
            'b' => Color::Blue(5),
            'v' => Color::Vieolet(6),
            _ => unreachable!(),
        })
        .collect()
}

#[aoc(day2, part1)]
pub fn part1(input: &[Color]) -> i32 {
    let mut travaled: i32 = 0;
    let mut pos = &Color::Red(1);
    for c in input {
        let dist = pos.distance_to(c) as i32;
        travaled += dist;
        pos = c;
    }
    travaled
}

#[aoc(day2, part2)]
pub fn part2(input: &[Color]) -> i32 {
    let mut input = Vec::from(input);
    input.sort_by_key(|a| {
        std::cmp::Reverse(match a {
            Color::Red(_) => 7,
            color => color.d(),
        })
    });
    part1(&input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_test() {
        assert_eq!(16, part1(&input_generator("obbvb")));
        assert_eq!(11, part1(&input_generator("roygbv")));
        assert_eq!(30, part1(&input_generator("vbgyor")));
        assert_eq!(35, part1(&input_generator("vvvvvv")));
    }

    #[test]
    fn part2_test() {
        assert_eq!(32, part2(&input_generator("rybryb")));
        assert_eq!(33, part2(&input_generator("rvvvbg")));
        assert_eq!(55, part2(&input_generator("groovyyoyo")));
        assert_eq!(103, part2(&input_generator("roygbvroygbvroygbv")));
    }
}
