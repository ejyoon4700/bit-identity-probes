//! The elementary functions give the kept results on every system.

use crate::common;
use bit_identity_probes::elementary::table;

#[test]
fn the_table_of_the_elementary_functions_is_the_kept_one() {
    let result = table();

    let kept = common::kept("elementary.txt", &result).expect("the kept result is read");
    let differences = common::differences(&result, &kept);
    assert!(
        differences.is_empty(),
        "elementary.txt against the kept result: {differences}"
    );
}
