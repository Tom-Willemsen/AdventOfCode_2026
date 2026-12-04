use anyhow::{Result, bail};

fn barcodeify(s: &[u8]) -> Result<usize> {
    for length in 1..s.len() + 1 {
        let mut valid = true;

        for pos in 0..length {
            let mut p = pos;
            let mut code_c = None;

            while let Some(c) = s.get(p) {
                if c != &b'?' {
                    if code_c.is_none() {
                        code_c = Some(c)
                    } else if code_c != Some(c) {
                        valid = false;
                        break;
                    }
                }
                p += length;
            }

            if !valid {
                break;
            }
        }

        if valid {
            return Ok(length);
        }
    }
    bail!(
        "Cannot barcodeify {}",
        String::from_utf8_lossy_owned(s.to_vec())
    )
}

fn calculate(raw_inp: &str) -> Result<(usize, usize)> {
    let p1 = raw_inp
        .lines()
        .map(|s| s.as_bytes())
        .map(barcodeify)
        .sum::<Result<usize>>()?;

    let p2 = barcodeify(
        &raw_inp
            .bytes()
            .filter(|c| !c.is_ascii_whitespace())
            .collect::<Vec<_>>(),
    )?;

    Ok((p1, p2))
}

pub fn run_2026_04(inp: &str) -> Result<String> {
    let (p1, p2) = calculate(inp)?;
    Ok(format!("{p1}\n{p2}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_DATA: &str = include_str!("../inputs/examples/2026_04");
    const REAL_DATA: &str = include_str!("../inputs/real/2026_04");

    #[test]
    fn test_example() {
        assert_eq!(calculate(&EXAMPLE_DATA).unwrap().0, 16);
    }

    #[test]
    fn test_real() {
        assert_eq!(calculate(&REAL_DATA).unwrap(), (7928, 1844));
    }
}
