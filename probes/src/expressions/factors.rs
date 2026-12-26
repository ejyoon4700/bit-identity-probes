//! The difference of two numbers with its error, and what is made of short sums and loose products
//! of pairs: a quotient and a root in two steps, four accumulators joined by halves, a weighted
//! least-squares fit by a triangular factor, and the moments of a list.

use std::hint::black_box;

use super::pairs::{
    LANES, LENGTHS, Quad, VALUE_CENTRES, VALUES, both_by_fours, by_fours, cases, empty, four_lists,
    gathered, loose_product, short_sum, values_about,
};
use super::{
    Double, EXPONENT, FRACTION_BITS, Number, number, pairs, push_line, quick_two_sum, two_product,
    two_sum,
};

/// How many rows a fit has, and the step of the variable from one row to the next.
const ROWS: u32 = 21;
const ROW_STEP: f64 = 0.7;
/// The variable in the first row of each fit.
const CENTRES: [f64; 3] = [1.3, 31.7, 1000.1];
/// The constant and the slope of the line about which the responses scatter.
const CONSTANT: f64 = 2.0;
const SLOPE: f64 = 0.5;

/// The elements on and above the diagonal of a matrix of three columns, column by column, each
/// named by its row, then its column.
const PLACES: [&str; 6] = ["00", "01", "11", "02", "12", "22"];
/// The three columns by name.
const COLUMNS: [&str; 3] = ["0", "1", "2"];

/// A row of a fit, or several one by one: its weight, its three columns and its response.
#[derive(Clone, Copy)]
struct Row<T> {
    weight: T,
    columns: [(T, T); 3],
    response: (T, T),
}

/// The row that fills up the last block: zeros of the weight zero.
const NO_ROW: Row<f64> = Row {
    weight: 0.0,
    columns: [(0.0, 0.0); 3],
    response: (0.0, 0.0),
};

/// An upper triangular factor of three columns: the elements above the diagonal, column by column,
/// the diagonal and its reciprocals.
struct Factor {
    above: [Double; 3],
    diagonal: [Double; 3],
    reciprocals: [Double; 3],
}

/// What is computed of the rows of a fit: the sums of products of the columns and of the columns
/// with the response, the triangular factor, the coordinates and the coefficients.
struct Fit {
    squares: [Double; 6],
    responses: [Double; 3],
    factor: Factor,
    coordinates: [Double; 3],
    coefficients: [Double; 3],
}

/// Adds the lines of the difference, the quotient and the root in two steps, the two sums joined by
/// halves, the fits and the moments.
pub(super) fn push_factors(text: &mut String) {
    push_differences(text);
    push_two_steps(text);
    push_joined_by_halves(text);
    push_fits(text);
    push_list_moments(text);
}

/// A number as a pair.
fn whole<T: Number>(value: T) -> (T, T) {
    (value, T::every(0.0))
}

/// A pair made one number.
fn in_one<T: Number>((head, tail): (T, T)) -> T {
    head + tail
}

/// The difference of two numbers and its rounding error, where no operation overflows: D. E.
/// Knuth's six operations (The Art of Computer Programming, volume 2), written for a difference.
fn exact_difference<T: Number>(a: T, b: T) -> (T, T) {
    let difference = a - b;
    let b_part = difference - a;
    (difference, (a - (difference - b_part)) - (b + b_part))
}

/// The difference of two pairs by the short sum.
fn short_difference<T: Number>(x: (T, T), (y, y_tail): (T, T)) -> (T, T) {
    short_sum(x, (-y, -y_tail))
}

/// A pair less the loose product of two others.
fn less_product<T: Number>(x: (T, T), a: (T, T), b: (T, T)) -> (T, T) {
    short_difference(x, loose_product(a, b))
}

/// The quotient of two pairs in two steps of long division, the second dividing what the first left
/// over, made one number; its product rests on T. J. Dekker's.
fn quotient_in_two(x: Double, y: Double) -> Double {
    let first = x.0 / y.0;
    let rest = less_product(x, whole(first), y);
    quick_two_sum(first, in_one(rest) / y.0)
}

/// The square root of a pair above zero in two steps, the second I. Newton's correction by what the
/// square of the head's root leaves over, made one number.
fn root_in_two(x: Double) -> Double {
    let first = x.0.sqrt();
    let rest = short_difference(x, two_product(first, first));
    quick_two_sum(first, in_one(rest) / (2.0 * first))
}

/// Adds the lines of the differences: the two numbers, the difference and its error.
fn push_differences(text: &mut String) {
    for [a, b] in pairs() {
        let (difference, error) = exact_difference(a, b);
        push_line(text, "exact-difference", &[a, b, difference, error]);
    }
}

/// Adds the lines of the quotients and of the roots: the halves of each argument and of the result.
fn push_two_steps(text: &mut String) {
    let cases = cases();
    for &[x, y] in &cases {
        let (head, tail) = quotient_in_two(x, y);
        push_line(text, "pair-quotient-two", &[x.0, x.1, y.0, y.1, head, tail]);
    }
    for &[(x, x_tail), _] in &cases {
        let positive = if x < 0.0 { (-x, -x_tail) } else { (x, x_tail) };
        let (head, tail) = root_in_two(positive);
        push_line(text, "pair-root-two", &[positive.0, positive.1, head, tail]);
    }
}

/// The accumulators' pairs gathered as (1 + 2) + (3 + 4).
fn joined_by_halves(accumulators: (Quad, Quad)) -> Double {
    // Stored once after the loop, which leaves the compiler free to hold them in vectors in it.
    let (Quad([a, b, c, d]), Quad([a_tail, b_tail, c_tail, d_tail])) = black_box(accumulators);
    let first = gathered((a, a_tail), (b, b_tail));
    let third = gathered((c, c_tail), (d, d_tail));
    let (head, tail) = gathered(first, third);
    two_sum(head, tail)
}

/// Adds a term to each of several running sums.
fn gather<const COUNT: usize>(sums: &mut [(Quad, Quad); COUNT], terms: [(Quad, Quad); COUNT]) {
    for (sum, term) in sums.iter_mut().zip(terms) {
        *sum = gathered(*sum, term);
    }
}

/// The sum of products, each with its error, in four accumulators joined by halves: in each the
/// dot product `Dot2` of T. Ogita, S. M. Rump and S. Oishi.
fn dot_by_halves(x: &[f64], y: &[f64]) -> Double {
    let mut sums = empty();
    both_by_fours([x, y], [0.0, 0.0], |x, y| {
        sums = gathered(sums, two_product(x, y));
    });
    joined_by_halves(sums)
}

/// The sum of the numbers an iterator gives, taken four at a time into four accumulators, with
/// zeros past the end, joined by halves: in each the sum `Sum2` of the same authors.
fn iterated_sum(terms: impl Iterator<Item = f64>) -> Double {
    let mut terms = terms.fuse();
    let mut sums = empty();
    while let Some(first) = terms.next() {
        let rest = [terms.next(), terms.next(), terms.next()];
        let [second, third, fourth] = rest.map(|term| term.unwrap_or(0.0));
        sums = gathered(sums, whole(Quad([first, second, third, fourth])));
    }
    joined_by_halves(sums)
}

/// Adds the lines of the two sums joined by halves, that of the products of two lists and that of
/// the first list alone: the kind of list, its length and the sum's two parts.
fn push_joined_by_halves(text: &mut String) {
    let mut iterated = String::new();
    for length in LENGTHS {
        for (kind, [x, y, _]) in four_lists(length) {
            let (dot, dot_tail) = dot_by_halves(&x, &y);
            let (sum, sum_tail) = iterated_sum(x.into_iter());
            text.push_str(&format!(
                "four-join-halves\t{kind}\t{length}\t{dot:.16e}\t{dot_tail:.16e}\n"
            ));
            iterated.push_str(&format!(
                "four-iterated\t{kind}\t{length}\t{sum:.16e}\t{sum_tail:.16e}\n"
            ));
        }
    }
    text.push_str(&iterated);
}

/// The rows of a fit, by its number and the variable in its first row: the columns one, the variable
/// and its square. The scatter of a response is the rule's number, of magnitude from a half up to
/// four, for 6001 and on, a hundred places a fit.
fn rows(set: u64, centre: f64) -> Vec<Row<f64>> {
    (0..ROWS)
        .map(|index| {
            let t = centre + ROW_STEP * f64::from(index);
            let scatter = number(6001 + 100 * set + u64::from(index), 1);
            Row {
                weight: 1.0 + f64::from(index % 4) / 8.0,
                columns: [1.0, t, t * t].map(whole),
                response: whole(CONSTANT + SLOPE * t + scatter),
            }
        })
        .collect()
}

/// The rows less the one of the greatest weight, the first of equals, exactly; the column of ones
/// stays.
fn less_heaviest(rows: &[Row<f64>]) -> Vec<Row<f64>> {
    let heaviest = rows.iter().fold(NO_ROW, |heaviest, &row| {
        if row.weight > heaviest.weight {
            row
        } else {
            heaviest
        }
    });
    let [_, linear, square] = heaviest.columns;
    rows.iter()
        .map(|row| {
            let [one, t, t_square] = row.columns;
            Row {
                weight: row.weight,
                columns: [
                    one,
                    exact_difference(t.0, linear.0),
                    exact_difference(t_square.0, square.0),
                ],
                response: exact_difference(row.response.0, heaviest.response.0),
            }
        })
        .collect()
}

/// Four rows as one, each in its place.
fn side_by_side(rows: &[Row<f64>; LANES]) -> Row<Quad> {
    let pair = |part: fn(&Row<f64>) -> Double| {
        let parts = rows.each_ref().map(part);
        (Quad(parts.map(|x| x.0)), Quad(parts.map(|x| x.1)))
    };
    Row {
        weight: Quad(rows.each_ref().map(|row| row.weight)),
        columns: [
            pair(|row| row.columns[0]),
            pair(|row| row.columns[1]),
            pair(|row| row.columns[2]),
        ],
        response: pair(|row| row.response),
    }
}

/// The rows four at a time, the last block filled up with rows of zeros.
fn blocks(rows: &[Row<f64>]) -> impl Iterator<Item = Row<Quad>> {
    rows.chunks(LANES).map(|chunk| {
        let mut block = [NO_ROW; LANES];
        for (place, &row) in block.iter_mut().zip(chunk) {
            *place = row;
        }
        side_by_side(&block)
    })
}

/// The weighted sums of products in four accumulators: of the columns with one another, column by
/// column, and of the columns with the response. The weight goes to the later of the two.
fn weighted_sums(rows: &[Row<f64>]) -> ([Double; 6], [Double; 3]) {
    let mut squares = [empty(); 6];
    let mut responses = [empty(); 3];
    for row in blocks(rows) {
        let [a, b, c] = row.columns;
        let weighted = |x| loose_product(whole(row.weight), x);
        let (wa, wb, wc, wy) = (
            weighted(a),
            weighted(b),
            weighted(c),
            weighted(row.response),
        );
        let terms = [(wa, a), (wb, a), (wb, b), (wc, a), (wc, b), (wc, c)];
        gather(&mut squares, terms.map(|(x, y)| loose_product(x, y)));
        gather(&mut responses, row.columns.map(|x| loose_product(wy, x)));
    }
    (
        squares.map(joined_by_halves),
        responses.map(joined_by_halves),
    )
}

/// The diagonal element of the factor, the root of what the squares above it leave, and its
/// reciprocal.
fn diagonal(rest: Double) -> [Double; 2] {
    assert!(
        rest.0 > 0.0,
        "the columns of every fit are linearly independent"
    );
    let root = root_in_two(rest);
    [root, quotient_in_two(whole(1.0), root)]
}

/// The upper triangular factor of a symmetric positive definite matrix, column by column: A.-L.
/// Cholesky's factorization, as textbooks of numerical linear algebra give it, with one reciprocal
/// a column in place of the divisions.
fn factorized([s00, s01, s11, s02, s12, s22]: [Double; 6]) -> Factor {
    let [d0, i0] = diagonal(s00);
    let r01 = loose_product(s01, i0);
    let [d1, i1] = diagonal(less_product(s11, r01, r01));
    let r02 = loose_product(s02, i0);
    let r12 = loose_product(less_product(s12, r01, r02), i1);
    let rest = less_product(s22, r02, r02);
    let [d2, i2] = diagonal(less_product(rest, r12, r12));
    Factor {
        above: [r01, r02, r12],
        diagonal: [d0, d1, d2],
        reciprocals: [i0, i1, i2],
    }
}

/// The solution of the transposed factor's system, from the first unknown to the last, by the
/// elements above the diagonal and the diagonal's reciprocals.
fn forward<T: Number>(
    [r01, r02, r12]: [(T, T); 3],
    [i0, i1, i2]: [(T, T); 3],
    [x0, x1, x2]: [(T, T); 3],
) -> [(T, T); 3] {
    let z0 = loose_product(x0, i0);
    let z1 = loose_product(less_product(x1, r01, z0), i1);
    let rest = less_product(x2, r02, z0);
    let z2 = loose_product(less_product(rest, r12, z1), i2);
    [z0, z1, z2]
}

/// The solution of the factor's system, from the last unknown to the first: each, once found, is
/// taken off every earlier coordinate.
fn back(factor: &Factor, [z0, z1, z2]: [Double; 3]) -> [Double; 3] {
    let [r01, r02, r12] = factor.above;
    let [i0, i1, i2] = factor.reciprocals;
    let b2 = loose_product(z2, i2);
    let (z0, z1) = (less_product(z0, b2, r02), less_product(z1, b2, r12));
    let b1 = loose_product(z1, i1);
    let b0 = loose_product(less_product(z0, b1, r01), i0);
    [b0, b1, b2]
}

/// The weighted least-squares fit of the responses to the three columns.
fn fit(rows: &[Row<f64>]) -> Fit {
    let (squares, responses) = weighted_sums(rows);
    let factor = factorized(squares);
    let coordinates = forward(factor.above, factor.reciprocals, responses);
    let coefficients = back(&factor, coordinates);
    Fit {
        squares,
        responses,
        factor,
        coordinates,
        coefficients,
    }
}

/// Three pairs, each in all four places.
fn in_every_place(pairs: [Double; 3]) -> [(Quad, Quad); 3] {
    pairs.map(|(head, tail)| (Quad::every(head), Quad::every(tail)))
}

/// What the coefficients leave of the response in each row of a block, the first column's product
/// taken off first.
fn left_over(row: &Row<Quad>, fit: &Fit) -> (Quad, Quad) {
    in_every_place(fit.coefficients)
        .into_iter()
        .zip(row.columns)
        .fold(row.response, |rest, (coefficient, x)| {
            less_product(rest, coefficient, x)
        })
}

/// The leverage of each row of a block: the sum, in plain numbers, of the squares of the forward
/// solution for the row, each coordinate times the root of the row's weight.
fn leverage(row: &Row<Quad>, weight_root: Quad, fit: &Fit) -> Quad {
    let above = in_every_place(fit.factor.above);
    let reciprocals = in_every_place(fit.factor.reciprocals);
    forward(above, reciprocals, row.columns)
        .into_iter()
        .map(|z| in_one(z) * weight_root)
        .fold(Quad::every(0.0), |sum, z| sum + z * z)
}

/// The residual of every row times the root of its weight, with its leverage, and the weighted sum
/// of the squared residuals in four accumulators.
fn residuals_and_leverages(rows: &[Row<f64>], fit: &Fit) -> (Vec<[f64; 2]>, Double) {
    let mut each = Vec::new();
    let mut squares = empty();
    for row in blocks(rows) {
        let weight_root = Quad(row.weight.0.map(f64::sqrt));
        let rest = left_over(&row, fit);
        let weighted = loose_product(whole(row.weight), rest);
        squares = gathered(squares, loose_product(weighted, rest));
        let residuals = in_one(rest) * weight_root;
        let leverages = leverage(&row, weight_root, fit);
        each.extend(
            residuals
                .0
                .into_iter()
                .zip(leverages.0)
                .map(<[f64; 2]>::from),
        );
    }
    each.truncate(rows.len());
    (each, joined_by_halves(squares))
}

/// Adds the lines of the fits: the number of the fit, what is given and its two parts, first the
/// sums of products, then the factor, the coordinates and the coefficients; then the residual and
/// the leverage of every row, by its number, each one number, and the sum of the squared residuals
/// in two parts.
fn push_fits(text: &mut String) {
    for (set, centre) in (0_u64..).zip(black_box(CENTRES)) {
        let rows = less_heaviest(&rows(set, centre));
        let fit = fit(&rows);
        let [r01, r02, r12] = fit.factor.above;
        let [d0, d1, d2] = fit.factor.diagonal;
        let groups: [(&str, &[&str], &[Double]); 5] = [
            ("sum", &PLACES, &fit.squares),
            ("response", &COLUMNS, &fit.responses),
            ("element", &PLACES, &[d0, r01, d1, r02, r12, d2]),
            ("coordinate", &COLUMNS, &fit.coordinates),
            ("coefficient", &COLUMNS, &fit.coefficients),
        ];
        for (group, places, values) in groups {
            for (place, (head, tail)) in places.iter().zip(values) {
                text.push_str(&format!(
                    "factor\t{set}\t{group}-{place}\t{head:.16e}\t{tail:.16e}\n"
                ));
            }
        }
        let (each, (squares, squares_tail)) = residuals_and_leverages(&rows, &fit);
        for (row, [residual, _]) in each.iter().enumerate() {
            text.push_str(&format!("residual\t{set}\t{row}\t{residual:.16e}\n"));
        }
        for (row, [_, leverage]) in each.iter().enumerate() {
            text.push_str(&format!("leverage\t{set}\t{row}\t{leverage:.16e}\n"));
        }
        text.push_str(&format!(
            "residual-squares\t{set}\t{squares:.16e}\t{squares_tail:.16e}\n"
        ));
    }
}

/// The greatest power of two that is not above a normal number above zero: its exponent alone.
fn power_of_two_below(value: f64) -> f64 {
    f64::from_bits(value.to_bits() & (EXPONENT << FRACTION_BITS))
}

/// The sums of the first four powers of the differences from the first value, each difference times
/// a power of two.
fn four_scaled_powers(list: &[f64], first: f64, scale: f64) -> [Double; 4] {
    let mut sums = [empty(); 4];
    by_fours(list, first, |x| {
        let (head, tail) = exact_difference(x, Quad::every(first));
        let u = (head * Quad::every(scale), tail * Quad::every(scale));
        let square = loose_product(u, u);
        let terms = [
            u,
            square,
            loose_product(square, u),
            loose_product(square, square),
        ];
        gather(&mut sums, terms);
    });
    sums.map(joined_by_halves)
}

/// The third central moment over the second times its root, and the fourth over the second's square,
/// by the sums of the first four powers of the differences from one value.
fn moment_ratios(sums: [Double; 4], count: Double) -> [f64; 2] {
    let times = |factor: f64, x| loose_product(whole(factor), x);
    let [e, p2, p3, p4] = sums.map(|sum| quotient_in_two(sum, count));
    let square = loose_product(e, e);
    let second = short_difference(p2, square);
    let third = short_sum(
        short_difference(p3, times(3.0, loose_product(e, p2))),
        times(2.0, loose_product(square, e)),
    );
    let fourth = short_difference(
        short_sum(
            short_difference(p4, times(4.0, loose_product(e, p3))),
            times(6.0, loose_product(square, p2)),
        ),
        times(3.0, loose_product(square, square)),
    );
    let power = loose_product(second, root_in_two(second));
    [
        in_one(quotient_in_two(third, power)),
        in_one(quotient_in_two(fourth, loose_product(second, second))),
    ]
}

/// Adds the lines of the moments of a list by way of its first value: the set of values and what is
/// given, the mean and the sum of squares about it in two parts, then the ratios of the third and
/// of the fourth moment, each one number.
fn push_list_moments(text: &mut String) {
    let count = whole(f64::from(VALUES));
    for (set, centre) in (0_u64..).zip(black_box(VALUE_CENTRES)) {
        let values = values_about(set, centre);
        #[expect(clippy::unwrap_used, reason = "every set holds `VALUES` values")]
        let first = *values.first().unwrap();
        let mut sums = [empty(); 2];
        by_fours(&values, first, |x| {
            let u = exact_difference(x, Quad::every(first));
            gather(&mut sums, [u, loose_product(u, u)]);
        });
        let [sum, sum_of_squares] = sums.map(joined_by_halves);
        let rest = quotient_in_two(sum, count);
        let mean = short_sum(rest, whole(first));
        let squares = less_product(sum_of_squares, sum, rest);
        for (name, (head, tail)) in [("mean", mean), ("squares", squares)] {
            text.push_str(&format!(
                "list-moment\t{set}\t{name}\t{head:.16e}\t{tail:.16e}\n"
            ));
        }
        let scale = 1.0 / power_of_two_below(in_one(squares).sqrt());
        let [third, fourth] = moment_ratios(four_scaled_powers(&values, first, scale), count);
        for (name, ratio) in [("third-ratio", third), ("fourth-ratio", fourth)] {
            text.push_str(&format!("list-moment\t{set}\t{name}\t{ratio:.16e}\n"));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::slice;

    use super::{
        CENTRES, Double, exact_difference, fit, less_heaviest, pairs, power_of_two_below,
        residuals_and_leverages, rows, two_sum,
    };

    /// The bits of both parts of a pair.
    fn bits((head, tail): Double) -> [u64; 2] {
        [head, tail].map(f64::to_bits)
    }

    #[test]
    fn a_difference_and_its_error_are_the_sum_with_the_negative() {
        for [a, b] in pairs() {
            let result = exact_difference(a, b);

            assert_eq!(bits(result), bits(two_sum(a, -b)), "{a:e} - {b:e}");
        }
    }

    #[test]
    fn the_fourth_row_is_the_one_taken_off() {
        for (set, centre) in (0..).zip(CENTRES) {
            let taken = less_heaviest(&rows(set, centre));

            let zero = bits((0.0, 0.0));
            let zeros: Vec<usize> = (0..taken.len())
                .filter(|&row| bits(taken[row].columns[1]) == zero)
                .collect();
            assert_eq!(zeros, [3], "fit {set}");
            assert_eq!(bits(taken[3].response), zero, "the response of fit {set}");
        }
    }

    #[test]
    fn a_row_among_rows_of_zeros_gives_what_it_gives_among_others() {
        for (set, centre) in (0..).zip(CENTRES) {
            let rows = less_heaviest(&rows(set, centre));
            let fit = fit(&rows);

            let (together, _) = residuals_and_leverages(&rows, &fit);

            assert_eq!(together.len(), rows.len(), "the rows of fit {set}");
            for (index, (row, found)) in rows.iter().zip(together).enumerate() {
                let (alone, _) = residuals_and_leverages(slice::from_ref(row), &fit);
                let alone: Vec<[u64; 2]> = alone.iter().map(|x| x.map(f64::to_bits)).collect();
                assert_eq!(alone, [found.map(f64::to_bits)], "fit {set}, row {index}");
            }
        }
    }

    #[test]
    fn a_power_of_two_below_a_number_is_the_greatest_not_above_it() {
        for (value, expected) in [(1.0, 1.0), (1.9, 1.0), (0.75, 0.5), (1000.1, 512.0_f64)] {
            let power = power_of_two_below(value);

            assert_eq!(power.to_bits(), expected.to_bits(), "{value}");
        }
    }
}
