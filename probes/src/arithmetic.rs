//! Sums and products in a fixed order over the grid, where a fused multiply-add or a changed
//! order of the operations would show in the last bits.

use crate::grid::magnitudes;

/// The coefficients of the polynomial, the highest power first.
const COEFFICIENTS: [f64; 6] = [0.1, -0.7, 1.3, -1.9, 2.3, -3.1];

/// The polynomial at `x`, by Horner's rule: a product and a sum at every step.
fn polynomial(x: f64) -> f64 {
    let mut value = 0.0;
    for coefficient in COEFFICIENTS {
        value = value * x + coefficient;
    }
    value
}

/// Every result, a line a result: its name, its argument where it has one, and its value, parted
/// by tabs, each number in seventeen significant digits.
#[must_use]
pub fn table() -> String {
    let positive = magnitudes();
    let mut text = String::new();
    for &magnitude in &positive {
        for argument in [magnitude, -magnitude] {
            let value = polynomial(argument);
            text.push_str(&format!("polynomial\t{argument:.16e}\t{value:.16e}\n"));
        }
    }
    let mut count = 0.0;
    let mut sum = 0.0;
    let mut sum_of_squares = 0.0;
    let mut dot = 0.0;
    for (&forward, &backward) in positive.iter().zip(positive.iter().rev()) {
        count += 1.0;
        sum += forward;
        sum_of_squares += forward * forward;
        dot += forward * backward;
    }
    let mean = sum / count;
    let mut squared_deviations = 0.0;
    for &magnitude in &positive {
        squared_deviations += (magnitude - mean) * (magnitude - mean);
    }
    let variance = squared_deviations / (count - 1.0);
    for (name, value) in [
        ("sum", sum),
        ("sum-of-squares", sum_of_squares),
        ("dot", dot),
        ("mean", mean),
        ("variance", variance),
    ] {
        text.push_str(&format!("{name}\t{value:.16e}\n"));
    }
    text
}
