use std::{collections::VecDeque, str::FromStr};

use ahash::AHashMap;
use anyhow::{Context, Result, bail};
use itertools::Itertools;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
enum Location {
    At(String, i32, i32),
    Relative(String, i32, i32, String),
    Between(String, String, String),
}

impl FromStr for Location {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Location> {
        Ok(if let Some((itm, loc)) = s.split_once(" is at ") {
            let (y, x) = loc.split_once(",").context("invalid format")?;
            let y = y.parse()?;
            let x = x.parse()?;
            Location::At(itm.to_owned(), y, x)
        } else if let Some((itm, loc)) = s.split_once(" is between ") {
            let (a, b) = loc.split_once(" and ").context("invalid format")?;
            Location::Between(itm.to_owned(), a.to_owned(), b.to_owned())
        } else if let Some((itm, loc)) = s.split_once(" is ") {
            let (coord, itm2) = loc.split_once(" from ").context("invalid format")?;
            let (y, x) = coord.split_once(",").context("invalid format")?;
            let y = y.parse()?;
            let x = x.parse()?;
            Location::Relative(itm.to_owned(), y, x, itm2.to_owned())
        } else {
            bail!("can't parse location")
        })
    }
}

fn calculate<const P1_ONLY: bool>(raw_inp: &str) -> Result<((i32, i32), (i32, i32))> {
    let locations = raw_inp
        .lines()
        .map(|line| line.parse())
        .collect::<Result<Vec<Location>>>()?;

    let mut locations: VecDeque<_> = locations.into();
    let mut places: AHashMap<String, (i32, i32)> = AHashMap::default();

    let mut p1 = None;
    let mut p2 = if P1_ONLY { Some((0, 0)) } else { None };

    let mut extra_locations = vec![];

    for [loc1, loc2] in locations
        .iter()
        .filter(|e| matches!(e, Location::Between(_, _, _)))
        .array_combinations::<2>()
    {
        if let Location::Between(b1, i1, j1) = loc1
            && let Location::Between(b2, i2, j2) = loc2
        {
            if !locations.iter().any(|e| match e {
                Location::Relative(s, _, _, e) => {
                    ([i1, j1].contains(&s) && [i2, j2].contains(&e))
                        || ([i1, j1].contains(&e) && [i2, j2].contains(&s))
                }
                _ => false,
            }) {
                continue;
            }

            for q in locations
                .iter()
                .filter(|e| matches!(e, Location::Relative(_, _, _, _)))
                .combinations(2)
            {
                let q0 = q.first().expect("exists");
                let q1 = q.get(1).expect("exists");
                for [loc3, loc4] in [[q0, q1], [q1, q0]] {
                    if let Location::Relative(s1, y1, x1, e1) = loc3
                        && let Location::Relative(s2, y2, x2, e2) = loc4
                        && (*y1 != 0 || *x1 != 0)
                        && ((y1 == y2 && x1 == x2) || (*y1 == -y2 && *x1 == -x2))
                        && [i1, j1].contains(&s1)
                        && [i2, j2].contains(&e1)
                        && ([i1, j1].contains(&s2) || [i1, j1].contains(&e2))
                        && ([i2, j2].contains(&s2) || [i2, j2].contains(&e2))
                        && ![i1, j1].contains(&i2)
                        && ![i1, j1].contains(&j2)
                        && ![i2, j2].contains(&i1)
                        && ![i2, j2].contains(&j1)
                    {
                        extra_locations.push(Location::Relative(b1.clone(), *y1, *x1, b2.clone()));
                    }
                }
            }
        }
    }

    for [loc, loc2] in locations
        .iter()
        .filter(|e| matches!(e, Location::Between(_, _, _)))
        .array_combinations::<2>()
    {
        if let Location::Between(b1, i1, j1) = loc
            && let Location::Between(b2, i2, j2) = loc2
        {
            if b1 != b2 && ((i1 == i2 && j1 == j2) || (i1 == j2 && i2 == j1)) {
                extra_locations.push(Location::Relative(b1.clone(), 0, 0, b2.clone()));
            }
            if b1 != b2 && ((i1 == j2 && j1 == i2) || (i1 == i2 && i2 == j1)) {
                extra_locations.push(Location::Relative(b1.clone(), 0, 0, b2.clone()));
            }
            if (i1 != i2) && (b1 == b2 && j1 == j2) {
                extra_locations.push(Location::Relative(i1.clone(), 0, 0, i2.clone()));
            }
            if (j1 != j2) && (b1 == b2 && i1 == i2) {
                extra_locations.push(Location::Relative(j1.clone(), 0, 0, j2.clone()));
            }
            if (i1 != j2) && (b1 == b2 && j1 == i2) {
                extra_locations.push(Location::Relative(i1.clone(), 0, 0, j2.clone()));
            }
            if (j1 != i2) && (b1 == b2 && j2 == i1) {
                extra_locations.push(Location::Relative(j1.clone(), 0, 0, i2.clone()));
            }
        }
    }

    locations.extend(extra_locations);

    while let Some(ref loc) = locations.pop_front() {
        match loc {
            Location::At(place, y, x) => {
                places.insert(place.clone(), (*y, *x));
            }
            Location::Relative(place, rel_y, rel_x, rel_to) => {
                if let Some(&(rel_to_y, rel_to_x)) = places.get(rel_to) {
                    places.insert(place.clone(), (rel_to_y + rel_y, rel_to_x + rel_x));
                }
                if let Some(&(rel_to_y, rel_to_x)) = places.get(place) {
                    places.insert(rel_to.clone(), (rel_to_y - rel_y, rel_to_x - rel_x));
                }

                if !places.contains_key(place) || !places.contains_key(rel_to) {
                    locations.push_back(loc.clone());
                }
            }
            Location::Between(between, one, two) => {
                if let Some((y1, x1)) = places.get(one)
                    && let Some((y2, x2)) = places.get(two)
                    && (y1 + y2) % 2 == 0
                    && (x1 + x2) % 2 == 0
                {
                    places.insert(between.clone(), ((y1 + y2) / 2, (x1 + x2) / 2));
                }

                if let Some((y1, x1)) = places.get(one)
                    && let Some((y2, x2)) = places.get(between)
                {
                    places.insert(two.clone(), (y2 + (y2 - y1), (x2 + (x2 - x1))));
                }

                if let Some((y1, x1)) = places.get(two)
                    && let Some((y2, x2)) = places.get(between)
                {
                    places.insert(one.clone(), (y2 + (y2 - y1), x2 + (x2 - x1)));
                }

                if !places.contains_key(between)
                    || !places.contains_key(one)
                    || !places.contains_key(two)
                {
                    locations.push_back(loc.clone());
                }
            }
        }

        if p1.is_none()
            && let Some(&(y, x)) = places.get("SHOVEL")
        {
            p1 = Some((y, x));
        }
        if p2.is_none()
            && let Some(&(y, x)) = places.get("X")
        {
            p2 = Some((y, x));
        }
        if p1.is_some() && p2.is_some() {
            break;
        }
    }

    Ok((p1.context("no p1 answer?")?, p2.context("no p2 answer")?))
}

pub fn run_2026_07(inp: &str) -> Result<String> {
    let (p1, p2) = calculate::<false>(inp)?;
    Ok(format!("{},{}\n{},{}", p1.0, p1.1, p2.0, p2.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_DATA: &str = include_str!("../inputs/examples/2026_07");
    const REAL_DATA: &str = include_str!("../inputs/real/2026_07");

    #[test]
    fn test_example() {
        assert_eq!(calculate::<true>(&EXAMPLE_DATA).unwrap().0, (10185, 13797));
    }

    #[test]
    fn test_real() {
        assert_eq!(
            calculate::<false>(&REAL_DATA).unwrap(),
            ((11866, 13526), (14335, 14975))
        );
    }
}
