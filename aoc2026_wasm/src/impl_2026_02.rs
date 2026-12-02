use anyhow::Result;

fn char_to_offset(ch: u8) -> Option<i32> {
    match ch {
        b'r' => Some(0),
        b'o' => Some(1),
        b'y' => Some(2),
        b'g' => Some(3),
        b'b' => Some(4),
        b'v' => Some(5),
        _ => None,
    }
}

fn calculate(raw_inp: &str) -> Result<(i32, i32)> {
    let mut p1: i32 = 0;
    let mut p2: i32 = 0;

    let mut frequencies = [0; 6];

    raw_inp
        .trim()
        .bytes()
        .filter_map(char_to_offset)
        .for_each(|offset| {
            p1 += 1;
            p1 += (offset - (p1.rem_euclid(6))).rem_euclid(6);

            *frequencies
                .get_mut(offset as usize)
                .expect("all offsets are valid") += 1;
        });

    for offset in [0, 5, 4, 3, 2, 1] {
        let times = *frequencies.get(offset as usize).unwrap_or(&0);
        if times >= 1 {
            p2 += 1;
            p2 += (offset - (p2.rem_euclid(6))).rem_euclid(6);
            p2 += (times - 1) * 6;
        }
    }

    Ok((p1, p2))
}

pub fn run_2026_02(inp: &str) -> Result<String> {
    let (p1, p2) = calculate(inp)?;
    Ok(format!("{p1}\n{p2}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const REAL_DATA: &str = include_str!("../inputs/real/2026_02");

    #[test]
    fn test_example() {
        assert_eq!(calculate("obbvb").unwrap().0, 16);
        assert_eq!(calculate("roygbv").unwrap().0, 11);
        assert_eq!(calculate("vbgyor").unwrap().0, 30);
        assert_eq!(calculate("vvvvvv").unwrap().0, 35);

        assert_eq!(calculate("rybryb").unwrap().1, 32);
        assert_eq!(calculate("vrvbvg").unwrap().1, 33);
        assert_eq!(calculate("groovyyoyo").unwrap().1, 55);
        assert_eq!(calculate("roygbvroygbvroygbv").unwrap().1, 103);
    }

    #[test]
    fn test_real() {
        assert_eq!(calculate(&REAL_DATA).unwrap(), (3585, 5977));
    }
}
