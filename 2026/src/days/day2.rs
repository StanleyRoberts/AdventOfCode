use std::collections::HashMap;

use super::{Part1, Part2, impl_day};

impl_day!(Day2, 2);

impl Part1 for Day2 {
    fn part1(&self, input: &str) -> u64 {
        input
            .lines()
            .next()
            .unwrap()
            .chars()
            .map(|ch| match ch {
                'r' => 1,
                'o' => 2,
                'y' => 3,
                'g' => 4,
                'b' => 5,
                'v' => 6,
                _ => panic!(),
            })
            .fold((0, 1_i64), |(ref mut dist, prev), cur| {
                *dist += (((cur - prev) - 1).rem_euclid(6) as u64) + 1;
                (*dist, cur)
            })
            .0
    }
}

impl Part2 for Day2 {
    fn part2(&self, input: &str) -> u64 {
        let count = input
            .lines()
            .next()
            .unwrap()
            .chars()
            .map(|ch| match ch {
                'r' => 1,
                'o' => 2,
                'y' => 3,
                'g' => 4,
                'b' => 5,
                'v' => 6,
                _ => panic!(),
            })
            .fold(HashMap::new(), |mut acc, x| {
                let _ = *acc.entry(x).and_modify(|y| *y += 1).or_insert(1_u64);
                acc
            });
        let mut colours = count.keys().copied().collect::<Vec<_>>();
        colours.sort();
        count.values().map(|x| x * 6).sum::<u64>()
            - (6 - (colours.last().unwrap() - colours.first().unwrap())
                + colours
                    .array_windows()
                    .skip(1)
                    .map(|x: &[i32; 2]| x[1] - x[0])
                    .sum::<i32>()) as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(feature = "nightly")]
    use crate::day::DayMeta;
    #[cfg(feature = "nightly")]
    use test::Bencher;

    #[test]
    fn test_part1() {
        assert_eq!(Day2.part1("roygbv"), 11);
        assert_eq!(Day2.part1("vbgyor"), 30);
        assert_eq!(Day2.part1("vvvvvv"), 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(Day2.part2("rrbbyy"), 32);
        assert_eq!(Day2.part2("vrvbvg"), 33);
        assert_eq!(Day2.part2("groovyyoyo"), 55);
        assert_eq!(Day2.part2("roygbvroygbvroygbv"), 103);
    }

    #[cfg(feature = "nightly")]
    #[cfg_attr(feature = "nightly", bench)]
    fn bench_part1(b: &mut Bencher) {
        let input = Day2.get_input();
        b.iter(|| Day2.part1(&input));
    }

    #[cfg(feature = "nightly")]
    #[cfg_attr(feature = "nightly", bench)]
    fn bench_part2(b: &mut Bencher) {
        let input = Day2.get_input();
        b.iter(|| Day2.part2(&input));
    }
}
