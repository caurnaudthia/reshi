//! contains utilities for the automation of the Hugin panoramic software for my personal
//! photographic work.

// imports
use clap::{Args, Subcommand};
use log::{error, info, debug, trace};
use std::process::Command;
use std::path::{Path, PathBuf};
use walkdir::DirEntry;

// supermodule imports
use super::RegexWalk;

/// Makes a batch of hugin panoramas. Default operation: Operate on a range in format f[0-9]+\.pto.
#[derive(Args, Debug)]
pub struct HuginBatch {
    /// Processing mode. If unused, program presumes 
    #[command(subcommand)]
    mode: Option<HuginPaddingMode>,
    /// starting index. Default = 1. IGNORED IF MODE SPECIFIED
    #[arg(short, long, default_value_t = 1)]
    start: usize,
    /// endpoint. Default: autodetect by number of files matching `f[0-9]+\.pto`. MUST FIT IN LEN
    /// IF SPECIFIED. IGNORED IF MODE SPECIFIED.
    #[arg(short, long)]
    end: Option<usize>,
    /// pad length. Default: autodetect by length needed for number of files matching
    /// `f[0-9]+\.pto`. MUST FIT IN START IF SPECIFIED. IGNORED IF MODE SPECIFIED.
    #[arg(short, long)]
    len: Option<usize>,
    /// recursive directories?
    #[arg(short, long, default_value_t = false)]
    recurse: bool,
    /// hidden files?
    #[arg(long, default_value_t = false)]
    hidden: bool,
    /// directory to process. Default: cwd.
    dir: Option<PathBuf>,
}
/// Specifies the two modes of operation for `HuginBatch`.
#[derive(Subcommand, Debug)]
enum HuginPaddingMode {
    /// Operate on a range
    Range(RangeArgs),
    All,
}
/// Mode of hugin batch operation that operates on a range in format f[0-9]+\.pto.
#[derive(Args, Debug)]
struct RangeArgs {
    /// starting index. Default = 1. MUST FIT IN LEN AND END IF SPECIFIED.
    #[arg(short, long, default_value_t = 1)]
    start: usize,
    /// ending index. Default: autodetect by number of files matching `f[0-9]+\.pto`. MUST FIT IN
    /// LEN IF SPECIFIED.
    #[arg(short, long)]
    end: Option<usize>,
    /// pad length. Default: autodetect by length needed for number of files matching
    /// `f[0-9]+\.pto`. MUST FIT START IF SPECIFIED.
    #[arg(short, long)]
    len: Option<usize>,
}
impl super::Utility for HuginBatch {
    /// executes this utility.
    fn exec(&self) -> super::DynResult<()> {
        info!("Welcome to HuginBatch");
        trace!("Running on {self:#?}");
        debug!("Processing running mode");
        let opt: &HuginPaddingMode;
        let passthrough: HuginPaddingMode;
        if let Some(mode) = &self.mode {
            opt = mode;
        } else {
            passthrough = HuginPaddingMode::Range(RangeArgs {
                start: self.start,
                end: self.end,
                len: self.len,
            });
            opt = &passthrough;
        }
        debug!("Process complete, mode: {opt:#?}");
        let dir: PathBuf = self.dir.clone().unwrap_or(super::get_cwd());
        debug!("Parsed working directory: {dir:#?}");
        /// executes `hugin-executor` on a given file by its file stem
        /// # Arguments
        /// * `file` - `&Path` - target path
        /// # Returns
        /// - super::DynResult<()> - void or error
        fn execute_file(file: &Path) -> super::DynResult<()> {
            Command::new("hugin-executor")
                .arg("-s")
                .arg("-p")
                .arg(file.file_stem().unwrap())
                .arg(file)
                .spawn()?;
            Ok(())
        }
        match &opt {
            HuginPaddingMode::Range(args) => {
                info!("Mode: Range");
                // which function to use for padding.
                let pad_by_length: bool = args.len.is_some();
                // final list of files for addition
                let mut filelist: Vec<PathBuf> = Vec::new();

                /// internal function for detecting and validating f[0-9]+\.pto endpoint
                /// # Arguments
                /// * `start` - `usize` - start point for range validation
                /// * `end` - `Option<usize>` - optional argument to unwrap
                /// * `dir` - `PathBuf` - path to search if needed
                /// * `filter` - `fn(usize) -> bool` - a closure for endpoint validation failure
                /// cases.
                /// * `addtl_msg` - `Option<String>` - accepts an additional message to append for
                /// errors
                /// # Returns
                /// *Result<usize, &'static str>` - either a result or an error message
                fn autodetect_endpoint(start: usize, end: Option<usize>, dir: PathBuf, 
                    recurse: bool, hidden: bool,
                    filter: &dyn Fn(usize) -> bool, 
                    addtl_msg: String) -> Result<usize, &'static str> {
                    let out: usize = end.unwrap_or(RegexWalk::new(&dir, r"f[0-9]+\.pto", recurse, hidden).count());
                    debug!("endpoint defined? {}", if end.is_some() { format!("yes! it is: {out}") } else { format!("no! it was detected to be: {out}") });
                    if out < start || filter(out) {
                        error!("Endpoint {out} out of bounds for range with start {start} {}", addtl_msg);
                        return Err("endpoint out of bounds.");
                    }
                    Ok(0)
                }

                debug!("padding by length? {}", pad_by_length);
                if pad_by_length {
                    debug!("\tyes!");
                    let len = args.len.unwrap();
                    let end: usize = autodetect_endpoint(args.start, args.end, dir, 
                        self.recurse, self.hidden,
                        &move |x: usize| return super::int_length(x) > len, 
                        format!(" and pad length {len}"))?;
                    let len = args.len.unwrap();
                    debug!("adding to filelist...");
                    for i in args.start..=end {
                        let add_str: String = format!("f{}.pto", super::pad_by_length(i, len)?);
                        trace!("\tadding \"{add_str}\"...");
                        filelist.push(PathBuf::from(add_str));
                    }
                    debug!("\tdone!");
                } else {
                    debug!("\tno!");
                    let end: usize = autodetect_endpoint(args.start, args.end, dir, 
                        self.recurse, self.hidden,
                        &|_| false, 
                        String::new())?;
                    debug!("adding to filelist...");
                    for i in args.start..=end {
                        let add_str: String = format!("f{}.pto", super::pad_by_max(i, end)?);
                        trace!("\tadding \"{add_str}\"...");
                        filelist.push(PathBuf::from(add_str));
                    }
                    debug!("\tdone!");
                }
                for file in filelist { 
                    debug!("executing {file:#?}");
                    let _ = execute_file(file.as_path())?; 
                }
            }, 
            HuginPaddingMode::All => {
                info!("Mode: All");
                for entry in RegexWalk::new(&dir, r"*\.pto", self.recurse, self.hidden) { 
                    let ent = entry?;
                    let fi: &Path = ent.path();
                    debug!("executing {fi:#?}...");
                    let _ = execute_file(fi)?;
                }
            },
        }
        Ok(())
    }
    
    /// returns string to be displayed in logging
    fn display(&self) -> &str { return "HuginBatch"; }
}
