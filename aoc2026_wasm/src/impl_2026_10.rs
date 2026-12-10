use std::collections::{BinaryHeap, VecDeque};

use ahash::{AHashMap, AHashSet};
use anyhow::{Context, Result, bail};
use ndarray::Array2;

use crate::grid_util::make_byte_grid;

fn pathfind(start: (usize, usize), grid: &Array2<u8>) -> Result<usize> {
    let mut seen: AHashSet<(usize, usize)> = AHashSet::default();
    let mut q = VecDeque::default();

    q.push_back((start, 0));

    while let Some((pos, cost)) = q.pop_front() {
        if seen.insert(pos) {
            for (yd, xd) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                let next_pos = (pos.0.wrapping_add_signed(yd), pos.1.wrapping_add_signed(xd));
                if let Some(next) = grid.get(next_pos)
                    && next != &b'#'
                {
                    if next == &b'S' {
                        return Ok(cost + 1);
                    }
                    q.push_back((next_pos, cost + 1));
                }
            }
        }
    }
    bail!("no path found")
}

fn distance_from_end(grid: &Array2<u8>, ends: &[(usize, usize)]) -> Result<Array2<Option<usize>>> {
    let mut result = Array2::from_elem(grid.dim(), None);
    let mut q = VecDeque::default();

    for &end in ends {
        q.push_back((end, 0));
        while let Some((pos, cost)) = q.pop_front() {
            let gridcost = result
                .get_mut(pos)
                .context("distance_from_end went out of bounds")?;
            if gridcost.is_none() {
                *gridcost = Some(cost);

                for (yd, xd) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                    let next_pos = (pos.0.wrapping_add_signed(yd), pos.1.wrapping_add_signed(xd));
                    match grid.get(next_pos) {
                        None | Some(b'#') => continue,
                        _ => {
                            q.push_back((next_pos, cost + 1));
                        }
                    }
                }
            }
        }
    }

    Ok(result)
}

fn pathfind_multi(
    start: &[(usize, usize)],
    ends: &[(usize, usize)],
    grid: &Array2<u8>,
) -> Result<usize> {
    let mut costs: AHashMap<Vec<(usize, usize)>, usize> = AHashMap::default();
    let mut q = BinaryHeap::default();

    q.push((0, start.to_vec(), 0));

    let dist_from_end_map = distance_from_end(grid, ends)?;

    while let Some((_priority, positions, cost)) = q.pop() {
        let old_cost = costs.get(&positions);

        let is_new_best_cost_for_pos = match old_cost {
            None => true,
            Some(&old_cost) => cost < old_cost,
        };

        if is_new_best_cost_for_pos {
            costs.insert(positions.clone(), cost);
            for (yd, xd) in [(0, 1), (1, 0), (-1, 0), (0, -1)] {
                let next_positions = positions
                    .iter()
                    .map(|p| {
                        let want = (p.0.wrapping_add_signed(yd), p.1.wrapping_add_signed(xd));
                        match grid.get(want) {
                            Some(b'#') | None => *p,
                            _ => want,
                        }
                    })
                    .collect::<Vec<_>>();

                if next_positions == positions {
                    continue;
                }

                if next_positions.iter().all(|p| grid.get(*p) == Some(&b'S')) {
                    return Ok(cost + 1);
                }

                // Best possible path to end state is the maximum of the cost for any single
                // robot (optimistically, all others would follow the exact same sequence
                // of instructions and end up at their end state)
                let priority = usize::MAX
                    - next_positions
                        .iter()
                        .filter_map(|&p| dist_from_end_map.get(p).copied().flatten())
                        .max()
                        .context("must have some positions")?
                    - cost;

                q.push((priority, next_positions, cost + 1));
            }
        }
    }

    bail!("no p2 answer")
}

fn calculate(raw_inp: &str) -> Result<(u64, u64)> {
    let mut p1: u64 = 1;
    let mut p2: u64 = 1;

    let grids = raw_inp
        .split("\n\n")
        .map(make_byte_grid)
        .collect::<Result<Vec<_>>>()?;

    for grid in grids.iter() {
        let starts = grid
            .indexed_iter()
            .filter(|&(_, itm)| itm == &b'@')
            .map(|(pos, _)| pos)
            .collect::<Vec<_>>();

        let ends = grid
            .indexed_iter()
            .filter(|&(_, itm)| itm == &b'S')
            .map(|(pos, _)| pos)
            .collect::<Vec<_>>();

        p1 *= starts
            .iter()
            .map(|&pos| pathfind(pos, grid))
            .sum::<Result<usize>>()? as u64;

        p2 *= pathfind_multi(&starts, &ends, grid)? as u64;
    }

    Ok((p1, p2))
}

pub fn run_2026_10(inp: &str) -> Result<String> {
    let (p1, p2) = calculate(inp)?;

    Ok(format!("{p1}\n{p2}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_DATA: &str = include_str!("../inputs/examples/2026_10");
    const REAL_DATA: &str = include_str!("../inputs/real/2026_10");

    #[test]
    fn test_example() {
        assert_eq!(calculate(&EXAMPLE_DATA).unwrap(), (48384, 11424));
    }

    #[test]
    fn test_real() {
        assert_eq!(calculate(&REAL_DATA).unwrap(), (41269702656, 965580000));
    }
}
