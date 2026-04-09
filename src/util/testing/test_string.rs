//! test functions for the [`util::string`] module

// general imports
use test_log::test;
use log::{info};

// -------- TESTS START HERE ----------

#[test]
fn test_mode() {
    use crate::util::string::mode_string_vec;
    info!("one");
    assert_eq!(mode_string_vec(&vec![String::from("test"), String::from("test"), String::from("one")]), "test");
    info!("two");
    assert_eq!(mode_string_vec(&vec![String::from("one"), String::from("one"), String::from("test"), String::from("test"), String::from("two"), String::from("two"), String::from("two")]), "two");
}

#[test]
fn test_int_length() {
    use crate::util::string::int_length;
    assert_eq!(int_length(112344), 6);
}

#[test]
fn test_pad_length() {
    use crate::util::string::pad_by_length;

    info!("case one: out of bounds; should error");
    match pad_by_length(999, 2) {
        Ok(_) => panic!("failed to err on an input out of bounds"),
        Err(e) => assert_eq!(e, "length mismatch."),
    }
    info!("case two: correct, no padding");
    assert_eq!(pad_by_length(999, 3).unwrap(), String::from("999"));
    info!("case three: correct, with padding");
    assert_eq!(pad_by_length(9, 4).unwrap(), String::from("0009"));
}

#[test]
fn test_pad_max() {
    use crate::util::string::pad_by_max;

    info!("case one: should error (out of length boundary)");
    match pad_by_max(245, 4) {
        Ok(_) => panic!("failed to err on an input out of length bounds"),
        Err(e) => assert_eq!(e, "target out of bounds."),
    }
    info!("case two: should error (out of range boundary)");
    match pad_by_max(245, 123) {
        Ok(_) => panic!("failed to err ona n input out of range bounds but in length bounds"),
        Err(e) => assert_eq!(e, "target out of bounds."),
    }
    info!("case three: correct, no padding");
    assert_eq!(pad_by_max(245, 246).unwrap(), String::from("245"));

    info!("case four: correct, with binding");
    assert_eq!(pad_by_max(45, 123422).unwrap(), String::from("000045"));
}
