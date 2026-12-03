use std::collections::HashMap;

use super::{Part1, Part2, impl_day};

impl_day!(Day1, 1);

impl Part1 for Day1 {
    fn part1(&self, input: &str) -> u64 {
        let count =
            input
                .lines()
                .map(|x| x.parse::<u64>().unwrap())
                .fold(HashMap::new(), |mut acc, x| {
                    let _ = *acc.entry(x).and_modify(|y| *y += 1).or_insert(1_u64);
                    acc
                });
        count
            .iter()
            .fold(vec![(0, 0); 3], |mut acc, (&val, &ct)| {
                if let Some(min) = acc.iter_mut().min()
                    && min.0 < ct
                {
                    *min = (ct, val);
                }
                acc
            })
            .into_iter()
            .map(|(_, x)| x)
            .product()
    }
}

impl Part2 for Day1 {
    fn part2(&self, input: &str) -> u64 {
        let count =
            input
                .lines()
                .map(|x| x.parse::<u64>().unwrap())
                .fold(HashMap::new(), |mut acc, x| {
                    let _ = *acc.entry(x).and_modify(|y| *y += 1).or_insert(1_u64);
                    acc
                });
        count
            .iter()
            .fold(vec![(u64::MAX, 0); 3], |mut acc, (&val, &ct)| {
                if let Some(max) = acc.iter_mut().max()
                    && max.0 > ct
                {
                    *max = (ct, val);
                }
                acc
            })
            .into_iter()
            .map(|(_, x)| x)
            .product()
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
        assert_eq!(
            Day1.part1(
                "57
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
76"
            ),
            186276
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            Day1.part2(
                "57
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
76"
            ),
            193050
        );
    }

    #[cfg(feature = "nightly")]
    #[cfg_attr(feature = "nightly", bench)]
    fn bench_part1(b: &mut Bencher) {
        let input = Day1.get_input();
        b.iter(|| Day1.part1(&input));
    }

    #[cfg(feature = "nightly")]
    #[cfg_attr(feature = "nightly", bench)]
    fn bench_part2(b: &mut Bencher) {
        let input = Day1.get_input();
        b.iter(|| Day1.part2(&input));
    }
}
