//! Expressions, sums and conversions give the kept results on every system.

use crate::common;
use bit_identity_probes::expressions::table;

#[test]
fn the_table_of_the_expressions_sums_and_conversions_is_the_kept_one() {
    let result = table().expect("every decimal string is a number");

    let kept = common::kept("expressions.txt", &result).expect("the kept result is read");
    let differences = common::differences(&result, &kept);
    assert!(
        differences.is_empty(),
        "expressions.txt against the kept result: {differences}"
    );
}
