use anyhow::Result;

use crate::grid_util::make_bool_grid;
use itertools::Itertools;

fn calculate(raw_inp: &str) -> Result<(i32, i32)> {
    let grid = make_bool_grid::<b'#'>(raw_inp)?;

    let positions = grid
        .indexed_iter()
        .filter(|&(_, &elem)| elem)
        .map(|(pos, _)| pos)
        .collect::<Vec<_>>();

    // This isn't actually any faster than a simple N^4 loop,
    // but meh.
    Ok(positions
        .iter()
        .array_combinations::<2>()
        .map(|corners| {
            let y0 = corners[0].0;
            let x0 = corners[0].1;
            let y1 = corners[1].0;
            let x1 = corners[1].1;

            if let Some(y_offset) = y1.checked_sub(y0)
                && let Some(x_offset) = x1.checked_sub(x0)
                && x_offset > 0
                && grid.get((
                    y0 + y_offset + x_offset,
                    (x0 + x_offset).wrapping_sub(y_offset),
                )) == Some(&true)
                && grid.get((y0 + x_offset, x0.wrapping_sub(y_offset))) == Some(&true)
            {
                (if y_offset == 0 { 1 } else { 0 }, 1)
            } else {
                (0, 0)
            }
        })
        .fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1)))
}

pub fn run_2026_03(inp: &str) -> Result<String> {
    let (p1, p2) = calculate(inp)?;
    Ok(format!("{p1}\n{p2}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_DATA: &str = include_str!("../inputs/examples/2026_03");
    const REAL_DATA: &str = include_str!("../inputs/real/2026_03");

    #[test]
    fn test_example() {
        assert_eq!(calculate(&EXAMPLE_DATA).unwrap(), (1, 1));

        assert_eq!(
            calculate(
                "
#...#
.....
.....
.....
#...#
"
            )
            .unwrap()
            .1,
            1
        );

        assert_eq!(
            calculate(
                "
.#...
....#
.....
#....
...#.
"
            )
            .unwrap()
            .1,
            1
        );

        assert_eq!(
            calculate(
                "
..#..
.....
#...#
.....
..#..
"
            )
            .unwrap()
            .1,
            1
        );

        assert_eq!(
            calculate(
                "
....#..
.......
#......
.......
......#
.......
..#....
"
            )
            .unwrap()
            .1,
            1
        );

        assert_eq!(
            calculate(
                "
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
"
            )
            .unwrap()
            .1,
            6
        );

        assert_eq!(
            calculate(
                "
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
"
            )
            .unwrap()
            .1,
            6
        );

        assert_eq!(
            calculate(
                "
#.###
.##.#
##.##
.#.#.
.##.#
"
            )
            .unwrap()
            .1,
            5
        );

        assert_eq!(
            calculate(
                "
#######
#######
#######
#######
#######
#######
#######
"
            )
            .unwrap()
            .1,
            196
        );
    }

    #[test]
    fn test_real() {
        assert_eq!(calculate(&REAL_DATA).unwrap(), (306, 1254));
    }
}
