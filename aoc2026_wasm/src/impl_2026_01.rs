use anyhow::{Result};

fn calculate(_raw_inp: &str) -> Result<(i32, i32)> {
    let p1 = 0;
    let p2 = 0;

    Ok((p1, p2))
}

pub fn run_2026_01(inp: &str) -> Result<String> {
    let (p1, p2) = calculate(inp)?;
    Ok(format!("{p1}\n{p2}"))
}

#[cfg(test)]
mod tests {
    // use super::*;
    // 
    // const EXAMPLE_DATA: &str = include_str!("../inputs/examples/2025_01");
    // const REAL_DATA: &str = include_str!("../inputs/real/2025_01");
    // 
    // #[test]
    // fn test_example() {
    //     assert_eq!(calculate(&EXAMPLE_DATA).unwrap(), (3, 6));
    // }
    // 
    // #[test]
    // fn test_real() {
    //     assert_eq!(calculate(&REAL_DATA).unwrap(), (1118, 6289));
    // }
}
