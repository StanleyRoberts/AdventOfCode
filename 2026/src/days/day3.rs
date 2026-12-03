use super::{Part1, Part2, impl_day};

impl_day!(Day3, 3);

impl Part1 for Day3 {
    fn part1(&self, input: &str) -> u64 {
        let mat = input
            .trim()
            .lines()
            .map(|x| x.chars().collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let mut squares = 0;
        let (h, w) = (mat.len() - 1, mat[0].len() - 1);
        for i in 0..h {
            for j in 0..w {
                if mat[i][j] == '#' {
                    let (mut x, mut y) = (i, j);
                    while x < h && y < w {
                        x += 1;
                        y += 1;
                        if mat[x][y] == '#' && mat[x][j] == '#' && mat[i][y] == '#' {
                            squares += 1;
                        }
                    }
                }
            }
        }
        squares
    }
}

impl Part2 for Day3 {
    fn part2(&self, input: &str) -> u64 {
        let mat = input
            .trim()
            .lines()
            .map(|x| x.chars().collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let mut squares = 0;
        let (h, w) = (mat.len(), mat[0].len());
        for i in 0..h {
            for j in 0..w {
                if mat[i][j] == '#' {
                    for x in i..h {
                        for y in (j + 1)..w {
                            if mat[x][y] == '#' {
                                let (dx, dy) = (x - i, y - j);
                                if std::cmp::min(j, y) >= dx
                                    && std::cmp::max(i, x) + dy < h
                                    && mat[i + dy][j - dx] == '#'
                                    && mat[x + dy][y - dx] == '#'
                                {
                                    squares += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
        squares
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
            Day3.part1(
                "#...#
.....
.....
.....
#...#"
            ),
            1
        );
        assert_eq!(
            Day3.part1(
                ".#..#
.....
.....
.#..#
....."
            ),
            1
        );
        assert_eq!(
            Day3.part1(
                ".....
.....
.##..
.##..
....."
            ),
            1
        );
        assert_eq!(
            Day3.part1(
                "#.###
.##.#
##.##
.#.#.
.##.#"
            ),
            1
        );

        assert_eq!(
            Day3.part1(
                "#..#
.##.
.##.
#..#"
            ),
            2
        );
        assert_eq!(
            Day3.part1(
                "#...#
.....
..#.#
.....
#.#.#"
            ),
            2
        );
        assert_eq!(
            Day3.part1(
                "#...#..
.......
..#...#
.......
#...#..
.......
..#...#"
            ),
            2
        );
        assert_eq!(
            Day3.part1(
                ".##..
.##.#
.....
#.##.
..##."
            ),
            2
        );

        assert_eq!(
            Day3.part1(
                "#.#.#
.....
#.#.#
.....
#.#.#"
            ),
            5
        );
        assert_eq!(
            Day3.part1(
                "#####
#####
#####
#####
#####"
            ),
            30
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            Day3.part2(
                "#...#
.....
.....
.....
#...#"
            ),
            1
        );
        assert_eq!(
            Day3.part2(
                ".#...
....#
.....
#....
...#."
            ),
            1
        );
        assert_eq!(
            Day3.part2(
                "..#..
.....
#...#
.....
..#.."
            ),
            1
        );
        assert_eq!(
            Day3.part2(
                "....#..
.......
#......
.......
......#
.......
..#...."
            ),
            1
        );

        assert_eq!(
            Day3.part2(
                "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"
            ),
            6
        );
        assert_eq!(
            Day3.part2(
                "..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
            ),
            6
        );

        assert_eq!(
            Day3.part2(
                "#.###
.##.#
##.##
.#.#.
.##.#"
            ),
            5
        );
        assert_eq!(
            Day3.part2(
                "#######
#######
#######
#######
#######
#######
#######"
            ),
            196
        );
    }

    #[cfg(feature = "nightly")]
    #[cfg_attr(feature = "nightly", bench)]
    fn bench_part1(b: &mut Bencher) {
        let input = Day3.get_input();
        b.iter(|| Day3.part1(&input));
    }

    #[cfg(feature = "nightly")]
    #[cfg_attr(feature = "nightly", bench)]
    fn bench_part2(b: &mut Bencher) {
        let input = Day3.get_input();
        b.iter(|| Day3.part2(&input));
    }
}
