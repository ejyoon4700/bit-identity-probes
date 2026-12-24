//! Functions of the mathematical library that no other table holds, the fused multiply-add, the
//! arctangent, the base-2 exponential and logarithm and the library's own square root, and its
//! powers and exponentials at arguments beyond those of the other tables.

use std::collections::BTreeSet;
// Without it the release build computes a constant argument's result while compiling.
use std::hint::black_box;

use crate::grid::magnitudes;

/// Magnitudes over nearly the whole range of the format, each ten to the power of 25 times the
/// one before.
const DECADES: [f64; 25] = [
    1e-300, 1e-275, 1e-250, 1e-225, 1e-200, 1e-175, 1e-150, 1e-125, 1e-100, 1e-75, 1e-50, 1e-25,
    1.0, 1e25, 1e50, 1e75, 1e100, 1e125, 1e150, 1e175, 1e200, 1e225, 1e250, 1e275, 1e300,
];

/// The sizes of the factors whose rounded product is taken away again.
const LEFT_SIZES: [f64; 8] = [1e-300, 1e-250, 1e-150, 1e-50, 1e-10, 1.0, 1e5, 5e9];
const RIGHT_SIZES: [f64; 7] = [1e-9, 1e-5, 1.0, 1e4, 1e8, 1e12, 5e15];
/// Factors whose product a number holds exactly, so that taking it away leaves zero.
const EXACT_FACTORS: [[f64; 2]; 5] = [
    [1.5, 2.0],
    [3.0, 0.375],
    [134_217_729.0, 7.0],
    [1.25e10, 8192.0],
    [LEAST, 3.0],
];
/// By how much two factors fall short of two to the power of 27: their product is an odd number of
/// 54 bits, halfway between two numbers.
const SHORTFALLS: [[f64; 2]; 6] = [
    [1.0, 1.0],
    [1.0, 3.0],
    [5.0, 7.0],
    [11.0, 1.0],
    [1001.0, 13.0],
    [70_001.0, 90_009.0],
];
/// What is added to such a product: nothing, what tips it to either side, and half a step
/// between the numbers there.
const TIPS: [f64; 7] = [0.0, 1e-300, -1e-300, 1e-5, -1e-5, 1.0, -1.0];

/// The least and the greatest subnormal number.
const LEAST: f64 = f64::from_bits(1);
const GREATEST_SUBNORMAL: f64 = f64::MIN_POSITIVE.next_down();
/// Two to the powers of 512, 1023, 970, -537 and -538.
const TWO_TO_512: f64 = f64::from_bits(0x5ff0_0000_0000_0000);
const TWO_TO_1023: f64 = f64::from_bits(0x7fe0_0000_0000_0000);
const TWO_TO_970: f64 = f64::from_bits(0x7c90_0000_0000_0000);
const TWO_TO_MINUS_537: f64 = f64::from_bits(0x1e60_0000_0000_0000);
const TWO_TO_MINUS_538: f64 = f64::from_bits(0x1e50_0000_0000_0000);
/// Factors and a summand of which the product alone would overflow, underflow or stand at the edge
/// of either.
const EXTREMES: [[f64; 3]; 23] = [
    // The product overflows, the result does not.
    [TWO_TO_512, TWO_TO_512, -TWO_TO_1023],
    [TWO_TO_512, 1.1 * TWO_TO_512, -f64::MAX],
    [1.3 * TWO_TO_512, 1.1 * TWO_TO_512, -f64::MAX],
    [1.7 * TWO_TO_512, 1.1 * TWO_TO_512, -f64::MAX],
    [1e300, 3e8, -1.7e308],
    [1e308, 2.7, -1e308],
    [f64::MAX, 2.0, -f64::MAX],
    [f64::MAX, 1.0_f64.next_up(), -1e300],
    // The result is halfway from the greatest number to the next power of two, and just below.
    [f64::MAX, 1.0, TWO_TO_970],
    [f64::MAX, 1.0, TWO_TO_970.next_down()],
    // The product underflows, the result is not lost.
    [1e-200, 1e-200, 1.1],
    [1e-200, -1e-200, 1.0],
    [1e-300, 1e-300, 1e-300],
    [1e-300, -1e-300, f64::MIN_POSITIVE],
    [1e-300, 1e-20, f64::MIN_POSITIVE],
    [1e-300, 1e-20, GREATEST_SUBNORMAL],
    [1e-300, 3e-20, LEAST],
    // The product is half the least subnormal number, and just above and below it.
    [TWO_TO_MINUS_537, TWO_TO_MINUS_538, LEAST],
    [TWO_TO_MINUS_537, TWO_TO_MINUS_538, 2.0 * LEAST],
    [TWO_TO_MINUS_537, TWO_TO_MINUS_538, 0.0],
    [TWO_TO_MINUS_537, TWO_TO_MINUS_538.next_up(), 0.0],
    [TWO_TO_MINUS_537, TWO_TO_MINUS_538.next_down(), LEAST],
    [TWO_TO_MINUS_537, TWO_TO_MINUS_538, GREATEST_SUBNORMAL],
];

/// The arctangent's magnitudes beside the grid's: the format's edges and one so great that the
/// arctangent comes to half of pi.
const ATAN_EDGES: [f64; 6] = [
    0.0,
    LEAST,
    GREATEST_SUBNORMAL,
    f64::MIN_POSITIVE,
    1e16,
    f64::MAX,
];
/// Magnitudes at which the arctangent changes its way, each given with both neighbours: about two
/// to the power of -27, 7/16, 11/16, 1, 19/16, 39/16 and two to the power of 66.
const ATAN_TURNS: [f64; 7] = [
    1.0 / 134_217_728.0,
    0.4375,
    0.6875,
    1.0,
    1.1875,
    2.4375,
    8_589_934_592.0 * 8_589_934_592.0,
];

/// Whole exponents of two, each given to the exponential with both neighbours, and its power to
/// the logarithm with both neighbours.
const WHOLE_POWERS: [i32; 31] = [
    -1074, -1073, -1050, -1023, -1022, -1021, -1000, -700, -333, -100, -54, -53, -31, -10, -3, -2,
    -1, 1, 2, 3, 10, 31, 52, 53, 54, 100, 333, 700, 1000, 1022, 1023,
];
/// Further arguments of the base-2 exponential: the zeros, the ends of its range with their
/// neighbours, arguments so small that it is one, and quotients.
const EXP2_ARGUMENTS: [f64; 21] = [
    0.0,
    -0.0,
    1024.0_f64.next_down(),
    1024.0,
    (-1075.0_f64).next_down(),
    -1075.0,
    (-1075.0_f64).next_up(),
    -1074.5,
    -1022.5,
    1.0 / 18_014_398_509_481_984.0,
    -1.0 / 18_014_398_509_481_984.0,
    1e-300,
    -1e-300,
    26.0 / 11.0,
    -26.0 / 11.0,
    13.0,
    -13.0,
    0.5,
    -0.5,
    1.0 / 512.0,
    -3.0 / 256.0,
];
/// The first argument of the exponential's grid, the step and how many there are.
const EXP2_FIRST: f64 = -1074.3;
const EXP2_STEP: f64 = 26.9;
const EXP2_COUNT: u32 = 79;
/// Further arguments of the base-2 logarithm: whole numbers and quotients, one with its
/// neighbours, the format's ends and where the argument's reduction turns.
const LOG2_ARGUMENTS: [f64; 19] = [
    LEAST,
    3.0 * LEAST,
    GREATEST_SUBNORMAL,
    f64::MAX,
    1.0_f64.next_down().next_down(),
    1.0_f64.next_down(),
    1.0,
    1.0_f64.next_up(),
    1.0_f64.next_up().next_up(),
    0.999,
    1.001,
    26.0 / 11.0,
    11.0 / 26.0,
    3.0,
    5.0,
    10.0,
    13.0,
    std::f64::consts::SQRT_2,
    std::f64::consts::FRAC_1_SQRT_2,
];

/// Whole numbers whose squares are given to the square root with both neighbours; the last is the
/// greatest whose square stays below two to the power of 53.
const SQUARED: [f64; 16] = [
    1.0,
    2.0,
    3.0,
    5.0,
    7.0,
    10.0,
    11.0,
    13.0,
    99.0,
    101.0,
    1023.0,
    4097.0,
    65_535.0,
    1_000_003.0,
    67_108_863.0,
    94_906_265.0,
];
/// Powers of two that bring those squares towards the format's ends.
const SQUARE_SCALES: [i32; 3] = [0, -1040, 960];
/// The square root's arguments at the format's edges.
const SQRT_EDGES: [f64; 9] = [
    0.0,
    -0.0,
    LEAST,
    2.0 * LEAST,
    3.0 * LEAST,
    GREATEST_SUBNORMAL,
    f64::MIN_POSITIVE,
    f64::MIN_POSITIVE.next_up(),
    f64::MAX,
];

/// The base and the whole exponents of the powers of ten: every fifth, and further ones
/// from -30 to -11 and near the ends of the range.
const TEN: f64 = 10.0;
const TEN_FIRST: i32 = -330;
const TEN_LAST: i32 = 310;
const TEN_STRIDE: usize = 5;
const TEN_FURTHER: [i32; 27] = [
    -324, -323, -321, -319, -309, -308, -307, -29, -28, -27, -26, -24, -23, -22, -21, -19, -18,
    -17, -16, -14, -13, -12, -11, 306, 307, 308, 309,
];
/// The first exponent that is no whole number, the step down to the least and how many there are;
/// then the same upwards, and those on both sides of the overflow.
const TEN_DOWN: (f64, f64, u32) = (-13.15, -3.3, 96);
const TEN_UP: (f64, f64, u32) = (-12.65, 7.7, 42);
const TEN_OVERFLOW: [f64; 5] = [305.5, 307.9, 308.2, 308.25, 308.3];

/// Bases that are squared and cubed: from the least number to where both powers overflow, with
/// bases on both sides of where each falls to zero and overflows, and the cube becomes subnormal.
const SQUARED_AND_CUBED: [f64; 27] = [
    LEAST, 1e-310, 1.1e-300, 1.7e-200, 1.3e-162, 2.3e-162, 1.5e-154, 1.3e-108, 1.7e-108, 2.8e-103,
    2.9e-103, 1.3e-50, 1.7e-9, 0.3, 0.7, 1.1, 1.9, 13.7, 123.4, 1.7e9, 1.3e50, 5.6e102, 5.7e102,
    1.3e154, 1.4e154, 1.7e200, 1.1e300,
];

/// Bases between 0 and 1 and the whole exponents they are raised to.
const FRACTIONS: [f64; 8] = [
    1e-3,
    1.0 / 3.0,
    0.5,
    0.9,
    0.99,
    0.9999,
    0.999_999_9,
    1.0_f64.next_down(),
];
const REPEATS: [f64; 11] = [
    1.0, 2.0, 3.0, 7.0, 30.0, 100.0, 999.0, 1024.0, 65_537.0, 123_456.0, 1e6,
];

/// Two is divided by these to give an exponent: whole numbers, then others.
const DIVISORS: [f64; 17] = [
    1.0, 2.0, 3.0, 5.0, 7.0, 10.0, 24.0, 100.0, 999.0, 12_345.0, 1e6, 1e-3, 0.013, 0.3, 2.5, 17.3,
    1234.56,
];
/// Bases raised to those exponents.
const DIVIDED_BASES: [f64; 6] = [1.1e-300, 0.05, 0.37, 0.95, 2.7, 1.3e10];

/// The exponents in steps of an eighth: how many eighths there are on either side of zero.
const EIGHTHS: i32 = 64;
/// The powers of ten nearest to the decades: the first, the step and how many there are. A decade
/// is raised to an exponent where their product stays below the last, just beyond the range.
const DECADE_POWERS: (f64, f64, u32) = (-300.0, 25.0, 25);
const BEYOND_THE_RANGE: f64 = 330.0;

/// Exponents so small that the power comes to one, with bases between 0 and 1.
const SMALL_EXPONENTS: [f64; 11] = [
    1e-300, 1e-200, 1e-100, 1e-50, 1e-20, 1e-17, 1e-16, 1e-15, 1e-11, 1e-8, 1e-5,
];
const SMALL_BASES: [f64; 6] = [1.1e-300, 1e-20, 0.01, 1.0 / 3.0, 0.9, 1.0_f64.next_down()];
/// Exponents so great that only bases next to one keep the power in the range.
const GREAT_EXPONENTS: [f64; 6] = [1e5, 3e7, 1.7e9, 1e11, 1.3e13, 1e15];
const BASES_NEXT_TO_ONE: [f64; 8] = [
    1.0_f64.next_down(),
    1.0_f64.next_up(),
    1.0 - 1e-13,
    1.0 + 1e-13,
    1.0 - 1e-10,
    1.0 + 1e-10,
    1.0 - 1e-6,
    1.0 + 1e-6,
];

/// The logarithms of odds: the first, the step and how many there are.
const ODDS_FIRST: f64 = -745.2;
const ODDS_STEP: f64 = 12.1;
const ODDS_COUNT: u32 = 121;
/// Logarithms of odds at the ends of the exponential's range that the other tables lack.
const ODDS_NEW_ENDS: [f64; 3] = [709.7, 709.8, -745.0];
/// Those whose exponential another table holds: both sides of the last finite, the last normal
/// and the last positive result.
const ODDS_HELD_ENDS: [f64; 6] = [
    709.782712893384,
    709.7827128933841,
    -708.3964185322641,
    -708.3964185322642,
    -745.1332191019411,
    -745.1332191019412,
];
/// Magnitudes of logarithms of odds about zero, where the odds are next to one, and where one less
/// or more no longer changes them.
const ODDS_MIDDLE: [f64; 14] = [
    1e-300, 1e-17, 1.7e-16, 2.3e-16, 1e-15, 1e-11, 1e-8, 1e-5, 1e-3, 0.1, 0.69, 0.7, 36.7, 37.5,
];

/// Magnitudes next to zero given to `expm1`, times one and more.
const NEXT_TO_ZERO: [f64; 18] = [
    1e-300, 1e-280, 1e-250, 1e-200, 1e-150, 1e-100, 1e-50, 1e-30, 1e-20, 1e-17, 1e-16, 1e-14,
    1e-12, 1e-9, 1e-7, 1e-5, 1e-3, 1e-1,
];

/// A function of the library that takes one argument.
type OfOneArgument = fn(f64) -> f64;

/// Every result, a line a result: the function's name, its arguments and its value, parted by
/// tabs, each number in seventeen significant digits. No argument is one whose result is not a
/// number.
#[must_use]
pub fn table() -> String {
    let mut text = String::new();
    for [x, y, z] in fused_arguments() {
        push_line(&mut text, "fma", &[x, y, z, libm::fma(x, y, z)]);
    }
    let of_one_argument: [(&str, OfOneArgument, Vec<f64>); 4] = [
        ("atan", libm::atan, atan_arguments()),
        ("exp2", libm::exp2, exp2_arguments()),
        ("log2", libm::log2, log2_arguments()),
        ("library-sqrt", libm::sqrt, sqrt_arguments()),
    ];
    for (name, function, arguments) in of_one_argument {
        for argument in arguments {
            push_line(&mut text, name, &[argument, function(argument)]);
        }
    }
    for [base, exponent] in power_arguments() {
        let value = libm::pow(base, exponent);
        push_line(&mut text, "pow", &[base, exponent, value]);
    }
    push_odds(&mut text);
    text
}

/// Adds a line: the name, then the numbers.
fn push_line(text: &mut String, name: &str, numbers: &[f64]) {
    text.push_str(name);
    for number in numbers {
        text.push_str(&format!("\t{number:.16e}"));
    }
    text.push('\n');
}

/// Each number with its negative after it.
fn signed(numbers: &[f64]) -> impl Iterator<Item = f64> {
    numbers.iter().flat_map(|&x| [x, -x])
}

/// The number between its neighbours.
fn with_neighbours(number: f64) -> [f64; 3] {
    [number.next_down(), number, number.next_up()]
}

/// Numbers a fixed step apart: the first, the step and how many there are.
fn stepped((first, step, count): (f64, f64, u32)) -> impl Iterator<Item = f64> {
    (0..count).map(move |index| first + step * f64::from(index))
}

/// Each size times one and one to six sevenths in turn, which fills all bits of the number.
fn filled(sizes: &[f64]) -> impl Iterator<Item = f64> {
    let sevenths = [8.0, 9.0, 10.0, 11.0, 12.0, 13.0];
    sizes
        .iter()
        .zip(sevenths.into_iter().cycle())
        .map(|(size, seventh)| size * (seventh / 7.0))
}

/// The factors and the summand of every fused multiply-add, hidden from the compiler.
fn fused_arguments() -> Vec<[f64; 3]> {
    let mut all = Vec::new();
    // The rounded product or a neighbour taken away: what is left is a few last places, among them
    // subnormal numbers and, of a product finer than the format, a zero of either sign.
    for (row, x) in filled(&LEFT_SIZES).enumerate() {
        for (column, y) in filled(&RIGHT_SIZES).enumerate() {
            let x = if row % 2 == 0 { x } else { -x };
            let y = if (row + column) % 3 == 0 { -y } else { y };
            all.extend(with_neighbours(-(x * y)).map(|z| [x, y, z]));
        }
    }
    // The exact product taken away, which leaves the zero above.
    for [x, y] in EXACT_FACTORS {
        all.extend([x, -x].map(|x| [x, y, -(x * y)]));
    }
    // One of the three is zero, then two of them.
    for zero in [0.0, -0.0] {
        for x in [1.1, -1.1] {
            for z in [1e-300, -2.3, 0.0, -0.0] {
                all.extend([[zero, x, z], [x, zero, z]]);
            }
            all.extend([
                [x, 1.3, zero],
                [x, 1e-300, zero],
                [x * 1e-300, 1e-300, zero],
            ]);
        }
    }
    for [a, b] in SHORTFALLS {
        let [x, y] = [a, b].map(|shortfall| 134_217_728.0 - shortfall);
        for tip in TIPS {
            all.extend([[x, y, tip], [-x, y, tip]]);
        }
    }
    for [x, y, z] in EXTREMES {
        all.extend([[x, y, z], [-x, y, -z]]);
    }
    black_box(all)
}

/// The arguments in their order, each once.
fn distinct<const N: usize>(mut all: Vec<[f64; N]>) -> Vec<[f64; N]> {
    let mut seen = BTreeSet::new();
    all.retain(|arguments| seen.insert(arguments.map(f64::to_bits)));
    all
}

/// The arguments of a function that takes one, each once, hidden from the compiler.
fn hidden(all: &[f64]) -> Vec<f64> {
    let single = distinct(all.iter().map(|&x| [x]).collect());
    black_box(single.into_iter().flatten().collect())
}

/// The arguments of the arctangent, each with both signs.
fn atan_arguments() -> Vec<f64> {
    let mut sizes = ATAN_EDGES.to_vec();
    sizes.extend(ATAN_TURNS.into_iter().flat_map(with_neighbours));
    sizes.extend(filled(&DECADES));
    sizes.extend(magnitudes());
    let all: Vec<f64> = signed(&sizes).collect();
    hidden(&all)
}

/// The arguments of the base-2 exponential.
fn exp2_arguments() -> Vec<f64> {
    let mut all = EXP2_ARGUMENTS.to_vec();
    for power in WHOLE_POWERS {
        all.extend(with_neighbours(f64::from(power)));
    }
    all.extend(stepped((EXP2_FIRST, EXP2_STEP, EXP2_COUNT)));
    hidden(&all)
}

/// The arguments of the base-2 logarithm, all above zero.
fn log2_arguments() -> Vec<f64> {
    let mut all = LOG2_ARGUMENTS.to_vec();
    for power in WHOLE_POWERS {
        let exact = libm::ldexp(1.0, power);
        // Below the least number stands zero, of which there is no logarithm.
        all.extend(with_neighbours(exact).into_iter().filter(|&x| x > 0.0));
    }
    all.extend(filled(&DECADES));
    hidden(&all)
}

/// The arguments of the library's square root, none below zero.
fn sqrt_arguments() -> Vec<f64> {
    let mut all = SQRT_EDGES.to_vec();
    for scale in SQUARE_SCALES {
        for whole in SQUARED {
            all.extend(with_neighbours(libm::ldexp(whole * whole, scale)));
        }
    }
    all.extend(filled(&DECADES));
    all.extend(filled(&magnitudes()).step_by(2));
    hidden(&all)
}

/// Every pair of a base and an exponent.
fn crossed(bases: &[f64], exponents: &[f64]) -> Vec<[f64; 2]> {
    bases
        .iter()
        .flat_map(|&base| exponents.iter().map(move |&exponent| [base, exponent]))
        .collect()
}

/// The bases and the exponents of the powers, hidden from the compiler.
fn power_arguments() -> Vec<[f64; 2]> {
    let mut tens: Vec<f64> = (TEN_FIRST..=TEN_LAST)
        .step_by(TEN_STRIDE)
        .chain(TEN_FURTHER)
        .map(f64::from)
        .collect();
    tens.extend(stepped(TEN_DOWN));
    tens.extend(stepped(TEN_UP));
    tens.extend(TEN_OVERFLOW);
    let mut all = crossed(&[TEN], &tens);
    let bases: Vec<f64> = signed(&SQUARED_AND_CUBED).collect();
    all.extend(crossed(&bases, &[2.0, 3.0]));
    all.extend(crossed(&FRACTIONS, &REPEATS));
    all.extend(crossed(&DIVIDED_BASES, &DIVISORS.map(|n| 2.0 / n)));
    all.extend(eighths());
    all.extend(crossed(&SMALL_BASES, &SMALL_EXPONENTS));
    all.extend(crossed(&BASES_NEXT_TO_ONE, &GREAT_EXPONENTS));
    black_box(distinct(all))
}

/// The exponents from -8 to 8 in steps of an eighth, and the neighbours of the whole ones, each
/// with two bases, taken in turn from the decades whose power stays near the range.
fn eighths() -> Vec<[f64; 2]> {
    let mut exponents: Vec<f64> = (-EIGHTHS..=EIGHTHS)
        .map(|count| f64::from(count) / 8.0)
        .collect();
    for whole in -EIGHTHS / 8..=EIGHTHS / 8 {
        let whole = f64::from(whole);
        exponents.extend([whole.next_down(), whole.next_up()]);
    }
    let bases: Vec<(f64, f64)> = filled(&DECADES).zip(stepped(DECADE_POWERS)).collect();
    let mut all = Vec::new();
    for (index, exponent) in exponents.into_iter().enumerate() {
        let near: Vec<f64> = bases
            .iter()
            .filter(|(_, power)| (power * exponent).abs() < BEYOND_THE_RANGE)
            .map(|&(base, _)| base)
            .collect();
        let half = near.len().div_ceil(2);
        let taken = near.iter().cycle().skip(index).step_by(half).take(2);
        all.extend(taken.map(|&base| [base, exponent]));
    }
    all
}

/// Adds the lines of the functions of a logarithm of odds: the odds, the logarithms of one more and
/// of one less than them, and the odds less one. The two compositions show the same bits and not
/// accuracy where the logarithm of odds is near zero, since the odds are rounded next to one, and
/// where it is beyond the overflow of the exponential.
fn push_odds(text: &mut String) {
    let mut new: Vec<f64> = stepped((ODDS_FIRST, ODDS_STEP, ODDS_COUNT)).collect();
    new.extend(ODDS_NEW_ENDS);
    new.extend(signed(&ODDS_MIDDLE));
    let new = black_box(new);
    for &t in &new {
        push_line(text, "exp", &[t, libm::exp(t)]);
    }
    let all: Vec<f64> = new.into_iter().chain(black_box(ODDS_HELD_ENDS)).collect();
    for &t in &all {
        push_line(text, "log1p-exp", &[t, libm::log1p(libm::exp(t))]);
    }
    for &t in &all {
        let odds = libm::exp(t);
        if odds < 1.0 {
            push_line(text, "log1p-minus-exp", &[t, libm::log1p(-odds)]);
        }
    }
    let sizes: Vec<f64> = filled(&NEXT_TO_ZERO).collect();
    let mut arguments: Vec<f64> = signed(&NEXT_TO_ZERO).chain(signed(&sizes)).collect();
    arguments.push(ODDS_FIRST);
    let grid = stepped((ODDS_FIRST, ODDS_STEP, ODDS_COUNT));
    arguments.extend(grid.filter(|&t| t > 0.0));
    arguments.extend(ODDS_NEW_ENDS);
    arguments.extend(ODDS_HELD_ENDS.into_iter().filter(|&t| t < 0.0));
    for t in black_box(arguments) {
        push_line(text, "expm1", &[t, libm::expm1(t)]);
    }
}

#[cfg(test)]
mod tests {
    use std::cmp::Ordering;

    use super::{OfOneArgument, fused_arguments, sqrt_arguments};

    /// The bits a cell of a long whole number holds, and how many cells there are.
    const CELL_BITS: usize = 32;
    const CELLS: usize = 140;
    /// The power of two of the first cell, below that of every product of two numbers.
    const LOWEST_POWER: i32 = -2200;

    /// A number as a whole number and the power of two it is multiplied by; infinity as the power
    /// of two that follows the greatest number.
    fn decoded(value: f64) -> (i128, i32) {
        let bits = value.to_bits();
        let field = (bits >> 52) & 0x7ff;
        let hidden = if field == 0 { 0 } else { 1 << 52 };
        let whole = i128::from((bits & ((1 << 52) - 1)) | hidden);
        let power = i32::try_from(field.max(1)).expect("the field holds eleven bits") - 1075;
        let signed = if value.is_sign_negative() {
            -whole
        } else {
            whole
        };
        (signed, power)
    }

    /// How the exact sum of whole numbers, each times a power of two, compares with zero.
    fn compared_with_zero(terms: &[(i128, i32)]) -> Ordering {
        let base = 1_i64 << CELL_BITS;
        let mut cells = [0_i64; CELLS];
        for &(whole, power) in terms {
            let place = usize::try_from(power - LOWEST_POWER).expect("no power is lower");
            let mut rest = whole.unsigned_abs();
            let shift = place % CELL_BITS;
            for cell in place / CELL_BITS.. {
                if rest == 0 {
                    break;
                }
                let digit = i64::try_from(rest % (1 << CELL_BITS)).expect("a digit fits") << shift;
                let digit = if whole < 0 { -digit } else { digit };
                cells[cell] += digit % base;
                cells[cell + 1] += digit / base;
                rest >>= CELL_BITS;
            }
        }
        let mut carry = 0;
        let mut any = false;
        for cell in cells {
            let sum = cell + carry;
            any |= sum.rem_euclid(base) != 0;
            carry = sum.div_euclid(base);
        }
        match (carry < 0, any) {
            (true, _) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => Ordering::Equal,
        }
    }

    /// Whether twice the exact `x * y + z` lies between the sums of the value with each of its
    /// neighbours, on a bound only where the value's last bit is zero, and a zero has its sign.
    /// An infinite value is judged as two to the power of 1024 with a bound above it, so a rightly
    /// infinite one is refused where the exact value is far beyond; no tabulated one is.
    fn is_correctly_rounded([x, y, z]: [f64; 3], value: f64) -> bool {
        let ((x_whole, x_power), (y_whole, y_power)) = (decoded(x), decoded(y));
        let product = (2 * x_whole * y_whole, x_power + y_power);
        let (z_whole, z_power) = decoded(z);
        let exact = [product, (2 * z_whole, z_power)];
        let less = |a: f64, b: f64| {
            let [(a, a_power), (b, b_power)] = [a, b].map(decoded);
            let [first, second] = exact;
            compared_with_zero(&[first, second, (-a, a_power), (-b, b_power)])
        };
        let even = value.to_bits().is_multiple_of(2);
        let above = less(value, value.next_down());
        let below = less(value, value.next_up());
        let is_near = (above == Ordering::Greater || (even && above == Ordering::Equal))
            && (below == Ordering::Less || (even && below == Ordering::Equal));
        let negative = match compared_with_zero(&exact) {
            Ordering::Less => true,
            Ordering::Greater => false,
            Ordering::Equal => x.is_sign_negative() != y.is_sign_negative() && z.is_sign_negative(),
        };
        is_near && value.is_sign_negative() == negative
    }

    #[test]
    fn a_fused_multiply_add_is_the_exact_value_correctly_rounded() {
        for [x, y, z] in fused_arguments() {
            let value = libm::fma(x, y, z);

            assert!(
                is_correctly_rounded([x, y, z], value),
                "{x:e} * {y:e} + {z:e} gives {value:e}"
            );
        }
    }

    #[test]
    fn a_neighbour_of_a_correctly_rounded_value_is_told_from_it() {
        let cases: [(&str, [f64; 3], OfOneArgument); 4] = [
            ("the next number up", [1.1, 1.3, 1e-20], f64::next_up),
            ("the next number down", [1.1, 1.3, 1e-20], f64::next_down),
            ("the zero of the other sign", [1.5, 2.0, -3.0], |x| -x),
            (
                "the odd one of a tie",
                [134_217_727.0, 134_217_727.0, 0.0],
                f64::next_up,
            ),
        ];

        for (name, arguments, other) in cases {
            let [x, y, z] = arguments;
            let told = !is_correctly_rounded(arguments, other(libm::fma(x, y, z)));

            assert!(told, "{name}");
        }
    }

    #[test]
    fn the_square_root_of_the_library_is_the_one_of_the_language() {
        for argument in sqrt_arguments() {
            let value = libm::sqrt(argument);

            assert_eq!(value.to_bits(), argument.sqrt().to_bits(), "{argument:e}");
        }
    }
}
