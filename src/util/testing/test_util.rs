//! test functions in the [`util`] module

use test_log::test;

use std::path::{Path, PathBuf};
use log::{info, trace, debug};
use walkdir::WalkDir;

use crate::util::DynResult;

fn equate_vec<T: PartialEq + std::fmt::Debug>(left: Vec<T>, right: Vec<T>) -> bool {
    trace!("equate_vec({left:?}, {right:?})");
    if left.len() != right.len() { return false; }
    for i in 0..left.len() {
        if left.get(i) != right.get(i) { return false; }
    }
    return true;
}

fn restore(backup: &str, dest: &str) -> DynResult<()> {
    trace!("------------restore({backup}, {dest})---------------");
    let dwdf: WalkDir = WalkDir::new(dest).min_depth(1);
    trace!("remove all files from original directory");
    for entry in dwdf {
        let ent: PathBuf = PathBuf::from(entry?.path());
        trace!("\t{ent:?}");
        if !(&ent).metadata()?.is_dir() {
            trace!("\t\tREM: {ent:?}");
            std::fs::remove_file(&ent)?;
        }
    }
    let dwdd: WalkDir = WalkDir::new(dest).min_depth(1);
    trace!("remove all directories from original directory");
    for entry in dwdd {
        let ent: PathBuf = PathBuf::from(entry?.path());
        trace!("\t{ent:?}");
        if (&ent).metadata()?.is_dir() {
            trace!("\t\tREMDIR: {ent:?}");
            std::fs::remove_dir(&ent)?;
        }
    }
    let bwd: WalkDir = WalkDir::new(backup).min_depth(1);
    trace!("copy over files from original directory");
    for entry in bwd {
        let ent: PathBuf = PathBuf::from(entry?.path());
        trace!("\t{ent:?}");
        let result: &Path = &Path::new(dest).join(&ent.strip_prefix(backup)?);
        match (&ent).metadata()?.is_dir() {
            true => {
                // strip backup directory prefix and join taht to the end of the destination path
                trace!("\t\tTOUCHDIR: {result:?}");
                std::fs::create_dir_all(result)?;
            },
            false => {
                // as above
                trace!("\t\tCOPY: {ent:?} -> {result:?}");
                std::fs::copy(&ent, result)?;
            }
        }
    }
    Ok(())
}

// STRING FUNCTIONS SECTION

#[test]
fn test_mode() {
    use crate::util::mode_string_vec;
    info!("one");
    assert_eq!(mode_string_vec(&vec![String::from("test"), String::from("test"), String::from("one")]), "test");
    info!("two");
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
    use crate::util::pad_by_max;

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

#[test]
fn test_grep() -> DynResult<()> {
    use std::fs::read_to_string;
    use crate::util::{grep_one, grep_all};

    fn res() {
        let _ = restore("test/backup-grep/", "test/grep");
    }

    res();

    info!("test grep_one");
    let one: &Path = Path::new("test/grep/1.txt");
    debug!("1.txt\n{}", read_to_string(one)?);

    fn assert_no_changes() {
        let one: String = read_to_string("test/grep/1.txt").unwrap();
        let two: String = read_to_string("test/grep/4.txt").unwrap();
        assert_eq!(one, two);
    }

    info!("\tone");
    assert_eq!(grep_one(one, "beta-carinidae")?, "beta-carinidae", "grep_one failed single");
    assert_no_changes();

    info!("\tnone");
    debug!("CURRENT_ONE:\n{}", read_to_string(one)?);
    assert!(match grep_one(one, "alpha-carinidae") {
        Ok(_) => false,
        Err(_) => true
    }, "grep_one matched something that isn't present...");
    assert_no_changes();

    info!("test grep_all");
    info!("\tmultiple");
    assert!(equate_vec(
                grep_all(one, "beta-carinidae")?, 
                vec![String::from("beta-carinidae"), String::from("beta-carinidae")]
            ), "grep_all failed multiple");
    assert_no_changes();

    info!("\tone");
    assert!(equate_vec(
                grep_all(one, "aleph")?,
                vec![String::from("aleph")]
            ), "grep_all failed one");
    assert_no_changes();

    info!("\tnone");
    assert!(match grep_all(one, "alpha-carinidae") {
        Ok(_) => false,
        Err(_) => true,
    }, "grep_all failed none");
    assert_no_changes();

    res();

    Ok(())
}

#[test]
fn test_sed() -> DynResult<()> {
    use std::fs::read_to_string;
    use crate::util::sed;

    fn res() {
        let _ = restore("test/backup-sed", "test/sed");
    }


    res();

    let one:   &Path = Path::new("test/sed/1.txt"); // file for modification
    // assertion files
    let two:   &Path = Path::new("test/sed/2.txt"); // case II: multiple matches
    let three: &Path = Path::new("test/sed/3.txt"); // case III: single match
    let four:  &Path = Path::new("test/sed/4.txt"); // case I: no matches

    fn cmp(a: &Path, b: &Path) -> bool {
        return read_to_string(a).unwrap() == read_to_string(b).unwrap();
    }
                                
    debug!("1.txt\n{}", read_to_string(one)?);
    debug!("2.txt\n{}", read_to_string(two)?);
    debug!("3.txt\n{}", read_to_string(three)?);
    debug!("4.txt\n{}", read_to_string(four)?);

    info!("case I: no matches");
    sed(one, "smorgasbord", "why would this happen")?;
    assert!(cmp(one, four), "matchless yet still made changes:\nGOT\n{}\nWANTED\n{}", read_to_string(one)?, read_to_string(four)?);

    info!("case II: multiple matches");
    sed(one, "old", "new")?;
    assert!(cmp(one, two), "matched multiple yet did not make (right) changes\nGOT\n{}\nWANTED\n{}", read_to_string(one)?, read_to_string(two)?);

    info!("case III: single match");
    sed(one, r"(?<=is )the", "a")?;
    assert!(cmp(one, three), "matched single yet did not make (right) changes\nGOT\n{}\nWANTED\n{}", read_to_string(one)?, read_to_string(three)?);

    res();

    Ok(())
}

#[test]
fn test_snipe_file() -> DynResult<()> {
    use std::path::PathBuf;
    use std::fs::read_to_string;
    use crate::util::snipe_file;

    restore("test/backup-zip", "test/zip")?;

    let archive: &Path = Path::new("test/zip/test_archiv.zip");

    info!("case A: normal operation");
    let path_a = match snipe_file(&archive, "test_archiv/a.txt", false) {
        Ok(path) => path,
        Err(e) => {
            return Err(format!("failed to snipe a.txt, err: {:?}", e).into());
        }
    };

    if path_a.canonicalize().unwrap() 
        != PathBuf::from("test/zip/a.txt").canonicalize().unwrap() {
            return Err("failed to match final results - a.txt".into());
    }

    if read_to_string(&path_a).unwrap() != "hello! this is file A.\n" {
        let err_str: String = format!("failed to match final results content - a.txt\nRecieved: {}\nExpected: hello! this is file A.", read_to_string(&path_a).unwrap());
        log::error!("{}", err_str);
        return Err(err_str.into());
    }

    restore("test/backup-zip", "test/zip")?;
    
    info!("case B: operate on file with duplicate, incl. overwrite.");
    let _ = match snipe_file(&archive, "test_archiv/b.txt", false) {
        Ok(anomaly) => {
            restore("test/backup-zip", "test/zip")?;
            return Err(format!("failed to detect duplicate file, anomalous path: {anomaly:?}").into());
        },
        Err(e) =>  {
            if !e.to_string().contains("File exists") {
                return Err("failed to err properly when detecting duplicate file!".into());
            }
        }
    };

    let path_b = match snipe_file(&archive, "test_archiv/b.txt", true) {
        Ok(path) => path,
        Err(e) => {
            return Err(format!("failed to snipe b.txt, err: {:?}", e).into());
        }
    };

    if path_b.canonicalize().unwrap()
        != PathBuf::from("test/zip/b.txt").canonicalize().unwrap() {
            return Err("failed to match final results - a.txt".into());
    }

    if read_to_string(&path_b).unwrap() != "hello! this is file B.\n" {
        let err_str: String = format!("failed to match final results content - b.txt\n Recieved: {}\nExpected: hello! this is file B.", read_to_string(&path_b).unwrap());
        log::error!("{}", err_str);
        return Err(err_str.into());
    }

    restore("test/backup-zip", "test/zip")?;
    Ok(())
}
