//! Utility module for this cli project, supermodule for all utilies and home of static code for
//! reuse within said utilities.

// list of imports
// use ignore::{WalkBuilder, DirEntry, Walk};
use walkdir::{WalkDir, IntoIter, DirEntry, FilterEntry,};
use regex::Regex;
use log::{error, debug, trace};
use std::error::Error;
use std::path::PathBuf;

// list of submodules
pub mod misc;
pub mod hugin;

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

/// Wrapper for [`walkdir`] that uses [`regex`] to match a filetree for a given pattern.
/// Values of this type are constructed using [`RegexWalk::new`] and implement [`Iterator`]
/// # Usage example
/// ```rust
/// for pat in RegexWalk::new("~/test", "example", true, true) {
///     // DO SOMETHING...
/// }
/// ```
struct RegexWalk {
    it: FilterEntry<IntoIter, Box<dyn FnMut(&DirEntry) -> bool>>,
}
impl Iterator for RegexWalk {
    type Item = DynResult<DirEntry>;
    /// Advances the iterator and returns the next value.
    /// # Errors
    /// If the parent iterator 
    fn next(&mut self) -> Option<Self::Item> {
        return Some(Ok(self.it.next()?.unwrap()));
    }
}
impl RegexWalk {
    /// Constructor for [`RegexWalk`].
    /// # Arguments
    /// * `dir` - `&Path` - directory to grep
    /// * `pattern` - `&str` - the regex to match
    /// * `recurse` - `bool` - recursevely search directory?
    /// * `hidden` - `bool` - count hidden files?
    fn new(dir: &PathBuf, pattern: &str, recurse: bool, hidden: bool) -> Self {
        let re: Regex = Regex::new(pattern).unwrap();
        return Self {
            it: WalkDir::new(dir.as_path())
                .max_depth(if recurse {usize::MAX} else {0})
                .into_iter()
                .filter_entry(Box::new(move |entry: &DirEntry| {
                    return re.captures(entry.file_name().to_str().unwrap()).is_some()
                        && if !hidden {
                            !entry.file_name()
                                .to_str()
                                .map(|s| s.starts_with("."))
                                .unwrap_or(false)
                        } else { true };
                }))
        }
    }
}

/// gets the current working directory
fn get_cwd() -> PathBuf {
    return std::env::current_dir().unwrap();

}
