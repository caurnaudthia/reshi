//! Utility module for this cli project, supermodule for all utilies and home of static code for
//! reuse within said utilities.

// list of general imports
use log::{error, debug, trace};
use std::error::Error;

// list of submodules
pub mod debug_utilities;
pub mod hugin;
pub mod exif;

/// An alias for a dynamic error of any type
pub type DynResult<T> = Result<T, Box<dyn Error>>;

/// A trait representing an executable utility that derives clap::Args.
/// 
/// # Example implementation as follows:
/// Suppose the following is in a submodule of `utilities`:
/// ```rust
/// #[derive(Args)]
/// pub struct example {
///     /// explanation of argument
///     #[arg(short, long)]
///     example: String,
/// }
/// impl super::Utility for example {
///     fn exec(&self) -> super::DynResult<()> {
///         ...
///     }
///     fn display(&self) -> &str { return "example"; } 
/// }
/// ```
pub trait Utility {
    /// An abstract function to be implemented by implementations of trait utility that represents
    /// its function. Default implementation does nothing.
    /// # Arguments
    /// * `&mut self` -- mutable reference to the implementing struct itself.
    /// Returns void but throws an error.
    fn exec(&self) -> DynResult<()> { Ok(()) }
    fn display(&self) -> &str { return ""; }
}

// string utilities

/// calculates the length of a positive integer as a string.
/// #  Arguments
/// * `inp` - `usize` - positive integer as input.
/// # Returns
/// * `usize` - the length of `inp` as a string.
/// # Example:
/// ```rust
/// let ex: usize = int_length(43) // -> ex = 2
/// ```
fn int_length(inp: usize) -> usize {
    trace!("int_length({inp}) run!");
    return (inp as f32).log10().floor() as usize + 1;
}
#[test]
fn test_int_length() {
    assert_eq!(int_length(112344), 6);
}

/// pads a positive integer to the given length. Throws an error if an invalid length is
/// encountered.
/// # Arguments
/// * `val` - `usize` - positive integer to pad.
/// * `len` - `usize` - positive integer greater than or equal to in length to `val` to pad `val` to.
/// # Returns:
/// * `Result<String, &'static str>` - a `Result` that contains either the padded string or a str literal error.
/// # Example:
/// ```rust
/// let ex: String = pad_by_length(12, 4)?; // -> ex = "0012"
/// ```
fn pad_by_length(val: usize, len: usize) -> Result<String, &'static str> {
    debug!("Finding padding length: val: {val}, len: {len}.");
    let val_digits: usize = int_length(val);
    debug!("int_length(val) => {val_digits}");
    if val_digits > len { 
        error!("val ({val}) is longer than len ({len})");
        return Err::<String, &'static str>("length mismatch."); 
    }

    let mut out: String = String::new();
    let padding: usize = len - val_digits;
    debug!("padding with {padding} 0s.");
    
    for i in 1..=padding {
        trace!("adding 0 number {i}...");
        out.push('0');
    }

    debug!("padding complete: prefix: {out}");
    out.push_str(&val.to_string());
    Ok(out)
}
#[test]
fn test_pad_length() {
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

/// pads a positive integer to the given range. Throws an error if an invalid range is
/// encountered.
///
/// # Arguments
/// * `val` - `usize` - positive integer to pad.
/// * `max` - 'usize' - positive integer >= `val` to specify the maximum length and also where to
/// pad to.
///
/// # Returns:
/// * `Result<String, &'static str>` - a `Result` that contains either the padded string or a str
/// literal error.
///
/// # Example:
/// ```rust
/// let ex: String = pad_by_max(12, 999)?; // -> ex = "012"
/// ```
fn pad_by_max(val: usize, max: usize) -> Result<String, &'static str> {
    debug!("Finding difference in length to pad: val: {val}, max: {max}.");
    let padding: isize = int_length(max) as isize - int_length(val) as isize;
    if padding < 0 || val > max {
        error!("val ({val}) is out of bounds [0, {max}]");
        return Err::<String, &'static str>("target out of bounds.");
    } 
    let mut out: String = String::new();
    debug!("padding with {padding} 0s.");

    for i in 1..=padding {
        trace!("adding 0 number {i}...");
        out.push('0');
    }

    debug!("padding complete: prefix: {out}");
    out.push_str(&val.to_string());
    Ok(out)
}
#[test]
fn test_pad_max() {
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

// File Utilities

// specific imports
use regex::Regex;
use ruplacer::{Console, FilePatcher, Query};
use walkdir::{WalkDir, DirEntry,};
use std::path::PathBuf;

/// recursively searches a directory via [`Regex`] with `pattern`. Configured by arguments passed
/// to it.
/// # Arguments
/// - `dir` - [`PathBuf`] - the directory to parse
/// - `pattern` - `&str` - the string regex pattern
/// - `recurse` - `bool` - shall the function recursively search the directory?
/// - `hidden` - `bool` - shall the function **not** ignore dot-prefixed files and folders?
/// # Returns
/// - `Vec<Result<DirEntry, walkdir::Error>>` - a [`Vec`] of [`Result`]s that each contain a
/// potential matching path.
/// # Example
/// for a directory `dir` corresponding to the following tree: `{a.x, b.y, 1.x, c.x, b/{aa.x} .c/{d.x}, .a.x}`:
/// ```rust
/// let matches = match_files(dir, r"[a-z]+\.x", true, false); // -> matches = [a.x, c.x, b/aa.x]
/// ```
fn match_files(dir: PathBuf, pattern: &str, recurse: bool, hidden: bool) -> 
Vec<Result<DirEntry, walkdir::Error>> {
    let re: Regex = Regex::new(pattern).unwrap();
    let mut wd: WalkDir = WalkDir::new(dir.as_path()).min_depth(1);
    if !recurse {wd = wd.max_depth(1)}
    return wd.into_iter()
        .filter_entry(move |entry: &DirEntry| {
            let filename: &str = entry.file_name().to_str().unwrap();
            debug!("filtering {}...", filename);
            let is_unhidden: bool = !hidden || !entry.file_name()
                .to_str()
                .map(|s| s.starts_with("."))
                .unwrap_or(false);
            trace!("\tis not a hidden file if relevant: {is_unhidden}");
            let is_directory: bool = entry.metadata().unwrap().is_dir();
            trace!("\tis it a directory: {is_directory}");
            if is_unhidden && is_directory { 
                debug!("\tskipping other logic to maintain recursion.");
                return true 
            }
            let matched_regex: bool = re.captures(filename).is_some();
            trace!("\tmatched regex: {matched_regex}");
            return is_unhidden && matched_regex;
        })
        .collect::<Vec<_>>() // collapse iterator to form vector with matches and directories
        .into_iter() // generate new iterator
        .filter(|e| {
            let entry: &DirEntry = e.as_ref().unwrap();
            debug!("filtering {:#?}...", entry);
            return entry.metadata().unwrap().is_file();
        })
        .collect::<Vec<_>>(); // collapse iterator to vec for posting
}

fn sed(target: PathBuf, pattern: &str, replacement: &str) -> DynResult<()> {
    let query: Query = Query::regex(Regex::new(pattern).unwrap(), replacement);
    let console: Console = Console::new();
    let rp: FilePatcher = FilePatcher::new(&console, &target, &query).unwrap().unwrap();
    return Ok(rp.run()?);
}

/// gets the current working directory as a [`PathBuf`]
fn get_cwd() -> PathBuf {
    return std::env::current_dir().unwrap();

}
