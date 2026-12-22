//! Functions of the mathematical and the standard library at the edges of the number format:
//! zeros, subnormal numbers, the greatest number, neighbours of powers and halfway cases.

// Without it the release build computes a constant argument's result while compiling.
use std::hint::black_box;

use crate::grid::magnitudes;

/// The magnitudes every function is given, from zero up.
pub(crate) const EDGES: [f64; 21] = [
    0.0,
    // The least subnormal number, one amid them and the greatest.
    f64::from_bits(1),
    f64::from_bits(0x0000_0123_4567_89ab),
    f64::MIN_POSITIVE.next_down(),
    // The least normal number and the next.
    f64::MIN_POSITIVE,
    f64::MIN_POSITIVE.next_up(),
    0.7,
    // Powers of two between their neighbours.
    1.0_f64.next_down(),
    1.0,
    1.0_f64.next_up(),
    2.0_f64.next_down(),
    2.0,
    2.0_f64.next_up(),
    3.7,
    123.456,
    // Two to the power of 53, above which not every whole number is held.
    9_007_199_254_740_992.0_f64.next_down(),
    9_007_199_254_740_992.0,
    9_007_199_254_740_992.0_f64.next_up(),
    1e300,
    // Two to the power of 1023 and the greatest number.
    f64::from_bits(0x7fe0_0000_0000_0000),
    f64::MAX,
];

/// Magnitudes halfway between two whole numbers, with neighbours of the smaller ones.
pub(crate) const HALVES: [f64; 12] = [
    0.5_f64.next_down(),
    0.5,
    0.5_f64.next_up(),
    1.5,
    2.5_f64.next_down(),
    2.5,
    2.5_f64.next_up(),
    3.5,
    // The halves on both sides of two to the power of 51, and the two greatest there are.
    2_251_799_813_685_247.5,
    2_251_799_813_685_248.5,
    4_503_599_627_370_494.5,
    4_503_599_627_370_495.5,
];

/// The numbers nearest to powers of ten; from 1 to 1e22 they are the powers themselves.
const POWERS_OF_TEN: [f64; 17] = [
    1e-320, 1e-308, 1e-300, 1e-100, 1e-10, 1e-3, 1e-2, 1e-1, 1e1, 1e2, 1e3, 1e10, 1e15, 1e22, 1e23,
    1e100, 1e308,
];

/// The magnitudes `fmod` divides by.
const DIVISORS: [f64; 7] = [
    f64::from_bits(1),
    f64::MIN_POSITIVE,
    0.1,
    1.0,
    3.0,
    1e300,
    f64::MAX,
];

/// The powers of two `ldexp` scales by: to zero, into the subnormal numbers, among the normal
/// ones and to infinity.
const SCALES: [i32; 19] = [
    i32::MIN,
    -2098,
    -1076,
    -1075,
    -1074,
    -1073,
    -1023,
    -1022,
    -53,
    -1,
    0,
    1,
    53,
    1023,
    1024,
    1074,
    2097,
    2098,
    i32::MAX,
];

/// An exponent the elementary functions' table holds over the shared grid, given here the edges
/// alone.
const HALF: f64 = 0.5;
/// Exponents that table does not hold.
const OTHER_EXPONENTS: [f64; 5] = [-1.7, -0.5, 0.1, 1.0 / 3.0, 1.5];

/// The bits of single-precision magnitudes: zero, the subnormal numbers' ends, the least normal
/// number and the next, 0.1, 1 between its neighbours, 3.7 and the greatest number.
const SINGLES: [u32; 11] = [
    0x0000_0000,
    0x0000_0001,
    0x007f_ffff,
    0x0080_0000,
    0x0080_0001,
    0x3dcc_cccd,
    0x3f7f_ffff,
    0x3f80_0000,
    0x3f80_0001,
    0x406c_cccd,
    0x7f7f_ffff,
];
/// The sign bit of a single-precision number.
const SINGLE_SIGN: u32 = 0x8000_0000;

/// A function that takes one argument.
type OfOneArgument = fn(f64) -> f64;

/// Every result, a line a result: the function's name, its arguments and its value, parted by
/// tabs, each floating-point number in seventeen significant digits. No argument is one whose
/// result is not a number.
#[must_use]
pub fn table() -> String {
    let mut text = String::new();
    push_of_one_argument(&mut text);
    push_remainders(&mut text);
    push_scalings(&mut text);
    push_powers(&mut text);
    push_widenings(&mut text);
    text
}

/// The magnitudes, each with both signs, hidden from the compiler.
fn signed(magnitudes: &[f64]) -> Vec<f64> {
    black_box(magnitudes)
        .iter()
        .flat_map(|&x| [x, -x])
        .collect()
}

/// The edges a function not defined below zero is given: both zeros and every positive one,
/// hidden from the compiler.
fn not_below_zero() -> Vec<f64> {
    let mut all = vec![-0.0];
    all.extend(EDGES);
    black_box(all)
}

/// Adds the lines of the functions that take one argument and give one value.
fn push_of_one_argument(text: &mut String) {
    let mut both_signs = signed(&EDGES);
    both_signs.extend(signed(&HALVES));
    let mut around_powers = not_below_zero();
    for power in black_box(POWERS_OF_TEN) {
        around_powers.extend([power.next_down(), power, power.next_up()]);
    }
    let functions: [(&str, OfOneArgument, &[f64]); 6] = [
        ("rint", libm::rint, &both_signs),
        ("floor", f64::floor, &both_signs),
        ("trunc", f64::trunc, &both_signs),
        ("abs", f64::abs, &both_signs),
        ("sqrt", f64::sqrt, &not_below_zero()),
        ("log10", libm::log10, &around_powers),
    ];
    for (name, function, arguments) in functions {
        for &argument in arguments {
            let value = function(argument);
            text.push_str(&format!("{name}\t{argument:.16e}\t{value:.16e}\n"));
        }
    }
}

/// Adds the lines of `fmod`: the dividend, the divisor and the remainder.
fn push_remainders(text: &mut String) {
    let divisors = signed(&DIVISORS);
    for dividend in signed(&EDGES) {
        for &divisor in &divisors {
            let value = libm::fmod(dividend, divisor);
            text.push_str(&format!(
                "fmod\t{dividend:.16e}\t{divisor:.16e}\t{value:.16e}\n"
            ));
        }
    }
}

/// Adds the lines of `frexp`, the number, its fraction and its exponent, and of `ldexp`, the
/// number, the power of two and the scaled number.
fn push_scalings(text: &mut String) {
    let numbers = signed(&EDGES);
    for &number in &numbers {
        let (fraction, exponent) = libm::frexp(number);
        text.push_str(&format!(
            "frexp\t{number:.16e}\t{fraction:.16e}\t{exponent}\n"
        ));
    }
    for &number in &numbers {
        for scale in SCALES {
            let value = libm::ldexp(number, scale);
            text.push_str(&format!("ldexp\t{number:.16e}\t{scale}\t{value:.16e}\n"));
        }
    }
}

/// Adds the lines of `pow`, the base, the exponent and the power: the edges to every exponent,
/// the shared grid to those the elementary functions' table lacks.
fn push_powers(text: &mut String) {
    let edges = not_below_zero();
    push_powers_of(text, &edges, &[HALF]);
    push_powers_of(text, &edges, &OTHER_EXPONENTS);
    push_powers_of(text, &magnitudes(), &OTHER_EXPONENTS);
}

/// Adds the lines of `pow` for each base to each exponent.
fn push_powers_of(text: &mut String, bases: &[f64], exponents: &[f64]) {
    for &base in bases {
        for &exponent in exponents {
            let value = libm::pow(base, exponent);
            text.push_str(&format!(
                "pow\t{base:.16e}\t{exponent:.16e}\t{value:.16e}\n"
            ));
        }
    }
}

/// Adds the lines of the widening: the single-precision number and the double-precision one.
fn push_widenings(text: &mut String) {
    for magnitude in black_box(SINGLES) {
        for bits in [magnitude, magnitude | SINGLE_SIGN] {
            let single = f32::from_bits(bits);
            let value = f64::from(single);
            text.push_str(&format!("widen\t{single:.16e}\t{value:.16e}\n"));
        }
    }
}
