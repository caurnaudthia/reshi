//! file operation helper functions for the project

// list of general imports
// < logging >
use log::{info, error, debug, trace};
use std::error::Error;
// < filesystem >
use std::fs::{File, create_dir_all};
use std::path::{PathBuf, Path};
// < io >
use std::io::{prelude::*, BufReader, BufWriter};
use zip::{ZipArchive, read::ZipFile};
// < networking and synchronization >
use reqwest::{Client};
use bytes::Bytes;
use tokio::runtime::Runtime;
// < search >
use fancy_regex::Regex;
use walkdir::{WalkDir, DirEntry,};

// list of internal imports
use super::DynResult;

// ------------- CODE BEGINS HERE --------- 

// <<<<<< selection and replacement >>>>>>

/// searches a file for the first occurence of a [`Regex`](`fancy_regex::Regex`).
/// # Arguments
/// - `target` - [`&Path`](`Path`) - the file to parse
/// - `pattern` - `&str` - the string regex pattern
/// # Returns
/// - `Result<String>` - The first occurrence of `pattern`, if found.
pub fn grep_one(target: &Path, pattern: &str) -> DynResult<String> {
    debug!("--------------grep_one({target:?}, {pattern})---------------");
    let re: Regex = Regex::new(pattern)?;

    debug!("entering file {target:#?} with read capabilities...");
    let mut out: String = String::new();
    let mut found: bool = false;
    buffered_read(File::open(target)?, |line| {
        trace!("{}", &line);
        if !found && let Some(l) = re.find(line)? {
            out = String::from(l.as_str());
            trace!("\tmatch: {{ {out} }}");
            found = true;
        }
        Ok(())
    })?;
    if !found { return Err("no matches found.".into()); }
    Ok(out)
}

/// searches a file for all occurences of a [`Regex`](`fancy_regex::Regex`).
/// # Arguments
/// - `target` - [`&Path`](`Path`) - the file to parse
/// - `pattern` - `&str` - the string regex pattern
/// # Returns
/// - `Result<Vec<String>>` - The all occurrences of `pattern`, if found.
pub fn grep_all(target: &Path, pattern: &str) -> DynResult<Vec<String>> {
    debug!("--------------grep_all({target:?}, {pattern})---------------");
    let re: Regex = Regex::new(pattern)?;

    debug!("entering file {target:#?} with read capabilities...");
    let mut out: Vec<String> = Vec::new();
    buffered_read(File::open(target)?, |line| {
        trace!("{}", &line);
        if re.is_match(line)? {
            for mat in re.find_iter(line) {
                let match_str: &str = mat?.as_str();
                trace!("\tmatch: {{ {match_str} }}");
                out.push(String::from(match_str));
            }
        }
        Ok(())
    })?;

    if out.is_empty() { return Err::<Vec<String>, Box<dyn Error>>("no matches found.".into()) }
    Ok(out)
}

/// replaces text within a given file using a specific pattern. Scope is always global.
/// # Arguments
/// - `target` - [`&Path`](`Path`) - the file to parse
/// - `pattern` - `&str` - the string regex pattern
/// - `replacement` - `&str` - the text to replace any matches
/// # Returns
/// - `DynResult<()>` - `Ok(())` if success, `Err(..)` if not.
/// # Example
/// for a file `example.txt` that contains a line `"this is the old text"`
/// ```rust,ignore
/// let _ = sed(PathBuf::from("example.txt"), "old", "new"); // -> should replace old with new,
///                                                           // giving "this is the new text"
/// ```
pub fn sed(target: &Path, pattern: &str, replacement: &str) -> DynResult<PathBuf> {
    debug!("-------------------sed({target:?}, {pattern:?}, {replacement:?})------------------");
    let re: Regex = Regex::new(pattern)?;
    debug!("opening file {target:#?} with read capabilities...");
    let mut r: BufReader<File> = BufReader::new(File::open(target)?);
    let mut line: String = String::new();

    let mut new_contents: Vec<String> = Vec::new();
    let mut replacement_count: usize = 0;


    debug!("entering file {target:#?}...");
    while r.read_line(&mut line)? != 0 {
        let linestr: &str = line.as_str();
        replacement_count += re.find_iter(linestr).count();
        new_contents.push(re.replace_all(linestr, replacement).to_string());
        trace!("\t{line} ->\t {:#?}\t|\tReplaced: {replacement_count}", new_contents.last());
        line.clear();
    }

    debug!("finished reading... opening file {target:#?} with write capabilities...");
    let mut w: BufWriter<File> = BufWriter::new(File::create(target)?);
    for line in new_contents {
        trace!("\t{line}");
        write!(w, "{line}")?;
    }
    debug!("finished writing... flushing...");
    w.flush()?;
    debug!("completed!");

    info!("found and replaced {replacement_count} {} of {pattern}", if replacement_count == 1 {"instance"} else {"instances"});
    Ok(PathBuf::from(target))
}

// <<<<<< file search and io >>>>>>

/// performs a buffered read on a given [`Read`] object. Analagous to calling `filter()` on an [`Iterator`].
/// # Arguments
/// - `read_object` - `impl `[`Read`] - the object to read. Usually some sort of [`File`].
/// - `action` - `FnMut(&String) -> DynResult<()>` - action to perform on each item wtihin the `read_object`
/// # Returns
/// - `DynResult<()>` - success or failure.
/// # Example
/// ```rust,ignore
/// buffered_read(File::open(example_file_path)?, |line| {println!("{}", line)})?;
/// ```
pub fn buffered_read<F: FnMut(&String) -> DynResult<()>>(read_object: impl Read, mut action: F) -> DynResult<()> {
    let mut r = BufReader::new(read_object);
    let mut l = String::new();

    while r.read_line(&mut l)? != 0 {
        action(&l)?;
        l.clear();
    }

    Ok(())
}

/// recursively searches a directory via [`Regex`] with `pattern`. Configured by arguments passed
/// to it.
/// # Arguments
/// - `dir` - `&`[`Path`] - the directory to parse
/// - `pattern` - `&str` - the string regex pattern
/// - `recurse` - `bool` - shall the function recursively search the directory?
/// - `hidden` - `bool` - shall the function **not** ignore dot-prefixed files and folders?
/// # Returns
/// - `Result<Vec<Result<DirEntry, walkdir::Error>>>` - a [`Vec`] of [`Result`]s that each contain a
///   potential matching path.
/// # Example
/// for a directory `dir` corresponding to the following tree: `{a.x, b.y, 1.x, c.x, b/{aa.x} .c/{d.x}, .a.x}`:
/// ```rust,ignore
/// let matches = match_files(dir, r"[a-z]+\.x", true, false); // -> matches = [a.x, c.x, b/aa.x]
/// ```
pub fn match_files(dir: &Path, pattern: &str, recurse: bool, hidden: bool) -> 
DynResult<Vec<Result<DirEntry, walkdir::Error>>> {
    debug!("---------------------match_files({dir:?}. {pattern}, {recurse}, {hidden})---------------------");
    let re: Regex = Regex::new(pattern)?;
    let mut wd: WalkDir = WalkDir::new(dir).min_depth(1);
    if !recurse {wd = wd.max_depth(1)}
    Ok(wd.into_iter()
        .filter_entry(move |entry: &DirEntry| {
            if let Some(filename) = entry.file_name().to_str() {
                debug!("filtering {filename}...");
                let is_valid_hide_status: bool = !hidden || !entry.file_name()
                    .to_str()
                    .is_some_and(|name| name.starts_with('.'));
                trace!("\tis not a hidden file if relevant: {is_valid_hide_status}");
                if let Ok(metadata) = entry.metadata() {
                    let is_directory: bool = metadata.is_dir();
                    trace!("\tis it a directory? {is_directory}");
                    if is_valid_hide_status && is_directory { 
                        debug!("\tskipping other logic to maintain recursion.");
                        return true;
                    }
                }
                let matched_regex: bool = re.is_match(filename).unwrap_or(false);
                trace!("\tmatched regex: {matched_regex}");

                return is_valid_hide_status && matched_regex;
            }
            debug!("failed to convert filename to string");
            false 
        })
        .collect::<Vec<_>>() // collapse iterator to form vector with matches and directories
            .into_iter() // generate new iterator
            .filter(|e| {
                if let Ok(entry) = e.as_ref() {
                    debug!("filtering {entry:#?}...");
                    if let Ok(metadata) = entry.metadata() {
                        return metadata.is_file();
                    }
                }
                false
        })
        .collect::<Vec<_>>()) // collapse iterator to vec for posting
}

/// extricate a single file from a zipped directory and write it to its parent directory
/// Arguments
/// `archive` - `&`[`Path`] - archive to extricate from
/// `target` - `&str` - path within zip to search
/// `overwrite` - `bool` - whether to overwrite any duplicates or not.
pub fn snipe_file(archive: &Path, target: &str, overwrite: bool) -> DynResult<PathBuf> {
    debug!("-----------------snipe_file({archive:?}, {target}, {overwrite})-----------------");
    trace!("acquiring parent directory to file \"{archive:?}\"...");
    let archiv_abs: &PathBuf = &archive.canonicalize()?;
    let parent: &Path;
    // check for existence of a parent
    if let Some(par) = archiv_abs.parent() {
        parent = par;
    } else {
        error!("Archive {archiv_abs:?} has no parent.");
        return Err("archive no parent dir".into());
    }
    let dest_path: PathBuf;
    if let Some(target_name) = Path::new(target).file_name() {
        dest_path = parent.join(target_name);
    } else {
        error!("target does not have a valid filename.");
        return Err("invalid target filename".into());
    }
    debug!("acquired final destination candidate \"{dest_path:?}\"");

    debug!("attempting to read zipfile \"{archive:?}\"...");
    let zf: File = File::open(archive)?;
    let mut archiv: ZipArchive<File> = ZipArchive::new(zf)?;

    debug!("attempting to search for target file \"{target}\"..."); 
    let crosshair: ZipFile<File> = match archiv.by_name(target) {
        Ok(file) => file,
        Err(e) => {
            error!("File \"{target}\" not found in archive.");
            return Err(e.into());
        }
    };

    debug!("opening buffers for crosshair \"{target}\" and bullseye file \"{dest_path:?}\"...");
    let bullseye: File = match File::create_new(&dest_path) {
        Ok(file) => file,
        Err(e) => {
            if overwrite {
                File::create(&dest_path)?
            } else {
                error!("File \"{dest_path:?}\" already exists and overwrite is disabled!");
                return Err(e.into());
            }
        }
    };

    let mut w: BufWriter<File> = BufWriter::new(bullseye);
    debug!("reading from crosshair and writing to bullseye...");
    buffered_read(crosshair, |line| {
        write!(w, "{line}")?;
        Ok(())
    })?;
    debug!("operation complete; flushing write buffer...");
    w.flush()?;
    
    info!("complete success!");
    Ok(dest_path)
}

/// TODO write docs
/// convenience function for writing an asynchronous getter request to a set of bytes.
#[inline]
fn await_bytes<T: AsyncFnOnce() -> reqwest::Result<Bytes>>(requestor: T) -> reqwest::Result<Bytes> {
    let rt = Runtime::new().unwrap();
    rt.block_on(requestor())
}

/// checks a given path to see if it exists, otherwise downloads it from a given source file,
/// recursively creating directories as necessary. This one only goes once
/// # Arguments
/// - `target` - [`&Path`](`Path`) - a borrowed reference to the file to parse.
/// - `source` - `&str` - download URL for the file in question
/// # Returns
/// - `Result<PathBuf>` - if successful, a canonicalized [`PathBuf`] pointing to the resultant file. Otherwise
///   `Err`.
#[allow(dead_code)] // TEMP
pub fn check_or_download_standalone(target: &Path, source: &str) -> DynResult<PathBuf> {
    debug!("--------check_or_download_standalone({target:#?}, {source:?})--------");
    debug!("checking if {target:?} exists...");
    if target.exists() && target.is_file() {
        Ok(target.canonicalize()?)
    } else {
        debug!("checking parent directory...");
        if let Some(parent_dir) = target.parent() {
            debug!("parent: {parent_dir:?}");
            if parent_dir.exists() { trace!("parent already exists...") }
            else { trace!("creating parent:"); create_dir_all(parent_dir)?; }
            debug!("making HTTP request...");
            let response: Bytes = await_bytes(async || -> reqwest::Result<Bytes> {
                reqwest::get(source).await?.bytes().await
            })?;
            debug!("request successful.");
            debug!("attempting to write to file {target:?}...");
            let mut target_f: File = File::create(target)?;
            target_f.write_all(&response)?;
            debug!("writing successful. attempting to canonicalize {target:?}...");
            let target_canonical: PathBuf = target.canonicalize()?;
            debug!("complete. returning {target_canonical:?}...");
            Ok(target_canonical)
        } else {
            error!("unable to generate parent directory of {target:?}!");
            Err("parent not found.".into())
        }
    }
}

/// checks a given path to see if it exists, otherwise downloads it from a given source file,
/// recursively creating directories as necessary. This one uses an existing [`reqwest::Client`].
/// # Arguments
/// - `target` - [`&Path`](`Path`) - a borrowed reference to the file to parse.
/// - `source` - `&str` - download URL for the file in question
/// - `client` - [`&Client`](`Client`) - [`reqwest`] HTTP client to parse.
/// # Returns
/// - `Result<PathBuf>` - if successful, a canonicalized [`PathBuf`] pointing to the resultant file. Otherwise
///   `Err`.
#[allow(dead_code)]
pub fn check_or_download_client(target: &Path, source: &str, client: &Client) -> DynResult<PathBuf> {
    debug!("--------check_or_download_client({target:#?}, {source:?}, client)--------");
    debug!("checking if {target:?} exists...");
    if target.exists() && target.is_file() {
        Ok(target.canonicalize()?)
    } else {
        debug!("checking parent directory...");
        if let Some(parent_dir) = target.parent() {
            debug!("parent: {parent_dir:?}");
            if parent_dir.exists() { trace!("parent already exists...") }
            else { trace!("creating parent:"); create_dir_all(parent_dir)?; }
            debug!("making HTTP request...");
            let response: Bytes = await_bytes(async || -> reqwest::Result<Bytes> {
                client.get(source).send().await?.bytes().await
            })?;
            debug!("request successful.");
            debug!("attempting to write to file {target:?}...");
            let mut target_f: File = File::create(target)?;
            target_f.write_all(&response)?;
            debug!("writing successful. attempting to canonicalize {target:?}...");
            let target_canonical: PathBuf = target.canonicalize()?;
            debug!("complete. returning {target_canonical:?}...");
            Ok(target_canonical)
        } else {
            error!("unable to generate parent directory of {target:?}!");
            Err("parent not found.".into())
        }
    }
}

/// gets the current working directory as a [`PathBuf`];
/// # Returns
/// - [`PathBuf`] - the current directory as an owned [`PathBuf`].
/// # Panics
/// If there is no valid cwd.
#[must_use]
#[inline]
pub fn get_cwd() -> PathBuf {
    std::env::current_dir().unwrap()
}
