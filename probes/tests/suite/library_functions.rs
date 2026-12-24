//! Further functions of the library and its powers at wider arguments give the kept results on every
//! system.

use crate::common;
use bit_identity_probes::library_functions::table;

#[test]
fn the_table_of_the_library_functions_is_the_kept_one() {
    let result = table();

    let kept = common::kept("library_functions.txt", &result).expect("the kept result is read");
    let differences = common::differences(&result, &kept);
    assert!(
        differences.is_empty(),
        "library_functions.txt against the kept result: {differences}"
    );
}
