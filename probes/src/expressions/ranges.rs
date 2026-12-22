//! Functions of the mathematical and the standard library over ranges and at edges that no other
//! table holds.

use std::hint::black_box;

use super::{push_line, with_exponent};
use crate::edge_cases::{EDGES, HALVES};

/// Where the exponential's two ranges begin, the shared grid's greatest argument below overflow,
/// and how many steps lead to the range's end.
const EXP_FIRST: f64 = 665.6;
const EXP_STEPS: u32 = 40;
/// The steps towards overflow and, below zero, through the subnormal results to zero.
const EXP_STEP_UP: f64 = 1.1;
const EXP_STEP_DOWN: f64 = 2.0;
/// Arguments on both sides of the last finite, the last normal and the last positive result.
const EXP_EDGES: [f64; 6] = [
    709.782712893384,
    709.7827128933841,
    -708.3964185322641,
    -708.3964185322642,
    -745.1332191019411,
    -745.1332191019412,
];

/// The logarithm's arguments beyond the grid: the least exponent in size, the step to the next and
/// how many there are on each side of one.
const LOG_FIRST: i64 = 31;
const LOG_STEP: usize = 33;
const LOG_COUNT: usize = 31;
const LOG_LAST: i64 = 1021;
/// The logarithm's arguments at the two ends of the format.
const LOG_EDGES: [f64; 8] = [
    f64::from_bits(1),
    f64::from_bits(2),
    f64::from_bits(3),
    f64::from_bits(0x0000_0123_4567_89ab),
    f64::MIN_POSITIVE.next_down(),
    f64::MIN_POSITIVE,
    f64::MAX.next_down(),
    f64::MAX,
];

/// Magnitudes about which `log1p` and `expm1` leave their argument as it is or change their way.
const SMALL: [f64; 6] = [
    f64::EPSILON / 4.0,
    f64::EPSILON / 2.0,
    f64::EPSILON,
    1.0 / 536_870_912.0,
    1.0 / 134_217_728.0,
    1.1 / 1_048_576.0,
];
/// Arguments of `expm1` near its overflow and where its value comes to minus one.
const EXPM1_ENDS: [f64; 6] = [
    709.782712893384,
    709.7827128933841,
    -36.7,
    -37.5,
    -38.9,
    -56.1,
];

/// Adds the lines of the library's functions over those ranges, then of three exact functions at
/// the edges of the number format.
pub(super) fn push_ranges(text: &mut String) {
    push_exponentials(text);
    push_logarithms(text);
    push_near_zero(text);
    push_exact(text);
}

/// Adds the lines of the exponential up to overflow and down through its subnormal results.
fn push_exponentials(text: &mut String) {
    let mut arguments = Vec::new();
    for step in 0..=EXP_STEPS {
        arguments.push(EXP_FIRST + EXP_STEP_UP * f64::from(step));
        arguments.push(-(EXP_FIRST + EXP_STEP_DOWN * f64::from(step)));
    }
    arguments.extend(EXP_EDGES);
    for argument in black_box(arguments) {
        push_line(text, "exp", &[argument, libm::exp(argument)]);
    }
}

/// Adds the lines of the logarithm from the least subnormal number to the grid and from the grid
/// to the greatest number.
fn push_logarithms(text: &mut String) {
    let mut arguments = LOG_EDGES.to_vec();
    let exponents = (LOG_FIRST..=LOG_LAST).step_by(LOG_STEP).take(LOG_COUNT);
    for (index, exponent) in (1..).zip(exponents) {
        arguments.push(with_exponent(index, -exponent).abs());
        arguments.push(with_exponent(index, exponent).abs());
    }
    for argument in black_box(arguments) {
        push_line(text, "log", &[argument, libm::log(argument)]);
    }
}

/// Adds the lines of `log1p` and `expm1` at the edges, `log1p` above minus one alone.
fn push_near_zero(text: &mut String) {
    let arguments: Vec<f64> = EDGES.iter().chain(&SMALL).flat_map(|&x| [x, -x]).collect();
    for &argument in black_box(&arguments) {
        if argument > -1.0 {
            push_line(text, "log1p", &[argument, libm::log1p(argument)]);
        }
    }
    for &argument in black_box(&arguments).iter().chain(black_box(&EXPM1_ENDS)) {
        push_line(text, "expm1", &[argument, libm::expm1(argument)]);
    }
}

/// Adds the lines of `ceil` and `signum`, and of the total order of each edge and the next one,
/// taken both ways and with itself.
fn push_exact(text: &mut String) {
    let edges: Vec<f64> = EDGES.iter().flat_map(|&x| [x, -x]).collect();
    let halves = HALVES.iter().flat_map(|&x| [x, -x]);
    let both: Vec<f64> = edges.iter().copied().chain(halves).collect();
    for &argument in black_box(&both) {
        push_line(text, "ceil", &[argument, argument.ceil()]);
    }
    for &argument in black_box(&both) {
        push_line(text, "signum", &[argument, argument.signum()]);
    }
    for (&a, &b) in black_box(&edges).iter().zip(edges.iter().skip(1)) {
        for (left, right) in [(a, b), (b, a), (a, a)] {
            let order = left.total_cmp(&right);
            text.push_str(&format!(
                "total-cmp\t{left:.16e}\t{right:.16e}\t{order:?}\n"
            ));
        }
    }
}
