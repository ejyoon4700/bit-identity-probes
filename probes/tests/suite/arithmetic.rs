//! Sums and products in a fixed order give the kept results on every system.

use crate::common;
use bit_identity_probes::arithmetic::table;

#[test]
fn the_table_of_the_sums_and_products_is_the_kept_one() {
    let result = table();

    let kept = common::kept("arithmetic.txt", &result).expect("the kept result is read");
    let differences = common::differences(&result, &kept);
    assert!(
        differences.is_empty(),
        "arithmetic.txt against the kept result: {differences}"
    );
}
