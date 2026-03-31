//! test functions in the [`util`] module

use test_log::test;

// STRING FUNCTIONS SECTION

#[test]
fn test_mode() {
    use crate::util::mode_string_vec;
    use log::debug;
    debug!("one");
    assert_eq!(mode_string_vec(&vec![String::from("test"), String::from("test"), String::from("one")]), "test");
    debug!("two");
    assert_eq!(mode_string_vec(&vec![String::from("test"), String::from("test"), String::from("one"), String::from("one")]), "test");
    debug!("three");
    assert_eq!(mode_string_vec(&vec![String::from("one"), String::from("one"), String::from("test"), String::from("test"), String::from("two"), String::from("two"), String::from("two")]), "two");
}

#[test]
fn test_int_length() {
    use crate::util::int_length;
    assert_eq!(int_length(112344), 6);
}

#[test]
fn test_pad_length() {
    use crate::util::pad_by_length;

    // case one: should error
    match pad_by_length(999, 2) {
        Ok(_) => panic!("failed to err on an input out of bounds"),
        Err(e) => assert_eq!(e, "length mismatch."),
    }
    // case two: correct, no padding
    assert_eq!(pad_by_length(999, 3).unwrap(), String::from("999"));
    // case three: correct, with padding
    assert_eq!(pad_by_length(9, 4).unwrap(), String::from("0009"));
}

#[test]
fn test_pad_max() {
    use crate::util::pad_by_max;

    // case one: should error (out of length boundary)
    match pad_by_max(245, 4) {
        Ok(_) => panic!("failed to err on an input out of length bounds"),
        Err(e) => assert_eq!(e, "target out of bounds."),
    }
    // case two: should error (out of range boundary)
    match pad_by_max(245, 123) {
        Ok(_) => panic!("failed to err ona n input out of range bounds but in length bounds"),
        Err(e) => assert_eq!(e, "target out of bounds."),
    }
    // case three: correct, no padding
    assert_eq!(pad_by_max(245, 246).unwrap(), String::from("245"));
    // case four: correct, with binding
    assert_eq!(pad_by_max(45, 123422).unwrap(), String::from("000045"));
}

#[test]
fn test_snipe_file() -> Result<(), String> {
    use std::path::{Path, PathBuf};
    use std::fs::read_to_string;
    use crate::util::snipe_file;

    fn restore_archives() {
        use std::process::{Command, Child};
        let mut chil: Child = Command::new("zsh")
            .arg("test/backup-zip/restore.zsh")
            .spawn()
            .expect("failed to load zsh");
        let _ = chil.wait().expect("failed to wait for zsh");
    }

    restore_archives();

    let archive: &Path = Path::new("test/zip/test_archiv.zip");

    // case A: normal operation
    let path_a = match snipe_file(&archive, "test_archiv/a.txt", false) {
        Ok(path) => path,
        Err(e) => {
            restore_archives();
            return Err(format!("failed to snipe a.txt, err: {:?}", e));
        }
    };

    if path_a.canonicalize().unwrap() 
        != PathBuf::from("test/zip/a.txt").canonicalize().unwrap() {
            restore_archives();
            return Err(format!("failed to match final results - a.txt"));
    }

    if read_to_string(&path_a).unwrap() != "hello! this is file A.\n" {
        let err_str: String = format!("failed to match final results content - a.txt\nRecieved: {}\nExpected: hello! this is file A.", read_to_string(&path_a).unwrap());
        log::error!("{}", err_str);
        restore_archives();
        return Err(err_str);
    }

    restore_archives();
    
    // case B: operate on file with duplicate, incl. overwrite.
    let _ = match snipe_file(&archive, "test_archiv/b.txt", false) {
        Ok(anomaly) => {
            restore_archives();
            return Err(format!("failed to detect duplicate file, anomalous path: {anomaly:?}"));
        },
        Err(e) =>  {
            if !e.to_string().contains("File exists") {
                restore_archives();
                return Err(format!("failed to err properly when detecting duplicate file!"));
            }
        }
    };

    let path_b = match snipe_file(&archive, "test_archiv/b.txt", true) {
        Ok(path) => path,
        Err(e) => {
            restore_archives();
            return Err(format!("failed to snipe b.txt, err: {:?}", e));
        }
    };

    if path_b.canonicalize().unwrap()
        != PathBuf::from("test/zip/b.txt").canonicalize().unwrap() {
            restore_archives();
            return Err(format!("failed to match final results - a.txt"));
    }

    if read_to_string(&path_b).unwrap() != "hello! this is file B.\n" {
        let err_str: String = format!("failed to match final results content - b.txt\n Recieved: {}\nExpected: hello! this is file B.", read_to_string(&path_b).unwrap());
        log::error!("{}", err_str);
        restore_archives();
        return Err(err_str);
    }
    Ok(())
}
