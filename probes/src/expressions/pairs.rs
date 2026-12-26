//! Arithmetic of pairs without a branch, sums gathered in four accumulators, two small
//! computations made of them, and the error of a product found in two ways.

use std::hint::black_box;
use std::ops::{Add, Mul, Neg, Sub};

use super::{
    Double, Number, number, numbers, push_line, quick_two_sum, two_product, two_sum, with_exponent,
};

/// How many accumulators a list is summed in: term i goes to accumulator i modulo this.
pub(super) const LANES: usize = 4;
/// The lengths of the lists that are summed: every tail, and longer lists with a tail of none and
/// of one.
pub(super) const LENGTHS: [u64; 11] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 100, 1001];

/// How many points a line is put through, and the step from one abscissa to the next.
const POINTS: u32 = 20;
const POINT_STEP: f64 = 0.7;
/// The sets of points: the first abscissa, the first ordinate and the rise from point to point.
const POINT_SETS: [[f64; 3]; 5] = [
    [1000.3, 52_000.1, 3.3],
    [-740.9, 1234.5, -0.9],
    [98_765.4, -310.7, 12.7],
    [1e6, 1e6, 1.1],
    [-5123.7, -88.25, -47.3],
];
/// How many values the moments are taken of, and what each set of them lies about.
pub(super) const VALUES: u32 = 50;
pub(super) const VALUE_CENTRES: [f64; 5] = [1000.1, -273.15, 98_765.4, 31.7, 1e6];

/// Exponents of two numbers at the ends of the range in which both ways to a product's error are
/// exact: each number below two to the power of 996, the exponents' sum from -970 to 1021.
const EDGE_EXPONENTS: [(i64, i64); 10] = [
    (995, 26),
    (26, 995),
    (995, -995),
    (995, 0),
    (510, 511),
    (-485, -485),
    (0, -970),
    (-970, 0),
    (-1022, 52),
    (52, -1022),
];
/// Pairs whose product is exact, so that its error is a zero.
const EXACT_PRODUCTS: [[f64; 2]; 3] = [[1.5, 2.0], [-3.0, 0.375], [-134_217_729.0, -7.0]];

/// Four numbers, one for each accumulator, on which an operation acts one by one.
#[derive(Clone, Copy)]
pub(super) struct Quad(pub(super) [f64; LANES]);

impl Add for Quad {
    type Output = Self;

    fn add(mut self, other: Self) -> Self {
        for (x, y) in self.0.iter_mut().zip(other.0) {
            *x += y;
        }
        self
    }
}

impl Sub for Quad {
    type Output = Self;

    fn sub(mut self, other: Self) -> Self {
        for (x, y) in self.0.iter_mut().zip(other.0) {
            *x -= y;
        }
        self
    }
}

impl Mul for Quad {
    type Output = Self;

    fn mul(mut self, other: Self) -> Self {
        for (x, y) in self.0.iter_mut().zip(other.0) {
            *x *= y;
        }
        self
    }
}

impl Neg for Quad {
    type Output = Self;

    fn neg(self) -> Self {
        Self(self.0.map(|x| -x))
    }
}

impl Number for Quad {
    fn every(value: f64) -> Self {
        Self([value; LANES])
    }
}

/// Adds the lines of the pairs' operations, the sums in four accumulators, the small computations
/// and the product's error by two ways.
pub(super) fn push_pairs(text: &mut String) {
    push_operations(text);
    push_gathered_products(text);
    push_four_accumulators(text);
    push_straight_lines(text);
    push_moments(text);
    push_product_errors(text);
}

/// The sum of two pairs by two error-free sums, one of the heads and one of the tails.
fn sum((x, x_tail): Double, (y, y_tail): Double) -> Double {
    let (head, error) = two_sum(x, y);
    let (tail, tail_error) = two_sum(x_tail, y_tail);
    let (head, rest) = quick_two_sum(head, error + tail);
    quick_two_sum(head, rest + tail_error)
}

/// The sum of two pairs by one error-free sum, the tails added plainly: shorter, and as exact only
/// where the heads do not cancel.
pub(super) fn short_sum<T: Number>((x, x_tail): (T, T), (y, y_tail): (T, T)) -> (T, T) {
    let (head, error) = two_sum(x, y);
    quick_two_sum(head, error + (x_tail + y_tail))
}

/// The difference of two pairs.
fn difference(x: Double, (y, y_tail): Double) -> Double {
    sum(x, (-y, -y_tail))
}

/// The product of two pairs left as it comes: its two parts may overlap.
pub(super) fn loose_product<T: Number>((x, x_tail): (T, T), (y, y_tail): (T, T)) -> (T, T) {
    let (head, error) = two_product(x, y);
    (head, error + (x * y_tail + x_tail * y))
}

/// The product of two pairs.
fn product(x: Double, y: Double) -> Double {
    let (head, tail) = loose_product(x, y);
    quick_two_sum(head, tail)
}

/// The quotient of two pairs in three steps, each dividing what the ones before left over.
fn quotient(x: Double, y: Double) -> Double {
    let first = x.0 / y.0;
    let rest = difference(x, product((first, 0.0), y));
    let second = rest.0 / y.0;
    let rest = difference(rest, product((second, 0.0), y));
    let third = rest.0 / y.0;
    sum(quick_two_sum(first, second), (third, 0.0))
}

/// The square root of a pair above zero: the root of its head, corrected by what the root's square
/// leaves over.
fn root(x: Double) -> Double {
    let first = x.0.sqrt();
    let rest = difference(x, two_product(first, first));
    quick_two_sum(first, rest.0 / (2.0 * first))
}

/// A running sum with a term added: the heads without error, the tails and that error plainly.
pub(super) fn gathered<T: Number>((head, tail): (T, T), (term, term_tail): (T, T)) -> (T, T) {
    let (next, error) = two_sum(head, term);
    (next, tail + (term_tail + error))
}

/// The two pairs of the rule's numbers that stand at a place, counted from one, each a product with
/// its error.
fn operands(place: u64) -> [Double; 2] {
    let [a, b, c, d] = black_box([3, 2, 1, 0].map(|before| number(4 * place - before, 20)));
    [two_product(a, b), two_product(c, d)]
}

/// The pairs the operations are given: at 24 places the rule's, at eight the second's head
/// the first's taken away whole, at eight all but its last place, with a third of the tail, so that
/// what the tails' sum loses shows.
pub(super) fn cases() -> Vec<[Double; 2]> {
    let mut all: Vec<[Double; 2]> = (1..=24).map(operands).collect();
    for place in 25..=32 {
        let [x, _] = operands(place);
        all.push([x, (-x.0, x.1 / 3.0)]);
    }
    for place in 33..=40 {
        let [x, _] = operands(place);
        all.push([x, (-x.0.next_up(), -x.1 / 3.0)]);
    }
    all
}

/// Adds the lines of the pairs' operations: the halves of each argument and of the result.
fn push_operations(text: &mut String) {
    let cases = cases();
    let operations: [(&str, super::Operation); 4] = [
        ("pair-sum", sum),
        ("pair-sum-short", short_sum),
        ("pair-quotient", quotient),
        ("pair-product-loose", loose_product),
    ];
    for (name, operation) in operations {
        for &[x, y] in &cases {
            let (head, tail) = operation(x, y);
            push_line(text, name, &[x.0, x.1, y.0, y.1, head, tail]);
        }
    }
    for &[(x, x_tail), _] in &cases {
        let positive = if x < 0.0 { (-x, -x_tail) } else { (x, x_tail) };
        let (head, tail) = root(positive);
        push_line(text, "pair-root", &[positive.0, positive.1, head, tail]);
    }
}

/// Adds the lines of the sums of products of pairs, each product left as it comes and gathered:
/// the kind of list, its length and the sum's two parts. In the second kind the later half nearly
/// takes the earlier one away.
fn push_gathered_products(text: &mut String) {
    for length in LENGTHS {
        let spread: Vec<[Double; 2]> = (1..=length).map(operands).collect();
        let (first, _) = spread.split_at(spread.len().div_ceil(2));
        let taken = first.iter().map(|&[x, y]| [(-x.0.next_up(), -x.1), y]);
        let cancelling: Vec<[Double; 2]> = first
            .iter()
            .copied()
            .chain(taken)
            .take(spread.len())
            .collect();
        for (kind, list) in [("spread", spread), ("cancelling", cancelling)] {
            let (head, tail) = list.iter().fold((0.0, 0.0), |total, &[x, y]| {
                gathered(total, loose_product(x, y))
            });
            text.push_str(&format!(
                "pair-dot\t{kind}\t{length}\t{head:.16e}\t{tail:.16e}\n"
            ));
        }
    }
}

/// The last terms of a list, fewer than there are accumulators, filled up with `pad`.
fn padded(rest: &[f64], pad: f64) -> Quad {
    let mut lanes = [pad; LANES];
    for (lane, &x) in lanes.iter_mut().zip(rest) {
        *lane = x;
    }
    Quad(lanes)
}

/// Takes a list by fours in order, its last terms filled up with `pad`.
pub(super) fn by_fours(list: &[f64], pad: f64, mut step: impl FnMut(Quad)) {
    let (blocks, rest) = list.as_chunks::<LANES>();
    for &block in blocks {
        step(Quad(block));
    }
    if !rest.is_empty() {
        step(padded(rest, pad));
    }
}

/// Takes two lists of one length by fours in order, the last terms of each filled up with its pad.
pub(super) fn both_by_fours([x, y]: [&[f64]; 2], pads: [f64; 2], mut step: impl FnMut(Quad, Quad)) {
    let (x_blocks, x_rest) = x.as_chunks::<LANES>();
    let (y_blocks, y_rest) = y.as_chunks::<LANES>();
    for (&x_block, &y_block) in x_blocks.iter().zip(y_blocks) {
        step(Quad(x_block), Quad(y_block));
    }
    if !x_rest.is_empty() {
        let [x_pad, y_pad] = pads;
        step(padded(x_rest, x_pad), padded(y_rest, y_pad));
    }
}

/// Four accumulators, all zero, each a pair.
pub(super) fn empty() -> (Quad, Quad) {
    (Quad::every(0.0), Quad::every(0.0))
}

/// The accumulators' pairs gathered in their order, from the first to the last.
fn joined(accumulators: (Quad, Quad)) -> Double {
    // Stored once after the loop, which leaves the compiler free to hold them in vectors in it.
    let (heads, tails) = black_box(accumulators);
    let (head, tail) = heads.0.into_iter().zip(tails.0).fold((0.0, 0.0), gathered);
    two_sum(head, tail)
}

/// The plain sum in four accumulators, added in their order.
fn four_sum(list: &[f64]) -> f64 {
    let mut sums = Quad::every(0.0);
    by_fours(list, 0.0, |block| sums = sums + block);
    black_box(sums).0.into_iter().fold(0.0, |sum, x| sum + x)
}

/// The sum of products, each with its error, in four accumulators.
fn four_dot(x: &[f64], y: &[f64]) -> Double {
    let mut sums = empty();
    both_by_fours([x, y], [0.0, 0.0], |x, y| {
        sums = gathered(sums, two_product(x, y));
    });
    joined(sums)
}

/// The sum of pairs, given as the list of their heads and that of their tails, in four accumulators.
fn four_pair_sum(heads: &[f64], tails: &[f64]) -> Double {
    let mut sums = empty();
    both_by_fours([heads, tails], [0.0, 0.0], |head, tail| {
        sums = gathered(sums, (head, tail));
    });
    joined(sums)
}

/// The first half of a list, then that half again by a rule, to the list's length.
fn halved(list: &[f64], again: impl Fn(f64) -> f64) -> Vec<f64> {
    let (first, _) = list.split_at(list.len().div_ceil(2));
    let second = first.iter().map(|&x| again(x));
    first
        .iter()
        .copied()
        .chain(second)
        .take(list.len())
        .collect()
}

/// The lists of one length that are summed in four accumulators, by their kind: the terms, their
/// factors in the sum of products and their factors in the sum of pairs. In the cancelling kind the
/// later half nearly takes the earlier one away.
pub(super) fn four_lists(length: u64) -> [(&'static str, [Vec<f64>; 3]); 2] {
    let x = numbers(1..=length, 20);
    let y = numbers(2001..=2000 + length, 20);
    let z = numbers(4001..=4000 + length, 20);
    let taken = halved(&x, |x| -x.next_up());
    let same = |list: &[f64]| halved(list, |x| x);
    [
        ("cancelling", [taken, same(&y), same(&z)]),
        ("spread", [x, y, z]),
    ]
}

/// Adds the lines of the three sums in four accumulators: the kind of list, its length and the sum,
/// in two parts where it is a pair.
fn push_four_accumulators(text: &mut String) {
    for length in LENGTHS {
        for (kind, [x, y, z]) in four_lists(length) {
            let (heads, tails): (Vec<f64>, Vec<f64>) =
                x.iter().zip(&z).map(|(&x, &z)| two_product(x, z)).unzip();
            let plain = four_sum(&x);
            let (dot, dot_tail) = four_dot(&x, &y);
            let (pairs, pairs_tail) = four_pair_sum(&heads, &tails);
            text.push_str(&format!("four-sum\t{kind}\t{length}\t{plain:.16e}\n"));
            text.push_str(&format!(
                "four-dot\t{kind}\t{length}\t{dot:.16e}\t{dot_tail:.16e}\n"
            ));
            text.push_str(&format!(
                "four-pair-sum\t{kind}\t{length}\t{pairs:.16e}\t{pairs_tail:.16e}\n"
            ));
        }
    }
}

/// The five sums of a line through points: of the abscissas' and the ordinates' differences from
/// rough means, of the squares of both and of their products.
fn five_sums(x: &[f64], y: &[f64], [x_mean, y_mean]: [f64; 2]) -> [Double; 5] {
    let mut sums = [empty(); 5];
    both_by_fours([x, y], [x_mean, y_mean], |x, y| {
        let u = two_sum(x, Quad::every(-x_mean));
        let v = two_sum(y, Quad::every(-y_mean));
        let terms = [
            u,
            v,
            loose_product(u, u),
            loose_product(v, v),
            loose_product(u, v),
        ];
        for (sum, term) in sums.iter_mut().zip(terms) {
            *sum = gathered(*sum, term);
        }
    });
    sums.map(joined)
}

/// Adds the lines of the straight lines by least squares: the set of points, what is given and its
/// two parts, first the five sums, then the slope, the intercept and the sum of the squared
/// residuals.
fn push_straight_lines(text: &mut String) {
    let count = f64::from(POINTS);
    let whole = (count, 0.0);
    for (set, [first_x, first_y, rise]) in (0_u64..).zip(black_box(POINT_SETS)) {
        let x: Vec<f64> = (0..POINTS)
            .map(|index| first_x + POINT_STEP * f64::from(index))
            .collect();
        let y: Vec<f64> = (0..POINTS)
            .map(|index| {
                let scatter = number(100 * set + u64::from(index) + 1, 1);
                first_y + rise * f64::from(index) + scatter
            })
            .collect();
        let x_mean = four_sum(&x) / count;
        let y_mean = four_sum(&y) / count;
        let [u, v, uu, vv, uv] = five_sums(&x, &y, [x_mean, y_mean]);
        let about_mean = |squares, a, b| difference(squares, quotient(product(a, b), whole));
        let (xx, yy, xy) = (
            about_mean(uu, u, u),
            about_mean(vv, v, v),
            about_mean(uv, u, v),
        );
        let slope = quotient(xy, xx);
        let x_centre = sum(quotient(u, whole), (x_mean, 0.0));
        let y_centre = sum(quotient(v, whole), (y_mean, 0.0));
        for (name, (head, tail)) in [
            ("sum-x", u),
            ("sum-y", v),
            ("sum-xx", uu),
            ("sum-yy", vv),
            ("sum-xy", uv),
            ("slope", slope),
            ("intercept", difference(y_centre, product(slope, x_centre))),
            ("residual", difference(yy, product(slope, xy))),
        ] {
            text.push_str(&format!(
                "straight-line\t{set}\t{name}\t{head:.16e}\t{tail:.16e}\n"
            ));
        }
    }
}

/// The sums of the first four powers of the differences from a rough mean.
fn four_powers(list: &[f64], mean: f64) -> [Double; 4] {
    let mut sums = [empty(); 4];
    by_fours(list, mean, |x| {
        let u = two_sum(x, Quad::every(-mean));
        let square = loose_product(u, u);
        let terms = [
            u,
            square,
            loose_product(square, u),
            loose_product(square, square),
        ];
        for (sum, term) in sums.iter_mut().zip(terms) {
            *sum = gathered(*sum, term);
        }
    });
    sums.map(joined)
}

/// The values of a set the moments are taken of, by its number and what they lie about.
pub(super) fn values_about(set: u64, centre: f64) -> Vec<f64> {
    let first = 1000 * (set + 1);
    numbers(first..=first + u64::from(VALUES) - 1, 2)
        .iter()
        .map(|x| centre + x)
        .collect()
}

/// Adds the lines of the moments: the set of values, what is given and its two parts, the variance
/// and the third and fourth central moments, each corrected for what the rough mean leaves.
fn push_moments(text: &mut String) {
    let count = f64::from(VALUES);
    let times = |factor: f64, x| product((factor, 0.0), x);
    for (set, centre) in (0_u64..).zip(black_box(VALUE_CENTRES)) {
        let values = values_about(set, centre);
        let sums = four_powers(&values, four_sum(&values) / count);
        let [sum_1, sum_2, _, _] = sums;
        let [left, mean_2, mean_3, mean_4] = sums.map(|sum| quotient(sum, (count, 0.0)));
        let square = product(left, left);
        let variance = quotient(difference(sum_2, product(sum_1, left)), (count - 1.0, 0.0));
        let third = sum(
            difference(mean_3, times(3.0, product(left, mean_2))),
            times(2.0, product(square, left)),
        );
        let fourth = difference(
            sum(
                difference(mean_4, times(4.0, product(left, mean_3))),
                times(6.0, product(square, mean_2)),
            ),
            times(3.0, product(square, square)),
        );
        for (name, (head, tail)) in [("variance", variance), ("third", third), ("fourth", fourth)] {
            text.push_str(&format!(
                "moment\t{set}\t{name}\t{head:.16e}\t{tail:.16e}\n"
            ));
        }
    }
}

/// The error of a product by a fused multiply-add, which rounds once.
fn fused_error(a: f64, b: f64, product: f64) -> f64 {
    #[expect(
        clippy::disallowed_methods,
        reason = "this probe exists to compare the fused form with the one from the halves"
    )]
    let error = a.mul_add(b, -product);
    error
}

/// The pairs whose product's error is found in both ways, all in the range where both are exact:
/// the rule's over a few exponents and over nearly all, the range's ends and exact products.
fn factors() -> Vec<[f64; 2]> {
    let mut all = Vec::new();
    for span in [10, 480] {
        all.extend((1..=20).map(|place| [number(2 * place - 1, span), number(2 * place, span)]));
    }
    for (place, (a, b)) in (1..).zip(EDGE_EXPONENTS) {
        all.push([with_exponent(2 * place - 1, a), with_exponent(2 * place, b)]);
    }
    all.extend(EXACT_PRODUCTS);
    black_box(all)
}

/// Adds the lines of the product's error: the factors, the product, and its error from the halves
/// and by the fused multiply-add, which are the same number.
fn push_product_errors(text: &mut String) {
    for [a, b] in factors() {
        let (product, error) = two_product(a, b);
        let fused = fused_error(a, b, product);
        push_line(text, "product-error", &[a, b, product, error, fused]);
    }
}

#[cfg(test)]
mod tests {
    use super::{factors, fused_error, two_product};

    #[test]
    fn the_error_from_the_halves_is_the_one_of_the_fused_multiply_add() {
        for [a, b] in factors() {
            let (product, error) = two_product(a, b);

            assert_eq!(
                error.to_bits(),
                fused_error(a, b, product).to_bits(),
                "{a:e} * {b:e}"
            );
        }
    }
}
