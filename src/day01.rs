use std::collections::HashMap;

#[aoc_generator(day1)]
pub fn input_generator(input: &str) -> Vec<u32> {
    input.lines().map(|l| l.parse().unwrap()).collect()
}

#[aoc(day1, part1)]
pub fn part1(input: &[u32]) -> u32 {
    let mut map: Vec<(u32, u32)> = input
        .iter()
        .fold(HashMap::<u32, u32>::new(), |mut map, i| {
            *map.entry(*i).or_insert(0) += 1;
            map
        })
        .into_iter()
        .collect();
    map.sort_by_key(|a| std::cmp::Reverse(a.1));
    map.into_iter().take(3).map(|(a, _)| a).product()
}

#[aoc(day1, part2)]
pub fn part2(input: &[u32]) -> u32 {
    let mut map: Vec<(u32, u32)> = input
        .iter()
        .fold(HashMap::<u32, u32>::new(), |mut map, i| {
            *map.entry(*i).or_insert(0) += 1;
            map
        })
        .into_iter()
        .collect();
    map.sort_by_key(|a| a.1);
    map.into_iter().take(3).map(|(a, _)| a).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_test() {
        let input = "57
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
        assert_eq!(186276, part1(&input_generator(input)));
    }

    #[test]
    fn part2_test() {
        let input = "57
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
        assert_eq!(193050, part2(&input_generator(input)));
    }
}
