//! test functions in the [`util`] module

use test_log::test;

use std::fs::read_to_string;
use std::path::{Path, PathBuf};
use log::{info, trace, debug};
use walkdir::WalkDir;

use crate::util::DynResult;

fn equate_vec<T: PartialEq + std::fmt::Debug>(left: Vec<T>, right: Vec<T>) -> bool {
    trace!("------------equate_vec({left:?}, {right:?})-----------");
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

#[inline]
fn file_equal_text(lhs: &str, rhs: &str) {
    assert_eq!(read_to_string(lhs).unwrap(), read_to_string(rhs).unwrap());
}

#[test]
fn test_match_files() -> DynResult<()> {
    // TODO write something
    Ok(())
}

#[test]
fn test_grep() -> DynResult<()> {
    use std::fs::read_to_string;
    use crate::util::file_ops::{grep_one, grep_all};

    const BACKUP: &str = "test/test-file-ops/backup-grep";
    const DIR: &str = "test/test-file-ops/grep";
    let p1: &str = &format!("{DIR}/1.txt");

    fn res() {
        let _ = restore(BACKUP, DIR);
    }

    res();

    info!("test grep_one");
    let one: &Path = Path::new(p1);
    debug!("1.txt\n{}", read_to_string(one)?);

    fn assert_no_changes() {
        file_equal_text(&format!("{DIR}/1.txt"), &format!("{DIR}/4.txt"));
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
    use crate::util::file_ops::sed;

    const BACKUP: &str = "test/test-file-ops/backup-sed";
    const DIR: &str = "test/test-file-ops/sed";
    let p1: &str = &format!("{DIR}/1.txt");
    let p2: &str = &format!("{DIR}/2.txt");
    let p3: &str = &format!("{DIR}/3.txt");
    let p4: &str = &format!("{DIR}/4.txt");

    fn res() {
        let _ = restore(BACKUP, DIR);
    }


    res();

    let one:   &Path = Path::new(p1); // file for modification
    // assertion files
    let two:   &Path = Path::new(p2); // case II: multiple matches
    let three: &Path = Path::new(p3); // case III: single match
    let four:  &Path = Path::new(p4); // case I: no matches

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
    use crate::util::file_ops::snipe_file;

    const BACKUP: &str = "test/test-file-ops/backup-zip";
    const DIR: &str = "test/test-file-ops/zip";
    let a1: &str = &format!("{DIR}/test_archiv.zip");
    let pa: &str = &format!("{DIR}/a.txt");
    let pb: &str = &format!("{DIR}/b.txt");

    fn rs() -> DynResult<()> {
        restore(BACKUP, DIR)
    }

    rs()?;

    let archive: &Path = Path::new(a1);

    info!("case A: normal operation");
    let path_a = match snipe_file(&archive, "test_archiv/a.txt", false) {
        Ok(path) => path,
        Err(e) => {
            return Err(format!("failed to snipe a.txt, err: {:?}", e).into());
        }
    };

    if path_a.canonicalize().unwrap() 
        != PathBuf::from(pa).canonicalize().unwrap() {
            return Err("failed to match final results - a.txt".into());
    }

    if read_to_string(&path_a).unwrap() != "hello! this is file A.\n" {
        let err_str: String = format!("failed to match final results content - a.txt\nRecieved: {}\nExpected: hello! this is file A.", read_to_string(&path_a).unwrap());
        log::error!("{}", err_str);
        return Err(err_str.into());
    }

    rs()?;
    
    info!("case B: operate on file with duplicate, incl. overwrite.");
    let _ = match snipe_file(&archive, "test_archiv/b.txt", false) {
        Ok(anomaly) => {
            rs()?;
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
        != PathBuf::from(pb).canonicalize().unwrap() {
            return Err("failed to match final results - a.txt".into());
    }

    if read_to_string(&path_b).unwrap() != "hello! this is file B.\n" {
        let err_str: String = format!("failed to match final results content - b.txt\n Recieved: {}\nExpected: hello! this is file B.", read_to_string(&path_b).unwrap());
        log::error!("{}", err_str);
        return Err(err_str.into());
    }

    rs()?;
    Ok(())
}

#[test]
fn test_downloads() -> DynResult<()> {
    use crate::util::file_ops::{check_or_download_client, check_or_download_standalone};
    use std::path::{Path, PathBuf};
    use reqwest::Client;

    const BACKUP: &str = "test/test-file-ops/backup-http";
    const DIR: &str = "test/test-file-ops/http";
    const SOURCE: &str = "https://gist.githubusercontent.com/caurnaudthia/ab81c5d1254f63e34d07a542c902540a/raw/aaa4c37a2d1d5cdb6725f1e0d4a6d50e4ca3ee37/reshi_test.txt";
    let p1: &str = &format!("{DIR}/1.txt");
    let p2a: &str = &format!("{DIR}/2a.txt");
    let p2b: &str = &format!("{DIR}/2b.txt");
    let p3: &str = &format!("{DIR}/3.txt");
    let pt1a: &str = &format!("{DIR}/reshi_testa.txt");
    let pt1b: &str = &format!("{DIR}/reshi_testb.txt");
    let pt2a: &str = &format!("{DIR}/testa/reshi_test.txt");
    let pt2b: &str = &format!("{DIR}/testb/reshi_test.txt");

    fn rs() -> DynResult<()> {
        restore(BACKUP, DIR)
    }
    rs()?;

    info!("CASE A: STANDALONE");

    info!("\tcase A.I: normal operation, file already exists");
    let pra1: PathBuf = check_or_download_standalone(Path::new(p2a), SOURCE)?;
    assert_eq!(Path::new(p2a).canonicalize()?, pra1);
    file_equal_text(p1, p2a);

    info!("\tcase A.II: normal operation, file does not already exist");
    let pra2: PathBuf = check_or_download_standalone(Path::new(pt1a), SOURCE)?;
    assert_eq!(Path::new(pt1a).canonicalize()?, pra2);
    file_equal_text(p3, pt1a);

    info!("\tcase A.III: normal operation, neither file nor parent already exist");
    let pra3: PathBuf = check_or_download_standalone(Path::new(pt2a), SOURCE)?;
    assert_eq!(Path::new(pt2a).canonicalize()?, pra3);
    file_equal_text(p3, pt2a);

    info!("CASE B: CLIENT");
    let cli = Client::new();

    info!("\tcase B.I: normal operation, file already exists");
    let prb1: PathBuf = check_or_download_client(Path::new(p2b), SOURCE, &cli)?;
    assert_eq!(Path::new(p2b).canonicalize()?, prb1);
    file_equal_text(p1, p2b);

    info!("\tcase B.II: normal operation, file does not already exist");
    let prb2: PathBuf = check_or_download_client(Path::new(pt1b), SOURCE, &cli)?;
    assert_eq!(Path::new(pt1b).canonicalize()?, prb2);
    file_equal_text(p3, pt1b);

    info!("\tcase A.III: normal operation, neither file nor parent already exist");
    let prb3: PathBuf = check_or_download_client(Path::new(pt2b), SOURCE, &cli)?;
    assert_eq!(Path::new(pt2b).canonicalize()?, prb3);
    file_equal_text(p3, pt2b);

    Ok(())
}
