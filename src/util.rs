//! Utility module for this cli project, supermodule for all utilies and home of static code for
//! reuse within said utilities.

// list of general imports
use log::{info, error, debug, trace};
use std::error::Error;
use std::process::Child;
use std::collections::HashMap;
use std::path::{PathBuf,Path};

// list of submodules
#[cfg(test)]
mod testing {
    mod test_util;
}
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
    /// * `&self` -- mutable reference to the implementing struct itself.
    /// Returns void but throws an error.
    fn exec(&self) -> DynResult<()> { Ok(()) }
    fn display(&self) -> &str { return ""; }
}

/// A struct that describes an executable trait.
pub struct ExecutableScript {
    /// the process associated with this file.
    process: Child,
    /// the script file associated with this script.
    script: PathBuf,
}

// string utilities

/// calculates the mode of a vector of strings.
/// # Arguments
/// * `v` - `&[String]` - vector slice of [`String`]s.
/// # Returns
/// * [`String`] - the mode of the vector slice.
/// # Example:
/// ```rust
/// let mode: String = mode_string_vec(["test", "test", "one"]) // -> "test"
/// ```
fn mode_string_vec(v: &[String]) -> String {
    let mut modes: HashMap<String, usize> = HashMap::new();
    for i in v {
        let count = modes.entry(String::from(i)).or_insert(0 as usize);
        *count += 1;
    }
    let mut max_count: usize = 0;
    let mut max_val: String = String::new();
    for (v, count) in modes.iter() {
        if count > &max_count {
            debug!("\tmax_count {max_count} => {count}");
            max_count = count.clone();
            max_val = v.to_string();
        }
    }
    return String::from(max_val);
}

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
#[allow(dead_code)]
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

// Selection Utilities
use fancy_regex::Regex;
use std::fs::{File, remove_file};
use std::io::{prelude::*, BufReader, BufWriter};

fn grep_one(target: &Path, pattern: &str) -> DynResult<String> {
    debug!("--------------grep_one({target:?}, {pattern})---------------");
    let re: Regex = Regex::new(pattern).unwrap();

    debug!("entering file {target:#?} with read capabilities...");
    let mut out: String = String::new();
    let mut found: bool = false;
    buffered_read(File::open(target)?, |line| {
        trace!("{}", &line);
        if re.is_match(&line)? && !found {
            out = String::from(re.find(&line)?.unwrap().as_str());
            trace!("\tmatch: {{ {} }}", out);
            found = true;
        }
        Ok(())
    })?;
    if !found { return Err("no matches found.".into()); }
    Ok(out)
}

fn grep_all(target: &Path, pattern: &str) -> DynResult<Vec<String>> {
    debug!("--------------grep_all({target:?}, {pattern})---------------");
    let re: Regex = Regex::new(pattern).unwrap();

    debug!("entering file {target:#?} with read capabilities...");
    let mut out: Vec<String> = Vec::new();
    buffered_read(File::open(target)?, |line| {
        trace!("{}", &line);
        if re.is_match(&line)? {
            for mat in re.find_iter(&line) {
                let match_str: &str = mat.unwrap().as_str();
                trace!("\tmatch: {{ {} }}", match_str);
                out.push(String::from(match_str));
            }
        }
        Ok(())
    })?;

    if out.len() == 0 { return Err::<Vec<String>, Box<dyn Error>>("no matches found.".into()) }
    Ok(out)
}

/// replaces text within a given file using a specific pattern. Scope is always global.
/// # Arguments
/// - `target` - &[`Path`] - the file to parse
/// - `pattern` - `&str` - the string regex pattern
/// - `replacement` - `&str` - the text to replace any matches
/// # Returns
/// - `DynResult<()>` - `Ok(())` if success, `Err(..)` if not.
/// # Example
/// for a file `example.txt` that contains a line `"this is the old text"`
/// ```rust
/// let _ = sed(PathBuf::from("example.txt"), "old", "new"); // -> should replace old with new,
///                                                           // giving "this is the new text"
/// ```
fn sed(target: &Path, pattern: &str, replacement: &str) -> DynResult<PathBuf> {
    debug!("-------------------sed({target:?}, {pattern:?}, {replacement:?})------------------");
    let re: Regex = Regex::new(pattern).unwrap();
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
        trace!("\t{line} ->\t {}\t|\tReplaced: {replacement_count}", new_contents.get(new_contents.len() - 1).unwrap());
        line.clear();
    }

    debug!("finished reading... opening file {target:#?} with write capabilities...");
    let mut w: BufWriter<File> = BufWriter::new(File::create(target)?);
    for line in new_contents {
        trace!("\t{line}");
        write!(w, "{}", line)?;
    }
    debug!("finished writing... flushing...");
    w.flush()?;
    debug!("completed!");

    info!("found and replaced {replacement_count} {} of {pattern}", if replacement_count == 1 {"instance"} else {"instances"});
    return Ok(PathBuf::from(target));
}

// File Utilities
// specific imports
use walkdir::{WalkDir, DirEntry,};
use zip::{ZipArchive, read::ZipFile};

/// performs a buffered read on a given [`Read`] object. Analagous to calling `filter()` on an [`Iterator`].
/// # Arguments
/// - `read_object` - `impl `[`Read`] - the object to read. Usually some sort of [`File`].
/// - `action` - `FnMut(&String) -> DynResult<()>` - action to perform on each item wtihin the `read_object`
/// # Returns
/// - `DynResult<()>` - success or failure.
/// # Example
/// ```rust
/// buffered_read(File::open(example_file_path)?, |line| {println!("{}", line)})?;
/// ```
fn buffered_read<F: FnMut(&String) -> DynResult<()>>(read_object: impl Read, mut action: F) -> DynResult<()> {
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
/// - `Vec<Result<DirEntry, walkdir::Error>>` - a [`Vec`] of [`Result`]s that each contain a
/// potential matching path.
/// # Example
/// for a directory `dir` corresponding to the following tree: `{a.x, b.y, 1.x, c.x, b/{aa.x} .c/{d.x}, .a.x}`:
/// ```rust
/// let matches = match_files(dir, r"[a-z]+\.x", true, false); // -> matches = [a.x, c.x, b/aa.x]
/// ```
fn match_files(dir: &Path, pattern: &str, recurse: bool, hidden: bool) -> 
Vec<Result<DirEntry, walkdir::Error>> {
    let re: Regex = Regex::new(pattern).unwrap();
    let mut wd: WalkDir = WalkDir::new(dir).min_depth(1);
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
            let matched_regex: bool = re.is_match(filename).unwrap();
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

/// extricate a single file from a zipped directory and write it to its parent directory
/// Arguments
/// `archive` - `&`[`Path`] - archive to extricate from
/// `target` - `&str` - path within zip to search
/// `overwrite` - `bool` - whether to overwrite any duplicates or not.
fn snipe_file(archive: &Path, target: &str, overwrite: bool) -> DynResult<PathBuf> {
    trace!("acquiring parent directory to file \"{archive:?}\"...");
    let archiv_abs: &PathBuf = &archive.canonicalize()?;
    let parent: &Path = archiv_abs.parent().unwrap(); 
    let dest_path: PathBuf = parent.join(Path::new(target).file_name().unwrap());
    debug!("acquired final destination candidate \"{dest_path:?}\"");

    debug!("attempting to read zipfile \"{archive:?}\"...");
    let zf: File = File::open(archive)?;
    let mut archiv: ZipArchive<File> = ZipArchive::new(zf).unwrap();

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
                error!("File \"{:?}\" already exists and overwrite is disabled!", &dest_path);
                return Err(e.into());
            }
        }
    };

    let mut w: BufWriter<File> = BufWriter::new(bullseye);
    debug!("reading from crosshair and writing to bullseye...");
    buffered_read(crosshair, |line| {
        write!(w, "{}", line)?;
        Ok(())
    })?;
    debug!("operation complete; flushing write buffer...");
    w.flush()?;
    
    info!("complete success!");
    Ok(dest_path)
}

/// gets the current working directory as a [`PathBuf`]
fn get_cwd() -> PathBuf {
    return std::env::current_dir().unwrap();
}

// process functions

use std::process::Command;

fn await_children<F: Fn(Child) -> ()>(children: Vec<Child>, msg: &str, action: &F) -> DynResult<()> {
    for mut child in children {
        let _ = child.wait().expect(msg);
        action(child);
    }
    Ok(())
}

fn queue_script(scripts: &mut Vec<ExecutableScript>, script: &Path, msg: &str) -> DynResult<()> {
    scripts.push(ExecutableScript {
        process: Command::new(std::env::var("SHELL").unwrap())
            .arg(&script)
            .spawn()
            .expect(msg),
        script: PathBuf::from(script)
    });
    Ok(())
}

fn await_scripts<F: Fn(ExecutableScript) -> ()>(scripts: Vec<ExecutableScript>, msg: &str, action: &F) -> DynResult<()> {
    for mut script in scripts {
        let _ = script.process.wait().expect(msg);
        debug!("removing script at: {}..", &script.script.to_str().unwrap());
        remove_file(&script.script)?;
        action(script);
    }
    Ok(())
}
