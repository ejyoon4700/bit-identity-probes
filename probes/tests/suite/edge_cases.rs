//! The functions at the edges of the number format give the kept results on every system.

use crate::common;
use bit_identity_probes::edge_cases::table;

#[test]
fn the_table_of_the_edge_cases_is_the_kept_one() {
    let result = table();

    let kept = common::kept("edge_cases.txt", &result).expect("the kept result is read");
    let differences = common::differences(&result, &kept);
    assert!(
        differences.is_empty(),
        "edge_cases.txt against the kept result: {differences}"
    );
}
