//! contains utilities for the automation of application of EXIF data from Crown and Flint onto
//! images via exiftool

// imports
use clap::{Args, ArgAction};
use log::{error, info, debug, trace};
use std::process::Command;
use std::path::PathBuf;

// REGEX TO FIND EXTENSION
// format!("(?<=\"SourceFile\": \"{}[0-9][0-9]\\.)[a-zA-Z]*(?=\")", prefix);
// REGEX TO FIND PREFIX
// "(?<=\"SourceFile\": \")[^0-9]*(?=[0-9]+\\.[a-zA-Z]*\")"


/// Makes a batch of exif substitutions. Default operation: Operate on cwd.
#[derive(Args, Debug)]
pub struct ExifBatch {
    /// type to process?
    /// recursive directories?
    #[arg(short, long, default_value_t = false, action = ArgAction::SetTrue)]
    recurse: bool,
    /// hidden files?
    #[arg(long, default_value_t = false, action = ArgAction::SetTrue)]
    hidden: bool,
    /// directory to process. Default: cwd.
    dir: Option<PathBuf>,
}
