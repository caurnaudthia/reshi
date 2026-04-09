//! hidden executables to test the function of code in this project.

// extern imports
use clap::{Args, ArgAction};
use std::path::{PathBuf};

// intern imports
use crate::executable::Executable;
use crate::util::DynResult;
use crate::util::string::{pad_by_max};
use crate::util::file_ops::{match_files, sed, grep_all, grep_one};

/// Pads a number given a range
#[derive(Args, Debug)]
pub struct Pad{
    /// desired value to pad
    val: usize,
    /// maximum number in the range to be padded.
    max: usize,
}
impl Executable for Pad{
    fn exec(&self) -> DynResult<()> {
        println!("{}", pad_by_max(self.val, self.max)?);
        Ok(())
    }
    fn display(&self) -> &str {
        return "pad";
    }
}

/// greps cwd for a given pattern and returns count
#[derive(Args, Debug)]
pub struct Count{
    /// pattern to match.
    pattern: String,
    /// directory to scan. Default: cwd.
    dest: Option<PathBuf>,
    /// recurse?
    #[arg(short, long, default_value_t = false, action = clap::ArgAction::SetTrue)]
    recurse: bool,
}

impl Executable for Count{
    fn exec(&self) -> DynResult<()> {
        let path: PathBuf;
        let cwd: PathBuf = std::env::current_dir().unwrap();
        if let Some(buf) = &self.dest {
            path = buf.clone();
        } else {
            path = cwd;
        }
        println!("{}", match_files(path.as_path(), self.pattern.as_str(), self.recurse, false).len());
        Ok(())
    }
    fn display(&self) -> &str { return "count"; }
}

/// greps cwd for a given pattern and prints all
#[derive(Args, Debug)]
pub struct Match{
    /// pattern to match.
    pattern: String,
    /// directory to scan. Default: cwd.
    dest: Option<PathBuf>,
    /// recurse?
    #[arg(short, long, default_value_t = false, action = clap::ArgAction::SetTrue)]
    recurse: bool,
}
impl Executable for Match {
    fn exec(&self) -> DynResult<()> {
        let path: PathBuf;
        let cwd: PathBuf = std::env::current_dir().unwrap();
        if let Some(buf) = &self.dest {
            path = buf.clone();
        } else {
            path = cwd;
        }
        for mat in match_files(path.as_path(), self.pattern.as_str(), self.recurse, false) {
            println!("{}", mat?.file_name().to_str().unwrap());
        }
        Ok(())
    }
    fn display(&self) -> &str { return "match"; }
}

/// seds a given file
#[derive(Args, Debug)]
pub struct Sed{
    /// file to target
    target: PathBuf,
    /// pattern to match
    pattern: String,
    /// replacement
    replacement: String,
}
impl Executable for Sed {
    fn exec(&self) -> DynResult<()> {
        sed(&self.target.as_path(), &self.pattern.as_str(), &self.replacement.as_str())?;
        Ok(())
    }
    fn display(&self) -> &str { return "sed"; }
}

/// greps a given file for all matches
#[derive(Args, Debug)]
pub struct Grep{
    #[arg(short, long, default_value_t = true, action = ArgAction::SetFalse)]
    mode_all: bool,
    /// file to target
    target: PathBuf,
    /// pattern to match
    pattern: String, 
}
impl Executable for Grep {
    fn exec(&self) -> DynResult<()> {
        if self.mode_all {
            println!("{:?}", grep_all(&self.target.as_path(), &self.pattern.as_str())?)
        } else {
            println!("{:?}", grep_one(&self.target.as_path(), &self.pattern.as_str())?)
        }
        Ok(())
    }
    fn display(&self) -> &str { return "grep"; }
}

