use ahash::{AHashMap, AHashSet};
use anyhow::{Context, Result};

#[derive(Clone, Copy, Debug)]
struct PosDir {
    y: i32,
    x: i32,
    yd: i32,
    xd: i32,
}

impl PosDir {
    fn mv(&mut self) {
        self.x += self.xd;
        self.y += self.yd;
    }

    fn turn(&mut self, clockwise: bool) {
        match (self.yd, self.xd, clockwise) {
            (0, 1, true) => {
                self.yd = 1;
                self.xd = 0;
            }
            (1, 0, true) => {
                self.yd = 0;
                self.xd = -1;
            }
            (0, -1, true) => {
                self.yd = -1;
                self.xd = 0;
            }
            (-1, 0, true) => {
                self.yd = 0;
                self.xd = 1;
            }
            (0, 1, false) => {
                self.yd = -1;
                self.xd = 0;
            }
            (-1, 0, false) => {
                self.yd = 0;
                self.xd = -1;
            }
            (0, -1, false) => {
                self.yd = 1;
                self.xd = 0;
            }
            (1, 0, false) => {
                self.yd = 0;
                self.xd = 1;
            }
            _ => {}
        }
    }
}

fn flat_layer(
    one: i32,
    two: i32,
    layer: &[i32],
    connections: &AHashMap<i32, Vec<i32>>,
) -> Vec<i32> {
    let mut result = Vec::with_capacity(layer.len());
    result.push(one);
    result.push(two);
    let mut last = one;
    let mut current = two;
    while layer.len() != result.len() {
        for item in connections[&current].iter() {
            if item != &last && layer.contains(item) {
                result.push(*item);
                last = current;
                current = *item;
                break;
            }
        }
    }
    result
}

fn flattened_layers(
    one: i32,
    two: i32,
    layers: Vec<Vec<i32>>,
    connections: &AHashMap<i32, Vec<i32>>,
) -> Result<Vec<Vec<i32>>> {
    let mut result = vec![flat_layer(
        one,
        two,
        layers.first().context("no layers")?,
        connections,
    )];

    for layer in layers.iter().skip(1) {
        if layer.len() == 1 {
            result.push(layer.clone());
            break;
        }
        let prev_layer = result.last().context("no last layer")?;

        let one = *connections[prev_layer
            .get(1)
            .context("insufficient items in previous layer")?]
        .iter()
        .find(|n| layer.contains(n))
        .context("can't find corner for layer")?;

        let two = *connections[prev_layer
            .get(2)
            .context("insufficient items in previous layer")?]
        .iter()
        .find(|n| layer.contains(n))
        .context("can't find edge for layer")?;

        result.push(flat_layer(one, two, layer, connections));
    }

    Ok(result)
}

fn calculate_p2<const IS_EXAMPLE: bool>(
    flat_layers: &[Vec<i32>],
    mut pd: PosDir,
    clockwise: bool,
) -> Option<(i32, i32)> {
    let mut ptarget = None;
    let mut p1 = None;
    let mut p2 = None;
    let mut p3 = None;

    for layer in flat_layers {
        let turns = [layer.len() / 4, layer.len() / 2, 3 * layer.len() / 4];

        for (idx, &itm) in layer.iter().enumerate() {
            if itm == 1 {
                p1 = Some((pd.y, pd.x))
            } else if itm == 2 {
                p2 = Some((pd.y, pd.x))
            } else if itm == 3 {
                p3 = Some((pd.y, pd.x))
            } else if itm == if IS_EXAMPLE { 7 } else { 2026 } {
                ptarget = Some((pd.y, pd.x))
            }

            if turns.contains(&idx) {
                pd.turn(clockwise);
            }
            pd.mv();
        }
        pd.turn(clockwise);
        pd.mv();
        pd.turn(clockwise);
        pd.mv();
        pd.turn(!clockwise);
    }

    let y1: i32 = if IS_EXAMPLE { 11 } else { 47 };
    let x1: i32 = if IS_EXAMPLE { 20 } else { 30 };
    let y2: i32 = if IS_EXAMPLE { 10 } else { 29 };
    let x2: i32 = if IS_EXAMPLE { 22 } else { 59 };
    let y3: i32 = if IS_EXAMPLE { 12 } else { 56 };
    let x3: i32 = if IS_EXAMPLE { 20 } else { 35 };

    let dy = y1 - p1?.0;
    let dx = x1 - p1?.1;

    if p2?.0 + dy == y2 && p2?.1 + dx == x2 && p3?.0 + dy == y3 && p3?.1 + dx == x3 {
        Some((ptarget?.0 + dy, ptarget?.1 + dx))
    } else {
        None
    }
}

fn calculate<const IS_EXAMPLE: bool>(raw_inp: &str) -> Result<(i32, (i32, i32))> {
    let mut connections: AHashMap<i32, Vec<i32>> = AHashMap::default();
    raw_inp
        .lines()
        .filter_map(|line| line.split_once("-"))
        .flat_map(|(a, b)| b.split(",").map(move |i| (a, i)))
        .filter_map(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)))
        .flat_map(|(a, b)| [(a, b), (b, a)])
        .for_each(|(a, b)| {
            connections.entry(a).or_default().push(b);
        });

    let mut layers: Vec<Vec<i32>> = vec![];

    let first_corner = *connections
        .iter()
        .find(|(_, v)| v.len() == 2)
        .context("can't find first corner")?
        .0;

    let first_edge = *connections
        .get(&first_corner)
        .context("can't get connections of first corner")?
        .iter()
        .next()
        .context("first corner has no edge connections")?;

    let mut seen: AHashSet<i32> = AHashSet::default();
    while seen.len() != connections.len() {
        let mut layer = vec![];
        for (&k, v) in connections.iter() {
            if seen.contains(&k) {
                continue;
            }
            let num_connections = v.iter().filter(|c| !seen.contains(c)).count();

            if num_connections < 4 {
                layer.push(k);
            }
        }
        seen.extend(&layer);
        layers.push(layer);
    }

    let part1 = *layers
        .last()
        .context("no layers")?
        .first()
        .context("last layer no content")?;

    let flat_layers = flattened_layers(first_corner, first_edge, layers, &connections)?;

    let mut part2 = None;

    for clockwise in [true, false] {
        for (yd, xd) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
            part2 =
                calculate_p2::<IS_EXAMPLE>(&flat_layers, PosDir { y: 0, x: 0, yd, xd }, clockwise);
            if part2.is_some() {
                break;
            }
        }
        if part2.is_some() {
            break;
        }
    }

    Ok((part1, part2.context("no p2 answer")?))
}

pub fn run_2026_06(inp: &str) -> Result<String> {
    let (p1, p2) = calculate::<false>(inp)?;
    Ok(format!("{p1}\n{},{}", p2.0, p2.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_DATA: &str = include_str!("../inputs/examples/2026_06");
    const REAL_DATA: &str = include_str!("../inputs/real/2026_06");

    #[test]
    fn test_example() {
        assert_eq!(calculate::<true>(&EXAMPLE_DATA).unwrap(), (6, (12, 22)));
    }

    #[test]
    fn test_real() {
        assert_eq!(calculate::<false>(&REAL_DATA).unwrap(), (987, (31, 53)));
    }
}
