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
