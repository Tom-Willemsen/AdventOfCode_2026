mod grid_util;
mod impl_2026_01;
mod impl_2026_02;
mod impl_2026_03;
mod impl_2026_04;
mod impl_2026_05;
mod impl_2026_06;
mod impl_2026_07;
mod impl_2026_08;
// mod impl_2026_09;
mod impl_2026_10;

pub use wasm_bindgen_rayon::init_thread_pool;

use anyhow::anyhow;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run_day(day: u32, input: &str) -> String {
    let res = match day {
        1 => impl_2026_01::run_2026_01(input),
        2 => impl_2026_02::run_2026_02(input),
        3 => impl_2026_03::run_2026_03(input),
        4 => impl_2026_04::run_2026_04(input),
        5 => impl_2026_05::run_2026_05(input),
        6 => impl_2026_06::run_2026_06(input),
        7 => impl_2026_07::run_2026_07(input),
        8 => impl_2026_08::run_2026_08(input),
        // 9 => impl_2026_09::run_2026_09(input),
        10 => impl_2026_10::run_2026_10(input),
        _ => Err(anyhow!("No solution for that day yet")),
    };

    res.unwrap_or_else(|e| format!("Error: {}", e))
}
