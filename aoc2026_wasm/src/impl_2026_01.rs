use ahash::AHashMap;
use anyhow::{Context, Result};
use std::collections::hash_map::Entry;

fn calculate(raw_inp: &str) -> Result<(i32, i32)> {
    let mut frequencies = AHashMap::with_capacity(2048);

    raw_inp
        .trim()
        .split_ascii_whitespace()
        .filter_map(|n| n.parse().ok())
        .for_each(|n: i32| {
            match frequencies.entry(n) {
                Entry::Occupied(mut e) => *e.get_mut() += 1,
                Entry::Vacant(e) => {
                    e.insert(1);
                }
            };
        });

    let mut frequencies = frequencies.iter().map(|(k, v)| (v, k)).collect::<Vec<_>>();

    frequencies.sort_unstable();

    let length = frequencies.len();

    let p2 = frequencies.first().context("not enough numbers")?.1
        * frequencies.get(1).context("not enough numbers")?.1
        * frequencies.get(2).context("not enough numbers")?.1;

    let p1 = frequencies.get(length - 1).context("not enough numbers")?.1
        * frequencies.get(length - 2).context("not enough numbers")?.1
        * frequencies.get(length - 3).context("not enough numbers")?.1;

    Ok((p1, p2))
}

pub fn run_2026_01(inp: &str) -> Result<String> {
    let (p1, p2) = calculate(inp)?;
    Ok(format!("{p1}\n{p2}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_DATA: &str = include_str!("../inputs/examples/2026_01");
    const REAL_DATA: &str = include_str!("../inputs/real/2026_01");

    #[test]
    fn test_example() {
        assert_eq!(calculate(&EXAMPLE_DATA).unwrap(), (186276, 193050));
    }

    #[test]
    fn test_real() {
        assert_eq!(calculate(&REAL_DATA).unwrap(), (82169685, 201179790));
    }
}
