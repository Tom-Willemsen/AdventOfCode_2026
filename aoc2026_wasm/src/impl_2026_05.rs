use std::{collections::VecDeque, str::FromStr};

use anyhow::{Context, Result, bail};

enum Button {
    Append(i32),
    Mul(i32),
    Div(i32),
    Replace((i32, i32)),
    Octal,
    Backspace,
}

impl Button {
    fn press(&self, n: i32) -> i32 {
        match self {
            Button::Append(x) => n * 10 + x,
            Button::Mul(x) => n * x,
            Button::Div(x) => n / x,
            Button::Replace((x, y)) => {
                let mut result = n;
                for multiplier in [1, 10, 100, 1000] {
                    if (multiplier == 1 || multiplier <= n) && (n / multiplier) % 10 == *x {
                        result += (y - x) * multiplier;
                    }
                }
                result
            }
            Button::Octal => {
                let mut result = 0;
                let mut n = n;
                let mut digit_mul = 1;
                while n > 0 {
                    let rem = n % 8;
                    n /= 8;
                    result += rem * digit_mul;
                    digit_mul *= 10;
                }
                result
            }
            Button::Backspace => n / 10,
        }
    }
}

impl FromStr for Button {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Button> {
        Ok(if s == "[bksp]" {
            Button::Backspace
        } else if s == "[oct]" {
            Button::Octal
        } else if s.get(2..4) == Some("->") {
            Button::Replace((
                s.get(1..2).context("replace n1 exists")?.parse()?,
                s.get(4..5).context("replace n2 exists")?.parse()?,
            ))
        } else if s.starts_with("[/") {
            Button::Div(s.get(2..3).context("div n exists")?.parse()?)
        } else if s.starts_with("[*") {
            Button::Mul(s.get(2..3).context("mul n exists")?.parse()?)
        } else if s.starts_with("[") {
            Button::Append(s.get(1..2).context("append n exists")?.parse()?)
        } else {
            bail!("can't convert button {}", s)
        })
    }
}

fn calculate(raw_inp: &str) -> Result<(i32, i32)> {
    let buttons = raw_inp
        .trim()
        .split_ascii_whitespace()
        .map(|button| button.parse())
        .collect::<Result<Vec<Button>>>()?;

    let mut q = VecDeque::default();
    let mut seen = [false; 10000];
    let mut p1 = 0;
    let mut p2 = 0;

    q.push_back((0, 0));

    while let Some((n, depth)) = q.pop_front() {
        for button in buttons.iter() {
            let result = button.press(n);
            if let Some(v) = seen.get_mut(result as usize)
                && v == &false
            {
                *v = true;
                q.push_back((result, depth + 1));
                p2 += result;
                if depth <= 2 {
                    p1 += result;
                }
            }
        }
    }

    Ok((p1, p2))
}

pub fn run_2026_05(inp: &str) -> Result<String> {
    let (p1, p2) = calculate(inp)?;
    Ok(format!("{p1}\n{p2}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_DATA: &str = include_str!("../inputs/examples/2026_05");
    const REAL_DATA: &str = include_str!("../inputs/real/2026_05");

    #[test]
    fn test_replace() {
        assert_eq!(Button::Replace((1, 8)).press(101), 808);
        assert_eq!(Button::Replace((1, 8)).press(5), 5);
        assert_eq!(Button::Replace((1, 8)).press(15), 85);
        assert_eq!(Button::Replace((1, 8)).press(51), 58);
        assert_eq!(Button::Replace((1, 8)).press(0), 0);
        assert_eq!(Button::Replace((1, 8)).press(1111), 8888);
        assert_eq!(Button::Replace((1, 8)).press(8888), 8888);
        assert_eq!(Button::Replace((8, 1)).press(8888), 1111);
        assert_eq!(Button::Replace((0, 8)).press(0), 8);
    }

    #[test]
    fn test_octal() {
        assert_eq!(Button::Octal.press(123), 173);
        assert_eq!(Button::Octal.press(173), 255);
    }

    #[test]
    fn test_example() {
        assert_eq!(calculate(&EXAMPLE_DATA).unwrap(), (4268, 35332647));
    }

    #[test]
    fn test_real() {
        assert_eq!(calculate(&REAL_DATA).unwrap(), (17893, 45651060));
    }
}
