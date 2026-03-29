//! contains utilities for the automation of the Hugin panoramic software for my personal
//! photographic work.

// imports
use clap::{Args, ArgAction};
use log::{info, debug, trace};
use std::process::{Command, Child};
use std::path::{Path, PathBuf};

/// Makes a batch of hugin panoramas. Default operation: Operate on all `.*\.pto`.
#[derive(Args, Debug)]
pub struct HuginBatch {
    #[arg(short, long, default_value_t = false, action = ArgAction::SetTrue)]
    recurse: bool,
    /// hidden files?
    #[arg(long, default_value_t = false, action = ArgAction::SetTrue)]
    hidden: bool,
    /// directory to process. Default: cwd.
    dir: Option<PathBuf>,
}
impl super::Utility for HuginBatch {
    /// executes this utility.
    fn exec(&self) -> super::DynResult<()> {
        info!("Welcome to HuginBatch");
        trace!("Running on {self:#?}");
        let bind: PathBuf = self.dir.clone().unwrap_or(super::get_cwd());
        let dir: &Path = bind.as_path();
        debug!("Parsed working directory: {dir:#?}");
        let matches = super::match_files(
            dir, 
            r".*\.pto", 
            self.recurse, 
            self.hidden)
                .into_iter()
                .filter_map(|e| Some(e.unwrap().into_path()));
        let mut children: Vec<Child> = Vec::new();
        for mat in matches {
            debug!("executing {mat:#?}");
            children.push(Command::new("hugin_executor")
                .arg("-s")
                .arg("-p")
                .arg(mat.file_stem().unwrap())
                .arg(mat)
                .spawn()
                .expect("failed to start hugin"));
        }
        for mut child in children {
            let _ = child.wait().expect("failed to wait for child");
        }
        Ok(())
    }
    
    /// returns string to be displayed in logging
    fn display(&self) -> &str { return "HuginBatch"; }
}
