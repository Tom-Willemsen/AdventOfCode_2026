use anyhow::{Context, Result};

fn trianglesum(n: u64) -> u64 {
    (n * (n + 1)) / 2
}

// Thou shalt not binary search to avoid simple maths.
fn inv_floor_trianglesum(n: u64) -> u64 {
    let mut lb = 0;
    let mut ub = (u32::MAX - 1) as u64;
    while ub > lb + 1 {
        let mid = (ub + lb) / 2;
        if trianglesum(mid) > n {
            ub = mid;
        } else {
            lb = mid;
        }
    }
    ub
}

fn compute_pw_byte(seed: &[u8], c: u64) -> u8 {
    let seedlen = seed.len() as u64;
    let mut pos = c;
    while pos >= seedlen {
        let steps = inv_floor_trianglesum(pos - seedlen);
        let offset_from_step_start = pos - seedlen - trianglesum(steps - 1);
        pos = steps - 1 + (steps - offset_from_step_start - 1);
    }
    *seed.get(pos as usize).expect("must be in range")
}

fn compute_pw<const OFFSET: u64>(seed: &[u8], start: u64, length: u64) -> String {
    let mut pw = Vec::with_capacity(length as usize);

    for c in OFFSET + start - 1..OFFSET + start + length - 1 {
        pw.push(compute_pw_byte(seed, c));
    }

    String::from_utf8_lossy_owned(pw)
}

fn calculate(raw_inp: &str) -> Result<(String, String)> {
    let seed: Vec<u8> = raw_inp
        .lines()
        .filter_map(|s| s.strip_prefix("Seed: "))
        .map(|s| s.bytes().collect())
        .next()
        .context("no seed")?;
    let start: u64 = raw_inp
        .lines()
        .filter_map(|s| s.strip_prefix("Password start: "))
        .map(|s| s.parse())
        .next()
        .context("no start")?
        .context("couldn't parse")?;
    let length: u64 = raw_inp
        .lines()
        .filter_map(|s| s.strip_prefix("Password length: "))
        .map(|s| s.parse())
        .next()
        .context("no length")?
        .context("couldn't parse")?;

    let p1 = compute_pw::<0>(&seed, start, length);
    let p2 = compute_pw::<100000000000000>(&seed, start, length);
    Ok((p1, p2))
}

pub fn run_2026_08(inp: &str) -> Result<String> {
    let (p1, p2) = calculate(inp)?;
    Ok(format!("{p1}\n{p2}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_DATA: &str = include_str!("../inputs/examples/2026_08");
    const REAL_DATA: &str = include_str!("../inputs/real/2026_08");

    #[test]
    fn test_example() {
        assert_eq!(
            calculate(&EXAMPLE_DATA).unwrap(),
            ("dceacbed".to_owned(), "edebcaac".to_owned())
        );
    }

    #[test]
    fn test_real() {
        assert_eq!(
            calculate(&REAL_DATA).unwrap(),
            ("mhsvkpmhfdvksdpm".to_owned(), "vkpmshfdvkppdshf".to_owned())
        );
    }
}
