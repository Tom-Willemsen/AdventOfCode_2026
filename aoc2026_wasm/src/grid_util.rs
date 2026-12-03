use anyhow::{Context, Result};
use ndarray::Array2;

pub fn make_bool_grid<const TRUE_CHAR: u8>(raw_inp: &str) -> Result<Array2<bool>> {
    let columns = raw_inp
        .trim()
        .bytes()
        .position(|c| c == b'\n')
        .context("can't get column count")?;

    Array2::from_shape_vec(
        ((raw_inp.trim().len() + 1) / (columns + 1), columns),
        raw_inp
            .bytes()
            .filter(|&x| x != b'\n')
            .map(|b| b == TRUE_CHAR)
            .collect(),
    )
    .context("can't make array")
}
