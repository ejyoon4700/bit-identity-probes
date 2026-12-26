//! Expressions, sums and conversions: shapes in which a compiler could fuse a product and a sum,
//! the ways to more accuracy that rest on the exact rounding of every operation, loops that
//! divide and take square roots, decimal text and the conversions between number types.

mod factors;
mod pairs;
mod ranges;

use std::array;
// Without it the release build computes a constant argument's result while compiling.
use std::hint::black_box;
use std::num::ParseFloatError;
use std::ops::{Add, Mul, Neg, RangeInclusive, Sub};

use crate::grid::magnitudes;

/// The odd whole number nearest to two to the power of 64 over the golden ratio: its multiples
/// spread evenly over the 64-bit words.
const GOLDEN: u64 = 0x9e37_79b9_7f4a_7c15;
/// The sign bit of a number.
const SIGN: u64 = 1 << 63;
/// The bits of a number's fraction, and how many they are.
const FRACTION: u64 = (1 << FRACTION_BITS) - 1;
const FRACTION_BITS: u32 = 52;
/// The bits of a number's exponent, moved to the lowest place.
const EXPONENT: u64 = 0x7ff;
/// The exponent's bits of the numbers from 1 up to 2.
const EXPONENT_OF_ONE: u64 = 1023;

/// The denominator of the arcsine's grid.
const ASIN_PARTS: f64 = 50_000.0;
/// The arcsine's grid: one numerator in each hundredth of the interval, where there is one whose
/// result a fused multiply-add changes, else one whose result a wider intermediate changes, else
/// the middle one.
const ASIN_POINTS: [u16; 100] = [
    250, 750, 1250, 1750, 2250, 2750, 3250, 3750, 4250, 4750, 5250, 5707, 6329, 6599, 7253, 7574,
    8054, 8877, 9290, 9688, 10223, 10567, 11349, 11575, 12168, 12626, 13061, 13908, 14246, 14887,
    15086, 15563, 16051, 16522, 17065, 17674, 18053, 18536, 19002, 19671, 20073, 20523, 21020,
    21559, 22003, 22518, 23021, 23522, 24023, 24544, 25003, 25509, 26020, 26507, 27031, 27510,
    28087, 28598, 29011, 29521, 30021, 30541, 31007, 31547, 32024, 32504, 33019, 33514, 34013,
    34522, 35010, 35513, 36003, 36523, 37031, 37626, 38140, 38513, 39008, 39541, 40017, 40560,
    41211, 41541, 42012, 42644, 43305, 43508, 44174, 44507, 45038, 45704, 46005, 46510, 47012,
    47502, 48015, 48507, 49020, 49506,
];

/// An expression of four numbers, some of which it may leave out.
type Shape = fn([f64; 4]) -> f64;
/// A number held as the sum of two that do not overlap, the greater first.
type Double = (f64, f64);
/// An operation on two numbers so held.
type Operation = fn(Double, Double) -> Double;
/// The steps of an iteration for one argument.
type Iteration = fn(f64) -> [f64; NEWTON_STEPS];

/// How many quadruples of the rule's numbers each shape is given.
const QUADRUPLES: usize = 40;
/// The shapes, each with the quadruples it is given, by their number: those whose result a fused
/// multiply-add of the first product changes, and for the product of sums, which has none, a wider
/// intermediate.
const SHAPES: [(&str, Shape, [u16; QUADRUPLES]); 9] = [
    (
        "a*b+c*d",
        |[a, b, c, d]| a * b + c * d,
        [
            3, 4, 7, 8, 10, 11, 12, 17, 19, 20, 22, 24, 32, 34, 41, 49, 50, 58, 63, 66, 71, 75, 79,
            81, 99, 100, 107, 110, 112, 120, 123, 124, 139, 140, 142, 143, 145, 147, 148, 154,
        ],
    ),
    (
        "a*b-c*d",
        |[a, b, c, d]| a * b - c * d,
        [
            1, 3, 8, 10, 11, 16, 25, 27, 32, 37, 38, 43, 44, 46, 47, 50, 51, 56, 60, 64, 65, 67,
            69, 70, 72, 74, 79, 80, 84, 85, 86, 87, 88, 102, 105, 110, 112, 114, 121, 136,
        ],
    ),
    (
        "a*b-c",
        |[a, b, c, _]| a * b - c,
        [
            3, 4, 9, 10, 11, 12, 15, 19, 20, 21, 26, 27, 30, 31, 34, 35, 37, 38, 41, 43, 45, 46,
            49, 50, 52, 60, 65, 67, 70, 71, 80, 84, 89, 94, 108, 110, 114, 117, 119, 120,
        ],
    ),
    (
        "c-a*b",
        |[a, b, c, _]| c - a * b,
        [
            3, 4, 9, 10, 11, 12, 15, 19, 20, 21, 26, 27, 30, 31, 34, 35, 37, 38, 41, 43, 45, 46,
            49, 50, 52, 60, 65, 67, 70, 71, 80, 84, 89, 94, 108, 110, 114, 117, 119, 120,
        ],
    ),
    (
        "a*a+b*b",
        |[a, b, _, _]| a * a + b * b,
        [
            1, 6, 16, 19, 33, 35, 37, 39, 42, 45, 53, 59, 62, 74, 76, 82, 83, 84, 89, 98, 125, 128,
            133, 140, 142, 146, 147, 148, 162, 177, 183, 195, 197, 201, 203, 206, 212, 215, 218,
            221,
        ],
    ),
    (
        "a*a-b*b",
        |[a, b, _, _]| a * a - b * b,
        [
            1, 5, 6, 9, 12, 16, 19, 20, 27, 29, 30, 34, 38, 39, 46, 49, 50, 52, 58, 69, 74, 75, 76,
            78, 79, 81, 87, 88, 89, 98, 99, 100, 105, 110, 114, 122, 125, 131, 132, 134,
        ],
    ),
    (
        "(a+b)*(c+d)*(a+d)",
        |[a, b, c, d]| (a + b) * (c + d) * (a + d),
        [
            1, 2, 4, 6, 7, 8, 11, 12, 13, 16, 20, 21, 22, 23, 26, 31, 33, 39, 40, 43, 45, 47, 48,
            51, 52, 55, 56, 57, 58, 61, 64, 66, 67, 68, 74, 75, 78, 81, 84, 86,
        ],
    ),
    (
        "a*b+b*c+c*d",
        |[a, b, c, d]| a * b + b * c + c * d,
        [
            1, 2, 10, 11, 14, 16, 17, 19, 20, 22, 26, 28, 29, 31, 33, 34, 36, 38, 39, 42, 43, 46,
            49, 50, 52, 55, 57, 58, 63, 65, 66, 67, 68, 70, 79, 80, 87, 91, 92, 93,
        ],
    ),
    (
        "horner",
        |[a, _, _, _]| polynomial(a),
        [
            1, 2, 4, 5, 8, 9, 11, 12, 13, 18, 23, 24, 25, 26, 30, 31, 33, 35, 37, 40, 43, 44, 50,
            52, 53, 54, 58, 60, 61, 63, 64, 66, 69, 70, 71, 73, 74, 75, 79, 80,
        ],
    ),
];
/// The coefficients the polynomial subtracts, the highest power first.
const COEFFICIENTS: [f64; 6] = [0.1, 0.7, 1.3, 1.9, 2.3, 3.1];

/// By how many places the grid's copy is shifted for the dot product, and the grid itself for the
/// norm: twenty shifts each whose result a fused multiply-add changes.
const DOT_SHIFTS: [usize; 20] = [
    10, 14, 18, 29, 34, 35, 38, 41, 42, 43, 47, 48, 50, 53, 55, 60, 69, 70, 72, 76,
];
const NORM_SHIFTS: [usize; 20] = [
    17, 21, 23, 25, 27, 29, 31, 33, 79, 84, 86, 88, 90, 92, 94, 96, 98, 100, 102, 104,
];

/// Two to the power of 27, and one: it splits 53 bits into two halves.
const SPLITTER: f64 = 134_217_729.0;

/// At most so many numbers are summed in order by the sum by halves.
const LEAF: usize = 128;
/// How many readings there are, the first and the step from one to the next.
const READINGS: u32 = 100_000;
const FIRST_READING: f64 = 273_158.61;
const READING_STEP: f64 = 0.1;

/// The steps of each Newton iteration, and where each begins.
const NEWTON_STEPS: usize = 20;
const ROOT_START: f64 = 1e4;
const RECIPROCAL_START: f64 = 1e-5;
/// The steps of the continued fraction after its first.
const FRACTION_STEPS: u32 = 12;
/// The matrix that is reduced, by columns.
const MATRIX: [[f64; 6]; 3] = [
    [1.1, -0.7, 2.3, 0.9, -1.3, 0.4],
    [0.3, 1.9, -0.6, 1.7, 0.8, -2.1],
    [-1.2, 0.5, 1.4, -0.2, 2.6, 0.7],
];

/// Numbers whose halfway point to the next one is parsed: the format's edges and neighbours of
/// powers of two and of ten.
const BELOW_HALFWAY: [f64; 9] = [
    0.0,
    f64::MIN_POSITIVE.next_down(),
    f64::MIN_POSITIVE,
    1.0_f64.next_down(),
    1.0,
    TWO_TO_53,
    1e22,
    1e23,
    f64::MAX,
];
/// Decimal strings beside those a rule gives: a signed zero, numbers beyond both ends of the
/// range, neighbours of its ends in few digits, and more digits than a number holds.
const TEXTS: [&str; 15] = [
    "-0",
    "1e-400",
    "1e400",
    "2.4703282292062327e-324",
    "2.4703282292062328e-324",
    "2.2250738585072011e-308",
    "2.2250738585072014e-308",
    "1.7976931348623157e308",
    "1.7976931348623158e308",
    "1.7976931348623159e308",
    "0.1",
    "0.3",
    "9007199254740993",
    "123456789012345678901234567890",
    "3.14159265358979323846264338327950288419716939937510582097494459",
];

/// Two to the powers of 53, 63 and 64.
const TWO_TO_53: f64 = 9_007_199_254_740_992.0;
const TWO_TO_63: f64 = TWO_TO_53 * 1024.0;
const TWO_TO_64: f64 = TWO_TO_63 * 2.0;
/// Whole numbers next to those from which a number holds only every second, fourth and 2048th,
/// halfway cases among them, and the greatest.
const WHOLES: [u64; 24] = [
    0,
    1,
    (1 << 53) - 1,
    1 << 53,
    (1 << 53) + 1,
    (1 << 53) + 2,
    (1 << 53) + 3,
    (1 << 53) + 5,
    (1 << 54) - 1,
    (1 << 54) + 1,
    (1 << 54) + 2,
    (1 << 54) + 3,
    (1 << 54) + 6,
    (1 << 63) - 513,
    (1 << 63) - 512,
    (1 << 63) - 1,
    1 << 63,
    (1 << 63) + 1024,
    (1 << 63) + 1025,
    (1 << 63) + 3072,
    u64::MAX - 1024,
    u64::MAX - 1023,
    u64::MAX - 1,
    u64::MAX,
];
/// Magnitudes converted to whole numbers: at and beyond the ends of the ranges, and with a part
/// below one.
const TO_WHOLES: [f64; 19] = [
    0.0,
    f64::from_bits(1),
    0.5,
    1.0_f64.next_down(),
    1.0,
    1.5,
    2.9,
    TWO_TO_53.next_down(),
    TWO_TO_53,
    TWO_TO_53.next_up(),
    TWO_TO_63.next_down(),
    TWO_TO_63,
    TWO_TO_63.next_up(),
    TWO_TO_64.next_down(),
    TWO_TO_64,
    TWO_TO_64.next_up(),
    1e300,
    f64::MAX,
    f64::INFINITY,
];
/// The words at the edges of the uniform numbers, which leave out a word's lowest eleven bits.
const WORDS: [u64; 10] = [
    0,
    1,
    (1 << 11) - 1,
    1 << 11,
    (1 << 63) - 1,
    1 << 63,
    (1 << 63) + (1 << 11),
    u64::MAX - (1 << 11),
    u64::MAX - (1 << 11) + 1,
    u64::MAX,
];
/// The step between two uniform numbers, two to the power of minus 53.
const UNIFORM_STEP: f64 = 1.0 / TWO_TO_53;

/// Every result, a line a result: its name, its arguments and its value or values, parted by
/// tabs, each floating-point number in seventeen significant digits, the shortest forms aside.
///
/// # Errors
///
/// A decimal string that is read as no number.
pub fn table() -> Result<String, ParseFloatError> {
    let mut text = String::new();
    push_arcsines(&mut text);
    ranges::push_ranges(&mut text);
    push_shapes(&mut text);
    push_transformations(&mut text);
    push_sums(&mut text);
    push_doubles(&mut text);
    pairs::push_pairs(&mut text);
    factors::push_factors(&mut text);
    push_loops(&mut text);
    push_decimals(&mut text)?;
    push_conversions(&mut text);
    Ok(text)
}

/// Adds a line: the name, then the numbers.
fn push_line(text: &mut String, name: &str, numbers: &[f64]) {
    text.push_str(name);
    for number in numbers {
        text.push_str(&format!("\t{number:.16e}"));
    }
    text.push('\n');
}

/// The word a rule gives for a whole number: a multiple, its upper half folded onto its lower
/// one, multiplied again.
fn word(index: u64) -> u64 {
    let multiple = index.wrapping_mul(GOLDEN);
    (multiple ^ (multiple >> 32)).wrapping_mul(GOLDEN)
}

/// The number a rule gives for a whole number: the word's sign and fraction, and an exponent from
/// `-span` to `span`.
fn number(index: u64, span: u64) -> f64 {
    let bits = word(index);
    let exponent = EXPONENT_OF_ONE - span + ((bits >> FRACTION_BITS) & EXPONENT) % (2 * span + 1);
    f64::from_bits((bits & SIGN) | (exponent << FRACTION_BITS) | (bits & FRACTION))
}

/// The number a rule gives for a whole number, with a given exponent from -1022 to 1023: the word's
/// sign and fraction.
fn with_exponent(index: u64, exponent: i64) -> f64 {
    let bits = word(index);
    let field = EXPONENT_OF_ONE.saturating_add_signed(exponent);
    f64::from_bits((bits & SIGN) | (field << FRACTION_BITS) | (bits & FRACTION))
}

/// The rule's numbers for the whole numbers of a range, hidden from the compiler.
fn numbers(indices: RangeInclusive<u64>, span: u64) -> Vec<f64> {
    black_box(indices.map(|index| number(index, span)).collect())
}

/// The quadruple of the rule's numbers that stands at a place, counted from one.
fn quadruple(place: u64) -> [f64; 4] {
    black_box([3, 2, 1, 0].map(|before| number(4 * place - before, 2)))
}

/// A list's copy that begins `places` later and goes round to its beginning.
fn shifted(list: &[f64], places: usize) -> Vec<f64> {
    list.iter()
        .copied()
        .cycle()
        .skip(places)
        .take(list.len())
        .collect()
}

/// Adds the lines of the library's arcsine: the edges, then the grid, each with both signs.
fn push_arcsines(text: &mut String) {
    let mut arguments = vec![
        0.0,
        f64::from_bits(1),
        f64::MIN_POSITIVE.next_down(),
        f64::MIN_POSITIVE,
        0.5_f64.next_down().next_down(),
        0.5_f64.next_down(),
        0.5,
        0.5_f64.next_up(),
        0.5_f64.next_up().next_up(),
        1.0_f64.next_down().next_down(),
        1.0_f64.next_down(),
        1.0,
    ];
    arguments.extend(ASIN_POINTS.map(|point| f64::from(point) / ASIN_PARTS));
    for magnitude in black_box(arguments) {
        for argument in [magnitude, -magnitude] {
            push_line(text, "asin", &[argument, libm::asin(argument)]);
        }
    }
}

/// The polynomial at `x` by Horner's rule, with a subtraction at each step.
fn polynomial(x: f64) -> f64 {
    let mut value = 0.0;
    for coefficient in COEFFICIENTS {
        value = value * x - coefficient;
    }
    value
}

/// The dot product of two lists, in order.
fn dot(left: &[f64], right: &[f64]) -> f64 {
    let mut sum = 0.0;
    for (&a, &b) in left.iter().zip(right) {
        sum += a * b;
    }
    sum
}

/// Adds the lines of the shapes, the four numbers and the value, and of the dot product of the
/// grid with its shifted copies.
fn push_shapes(text: &mut String) {
    for (name, shape, places) in SHAPES {
        for place in places {
            let [a, b, c, d] = quadruple(u64::from(place));
            push_line(text, name, &[a, b, c, d, shape([a, b, c, d])]);
        }
    }
    let grid = black_box(magnitudes());
    for places in DOT_SHIFTS {
        let value = dot(&grid, &shifted(&grid, places));
        text.push_str(&format!("grid-dot\t{places}\t{value:.16e}\n"));
    }
}

/// What the error-free transformations act on: one number, or several one by one.
trait Number:
    Copy + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Neg<Output = Self>
{
    /// The value in every place.
    fn every(value: f64) -> Self;
}

impl Number for f64 {
    fn every(value: f64) -> Self {
        value
    }
}

/// The sum of two numbers and its rounding error, where no operation overflows: D. E. Knuth's six
/// operations.
fn two_sum<T: Number>(a: T, b: T) -> (T, T) {
    let sum = a + b;
    let b_part = sum - a;
    let a_part = sum - b_part;
    (sum, (a - a_part) + (b - b_part))
}

/// The sum of two numbers and its rounding error, where the first number is not the lesser in
/// magnitude and no operation overflows: T. J. Dekker's three operations.
fn quick_two_sum<T: Number>(a: T, b: T) -> (T, T) {
    let sum = a + b;
    (sum, b - (sum - a))
}

/// The two halves of a number, which add up to it where no operation overflows: G. W. Veltkamp's
/// splitting.
fn split<T: Number>(a: T) -> (T, T) {
    let scaled = T::every(SPLITTER) * a;
    let high = scaled - (scaled - a);
    (high, a - high)
}

/// The product of two numbers and its rounding error, where no operation overflows and the error is
/// no finer than the least subnormal number: Veltkamp's product, given in Dekker's paper, the error
/// summed from the products of the halves.
fn two_product<T: Number>(a: T, b: T) -> (T, T) {
    let product = a * b;
    let (a_high, a_low) = split(a);
    let (b_high, b_low) = split(b);
    let error = a_high * b_high - product + a_high * b_low + a_low * b_high + a_low * b_low;
    (product, error)
}

/// The pairs of numbers the error-free transformations are given.
fn pairs() -> Vec<[f64; 2]> {
    (1..=60)
        .map(|place| black_box([number(2 * place - 1, 10), number(2 * place, 10)]))
        .collect()
}

/// The pair with the greater magnitude first, as Dekker's sum asks.
fn ordered([a, b]: [f64; 2]) -> [f64; 2] {
    if a.abs() < b.abs() { [b, a] } else { [a, b] }
}

/// Adds the lines of the error-free transformations: the arguments, the result and its error, or
/// the number and its two halves.
fn push_transformations(text: &mut String) {
    let pairs = pairs();
    for &[a, b] in &pairs {
        let (sum, error) = two_sum(a, b);
        push_line(text, "two-sum", &[a, b, sum, error]);
    }
    for &pair in &pairs {
        let [a, b] = ordered(pair);
        let (sum, error) = quick_two_sum(a, b);
        push_line(text, "quick-two-sum", &[a, b, sum, error]);
    }
    for &[a, _] in &pairs {
        let (high, low) = split(a);
        push_line(text, "split", &[a, high, low]);
    }
    for &[a, b] in &pairs {
        let (product, error) = two_product(a, b);
        push_line(text, "two-product", &[a, b, product, error]);
    }
}

/// The sum in order.
fn sum_in_order(list: &[f64]) -> f64 {
    let mut sum = 0.0;
    for &x in list {
        sum += x;
    }
    sum
}

/// The sum over a fixed tree: a list of more than `LEAF` numbers is parted after half its length,
/// rounded down, and the sums of the two parts are added; a shorter one is summed in order.
fn sum_by_halves(list: &[f64]) -> f64 {
    if list.len() <= LEAF {
        return sum_in_order(list);
    }
    let (left, right) = list.split_at(list.len() / 2);
    sum_by_halves(left) + sum_by_halves(right)
}

/// W. Kahan's compensated sum.
fn sum_of_kahan(list: &[f64]) -> f64 {
    let mut sum = 0.0;
    let mut excess = 0.0;
    for &x in list {
        let corrected = x - excess;
        let next = sum + corrected;
        excess = (next - sum) - corrected;
        sum = next;
    }
    sum
}

/// A. Neumaier's compensated sum.
fn sum_of_neumaier(list: &[f64]) -> f64 {
    let mut sum: f64 = 0.0;
    let mut correction = 0.0;
    for &x in list {
        let next = sum + x;
        correction += if sum.abs() < x.abs() {
            (x - next) + sum
        } else {
            (sum - next) + x
        };
        sum = next;
    }
    sum + correction
}

/// The sum as if in twice the working precision, `Sum2` of T. Ogita, S. M. Rump and S. Oishi.
fn sum_in_twice_the_precision(list: &[f64]) -> f64 {
    let mut sum = 0.0;
    let mut correction = 0.0;
    for &x in list {
        let (next, error) = two_sum(sum, x);
        sum = next;
        correction += error;
    }
    sum + correction
}

/// The dot product as if in twice the working precision, `Dot2` of the same authors.
fn dot_in_twice_the_precision(left: &[f64], right: &[f64]) -> f64 {
    let mut sum = 0.0;
    let mut correction = 0.0;
    for (&a, &b) in left.iter().zip(right) {
        let (product, product_error) = two_product(a, b);
        let (next, sum_error) = two_sum(sum, product);
        sum = next;
        correction += sum_error + product_error;
    }
    sum + correction
}

/// Numbers of large and small magnitudes and both signs, 6,144 of them: large ones, small ones,
/// then the negatives of the large ones, so that what is left is the sum of the small.
fn mixed_list() -> Vec<f64> {
    let large = numbers(1..=2048, 30);
    let mut all = large.clone();
    all.extend(numbers(2049..=4096, 2));
    all.extend(large.iter().map(|x| -x));
    all
}

/// Numbers a fixed step apart, far from zero.
fn readings() -> Vec<f64> {
    let first = black_box(FIRST_READING);
    let step = black_box(READING_STEP);
    (0..READINGS)
        .map(|index| first + step * f64::from(index))
        .collect()
}

/// Adds the lines of the sums of two lists, each by every way, and of the dot products of each
/// list with its copy shifted by one place. Neumaier's sum and `Sum2` add up the same exact errors,
/// found by other operations, so their lines agree.
fn push_sums(text: &mut String) {
    for (name, list) in [("mixed", mixed_list()), ("readings", readings())] {
        let copy = shifted(&list, 1);
        for (way, value) in [
            ("sum-in-order", sum_in_order(&list)),
            ("sum-by-halves", sum_by_halves(&list)),
            ("sum-kahan", sum_of_kahan(&list)),
            ("sum-neumaier", sum_of_neumaier(&list)),
            ("sum2", sum_in_twice_the_precision(&list)),
            ("dot-in-order", dot(&list, &copy)),
            ("dot2", dot_in_twice_the_precision(&list, &copy)),
        ] {
            text.push_str(&format!("{way}\t{name}\t{value:.16e}\n"));
        }
    }
}

/// The last step of each operation below: a head and a tail brought to a pair that does not
/// overlap.
fn normalized(head: f64, tail: f64) -> Double {
    let sum = head + tail;
    (sum, head - sum + tail)
}

/// The sum of two pairs, with a branch on the greater head: Dekker's, as are the three operations
/// below.
fn double_sum((x, x_tail): Double, (y, y_tail): Double) -> Double {
    let head = x + y;
    let tail = if x.abs() > y.abs() {
        x - head + y + y_tail + x_tail
    } else {
        y - head + x + x_tail + y_tail
    };
    normalized(head, tail)
}

/// The product of two pairs.
fn double_product((x, x_tail): Double, (y, y_tail): Double) -> Double {
    let (head, error) = two_product(x, y);
    normalized(head, x * y_tail + x_tail * y + error)
}

/// The quotient of two pairs.
fn double_quotient((x, x_tail): Double, (y, y_tail): Double) -> Double {
    let head = x / y;
    let (product, error) = two_product(head, y);
    normalized(head, (x - product - error + x_tail - head * y_tail) / y)
}

/// The square root of a pair above zero.
fn double_root((x, x_tail): Double) -> Double {
    let head = x.sqrt();
    let (square, error) = two_product(head, head);
    normalized(head, (x - square - error + x_tail) * 0.5 / head)
}

/// Adds the lines of the arithmetic of pairs: the two halves of each argument and of the result.
fn push_doubles(text: &mut String) {
    let operands: Vec<[Double; 2]> = (1..=40)
        .map(|place| {
            let [a, b, c, d] = quadruple(place);
            [two_product(a, b), two_product(c, d)]
        })
        .collect();
    let operations: [(&str, Operation); 3] = [
        ("double-sum", double_sum),
        ("double-product", double_product),
        ("double-quotient", double_quotient),
    ];
    for (name, operation) in operations {
        for &[x, y] in &operands {
            let (head, tail) = operation(x, y);
            push_line(text, name, &[x.0, x.1, y.0, y.1, head, tail]);
        }
    }
    for &[(x, x_tail), _] in &operands {
        let positive = if x < 0.0 { (-x, -x_tail) } else { (x, x_tail) };
        let (head, tail) = double_root(positive);
        push_line(text, "double-root", &[positive.0, positive.1, head, tail]);
    }
}

/// The Euclidean norm, each number divided by the greatest so far so that no square overflows.
fn norm(list: &[f64]) -> f64 {
    let mut scale = 0.0;
    let mut squares = 1.0;
    for x in list {
        let magnitude = x.abs();
        if scale < magnitude {
            let ratio = scale / magnitude;
            squares = 1.0 + squares * ratio * ratio;
            scale = magnitude;
        } else {
            let ratio = magnitude / scale;
            squares += ratio * ratio;
        }
    }
    scale * squares.sqrt()
}

/// The steps of Newton's iteration for the square root of `a`.
fn root_steps(a: f64) -> [f64; NEWTON_STEPS] {
    let mut root = black_box(ROOT_START);
    array::from_fn(|_| {
        root = 0.5 * (root + a / root);
        root
    })
}

/// The steps of Newton's iteration for the reciprocal of `a`, which divides nothing.
fn reciprocal_steps(a: f64) -> [f64; NEWTON_STEPS] {
    let mut reciprocal = black_box(RECIPROCAL_START);
    array::from_fn(|_| {
        reciprocal *= 2.0 - a * reciprocal;
        reciprocal
    })
}

/// The numerator, the denominator and the value of J. H. Lambert's continued fraction of the
/// tangent, x / (1 - x^2 / (3 - x^2 / (5 - ...))), forward by the recurrence of J. Wallis.
fn tangent_fraction(x: f64) -> [f64; 3] {
    let square = x * x;
    let (mut last_numerator, mut numerator) = (0.0, x);
    let (mut last_denominator, mut denominator) = (1.0, 1.0);
    let mut odd = 1.0;
    for _ in 0..FRACTION_STEPS {
        odd += 2.0;
        (last_numerator, numerator) = (numerator, odd * numerator - square * last_numerator);
        (last_denominator, denominator) =
            (denominator, odd * denominator - square * last_denominator);
    }
    [numerator, denominator, numerator / denominator]
}

/// The Householder vector of a column, its first element one, and its factor; none for an empty
/// column. The column must not be zero below its first element.
fn reflector(column: &[f64]) -> Option<(Vec<f64>, f64)> {
    let (&head, below) = column.split_first()?;
    let sigma = dot(below, below);
    let length = (head * head + sigma).sqrt();
    let first = if head > 0.0 {
        -sigma / (head + length)
    } else {
        head - length
    };
    let square = first * first;
    let factor = 2.0 * square / (sigma + square);
    let mut vector = vec![1.0];
    vector.extend(below.iter().map(|x| x / first));
    Some((vector, factor))
}

/// The upper triangle, by rows, of a matrix given by its columns, after A. S. Householder's
/// reduction.
fn upper_triangle(matrix: &[[f64; 6]]) -> Vec<f64> {
    let mut columns: Vec<Vec<f64>> = matrix.iter().map(|column| column.to_vec()).collect();
    let mut triangle = Vec::new();
    while let Some((vector, factor)) = columns.first().and_then(|column| reflector(column)) {
        for column in &mut columns {
            let projection = factor * dot(&vector, column);
            for (x, v) in column.iter_mut().zip(&vector) {
                *x -= projection * v;
            }
            triangle.push(column.remove(0));
        }
        columns.remove(0);
    }
    triangle
}

/// Adds the lines of the loops: the norm of the grid begun at several places, the steps of each
/// Newton iteration after its argument, the continued fraction and the upper triangle.
fn push_loops(text: &mut String) {
    let grid = black_box(magnitudes());
    for places in NORM_SHIFTS {
        let value = norm(&shifted(&grid, places));
        text.push_str(&format!("grid-norm\t{places}\t{value:.16e}\n"));
    }
    let iterations: [(&str, Iteration); 2] = [
        ("newton-root", root_steps),
        ("newton-reciprocal", reciprocal_steps),
    ];
    for (name, steps) in iterations {
        for a in numbers(1..=20, 2) {
            let magnitude = a.abs();
            let mut line = vec![magnitude];
            line.extend(steps(magnitude));
            push_line(text, name, &line);
        }
    }
    for x in numbers(1..=40, 2) {
        let [numerator, denominator, value] = tangent_fraction(x);
        push_line(
            text,
            "tangent-fraction",
            &[x, numerator, denominator, value],
        );
    }
    for value in upper_triangle(&black_box(MATRIX)) {
        push_line(text, "householder", &[value]);
    }
}

/// Multiplies a whole number held as its decimal digits, the lowest first.
fn multiply(digits: &mut Vec<u8>, factor: u8) {
    let mut carry = 0;
    for digit in digits.iter_mut() {
        let product = *digit * factor + carry;
        *digit = product % 10;
        carry = product / 10;
    }
    if carry > 0 {
        digits.push(carry);
    }
}

/// Takes one from a whole number above one held as its decimal digits, the lowest first.
fn decrement(digits: &mut Vec<u8>) {
    for digit in digits.iter_mut() {
        if *digit > 0 {
            *digit -= 1;
            break;
        }
        *digit = 9;
    }
    if digits.last() == Some(&0) {
        digits.pop();
    }
}

/// Decimal digits, the lowest first, as text.
fn written(digits: &[u8]) -> String {
    digits
        .iter()
        .rev()
        .map(|&digit| char::from(b'0' + digit))
        .collect()
}

/// Three decimal strings for a number not below zero: just below the point halfway to the next
/// number, that point itself with all its digits, and just above it.
fn around_halfway(below: f64) -> [String; 3] {
    let bits = below.to_bits();
    let field = bits >> FRACTION_BITS;
    let hidden = if field == 0 { 0 } else { 1 << FRACTION_BITS };
    // The halfway point is this odd number, times two to the power of `raised`, less `lowered`.
    let odd = 2 * ((bits & FRACTION) | hidden) + 1;
    let power = field.max(1);
    let raised = power.saturating_sub(1076);
    let lowered = 1076_u64.saturating_sub(power);
    let mut digits: Vec<u8> = odd
        .to_string()
        .bytes()
        .rev()
        .map(|byte| byte - b'0')
        .collect();
    for _ in 0..raised {
        multiply(&mut digits, 2);
    }
    // A half is five tenths.
    for _ in 0..lowered {
        multiply(&mut digits, 5);
    }
    let on = written(&digits);
    decrement(&mut digits);
    let under = written(&digits);
    let place = lowered + 1;
    [
        format!("{under}9e-{place}"),
        format!("{on}e-{lowered}"),
        format!("{on}1e-{place}"),
    ]
}

/// Adds the lines of the decimal text: each string with the number it is read as, then each of
/// those numbers, once, with its shortest form.
fn push_decimals(text: &mut String) -> Result<(), ParseFloatError> {
    let mut strings: Vec<String> = TEXTS.map(String::from).to_vec();
    let mut below = black_box(BELOW_HALFWAY).to_vec();
    below.extend(numbers(1..=20, 100).iter().map(|x| x.abs()));
    strings.extend(below.into_iter().flat_map(around_halfway));
    strings.extend(magnitudes().iter().map(|x| format!("{x:.16e}")));
    let mut parsed = Vec::new();
    for string in black_box(strings) {
        let value: f64 = string.parse()?;
        text.push_str(&format!("parse\t{string}\t{value:.16e}\n"));
        if !parsed.contains(&value.to_bits()) {
            parsed.push(value.to_bits());
        }
    }
    for value in parsed.into_iter().map(f64::from_bits) {
        text.push_str(&format!("shortest\t{value:.16e}\t{value}\n"));
    }
    Ok(())
}

/// The number nearest to a whole number.
fn from_whole(whole: u64) -> f64 {
    #[expect(
        clippy::as_conversions,
        reason = "the rounding of this conversion is what is tabulated"
    )]
    let value = whole as f64;
    value
}

/// A number's whole part as a signed whole number, held at the ends of the range.
fn to_signed(value: f64) -> i64 {
    #[expect(
        clippy::as_conversions,
        reason = "what this conversion gives beyond the range is what is tabulated"
    )]
    let whole = value as i64;
    whole
}

/// A number's whole part as an unsigned whole number, held at the ends of the range.
fn to_unsigned(value: f64) -> u64 {
    #[expect(
        clippy::as_conversions,
        reason = "what this conversion gives beyond the range is what is tabulated"
    )]
    let whole = value as u64;
    whole
}

/// Adds the lines of the conversions: whole numbers to floating-point ones, those to signed and
/// unsigned whole numbers, and words to the uniform number and the one shifted by half a step, which
/// from a count of two to the power of 52 up rounds to the number itself or to the next, 1 among
/// them.
fn push_conversions(text: &mut String) {
    for whole in black_box(WHOLES) {
        let value = from_whole(whole);
        text.push_str(&format!("from-u64\t{whole}\t{value:.16e}\n"));
    }
    for magnitude in black_box(TO_WHOLES) {
        for value in [magnitude, -magnitude] {
            let signed = to_signed(value);
            let unsigned = to_unsigned(value);
            text.push_str(&format!("to-i64\t{value:.16e}\t{signed}\n"));
            text.push_str(&format!("to-u64\t{value:.16e}\t{unsigned}\n"));
        }
    }
    let mut words = WORDS.to_vec();
    words.extend((1..=100).map(word));
    for word in black_box(words) {
        let count = from_whole(word >> 11);
        let uniform = count * UNIFORM_STEP;
        let middle = (count + 0.5) * UNIFORM_STEP;
        text.push_str(&format!("uniform\t{word}\t{uniform:.16e}\t{middle:.16e}\n"));
    }
}

#[cfg(test)]
mod tests {
    use super::{
        EXPONENT, FRACTION, FRACTION_BITS, ordered, pairs, quick_two_sum, split, two_product,
        two_sum,
    };

    /// A finite number as a whole number and the power of two it is multiplied by, the greatest
    /// that leaves it whole.
    fn decoded(value: f64) -> (i128, i32) {
        let bits = value.to_bits();
        let field = (bits >> FRACTION_BITS) & EXPONENT;
        let hidden = if field == 0 { 0 } else { 1 << FRACTION_BITS };
        let whole = i128::from((bits & FRACTION) | hidden);
        let zeros = if whole == 0 {
            0
        } else {
            whole.trailing_zeros()
        };
        let power = i32::try_from(field.max(1)).expect("the field holds eleven bits") - 1075
            + i32::try_from(zeros).expect("there are fewer than 53 zeros");
        let signed = if value.is_sign_negative() {
            -whole
        } else {
            whole
        };
        (signed >> zeros, power)
    }

    /// The exact sum of two numbers as a multiple of two to the power of `unit`.
    fn exact_sum((a, b): (f64, f64), unit: i32) -> i128 {
        [a, b]
            .map(decoded)
            .into_iter()
            .filter(|&(whole, _)| whole != 0)
            .map(|(whole, power)| {
                let places = u32::try_from(power - unit).expect("the number is a multiple");
                whole
                    .checked_mul(1_i128.checked_shl(places).expect("the shift fits"))
                    .expect("the multiple fits")
            })
            .sum()
    }

    /// The lesser power of two of two numbers, of which both are multiples.
    fn common_unit([a, b]: [f64; 2]) -> i32 {
        decoded(a).1.min(decoded(b).1)
    }

    #[test]
    fn a_sum_and_its_error_add_up_to_the_exact_sum() {
        for [a, b] in pairs() {
            let result = two_sum(a, b);

            let unit = common_unit([a, b]);
            assert_eq!(
                exact_sum(result, unit),
                exact_sum((a, b), unit),
                "{a:e} + {b:e}"
            );
        }
    }

    #[test]
    fn a_quick_sum_and_its_error_add_up_to_the_exact_sum() {
        for [a, b] in pairs().into_iter().map(ordered) {
            let result = quick_two_sum(a, b);

            let unit = common_unit([a, b]);
            assert_eq!(
                exact_sum(result, unit),
                exact_sum((a, b), unit),
                "{a:e} + {b:e}"
            );
        }
    }

    #[test]
    fn the_halves_of_a_number_are_short_and_add_up_to_it() {
        for a in pairs().into_iter().flatten() {
            let (high, low) = split(a);

            let (whole, unit) = decoded(a);
            assert_eq!(exact_sum((high, low), unit), whole, "{a:e}, the sum");
            for half in [high, low] {
                let length = 128 - decoded(half).0.unsigned_abs().leading_zeros();
                assert!(length <= 26, "{a:e}, the half {half:e} of {length} bits");
            }
        }
    }

    #[test]
    fn a_product_and_its_error_add_up_to_the_exact_product() {
        for [a, b] in pairs() {
            let result = two_product(a, b);

            let ((a_whole, a_power), (b_whole, b_power)) = (decoded(a), decoded(b));
            assert_eq!(
                exact_sum(result, a_power + b_power),
                a_whole * b_whole,
                "{a:e} * {b:e}"
            );
        }
    }
}
