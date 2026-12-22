//! Sums and products in a fixed order give the kept results on every system.

use crate::common;
use bit_identity_probes::arithmetic::table;

#[test]
fn the_table_of_the_sums_and_products_is_the_kept_one() {
    let result = table();

    let kept = common::kept("arithmetic.txt", &result).expect("the kept result is read");
    let difference = common::first_difference(&result, &kept);
    assert_eq!(difference, None, "arithmetic.txt against the kept result");
}
