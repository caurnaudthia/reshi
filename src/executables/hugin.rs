//! contains utilities for the automation of the Hugin panoramic software for my personal
//! photographic work.

// imports
use std::process::{Command, Child};
use std::path::{Path, PathBuf};
use clap::{Args, ArgAction};
use log::{error, info, debug, trace};

// local imports
use crate::executable::Executable;
use crate::executable::process::await_children;
use crate::util::DynResult;
use crate::util::RESHI_CONFIG_NAME;
use crate::util::file_ops::{get_cwd, match_files, check_or_download_standalone};

// consts
const HUGIN_PROJECT_FILE_QUERY: &str = r".*\.pto";

const HUGIN_EXECUTION_SEQUENCE_NAME: &str = "multiblend";
#[allow(dead_code)]
const HUGIN_DEF_EXECUTOR_FILENAME: &str = "multiblend.executor";
const HUGIN_DEF_EXECUTOR_URL: &str = "https://gist.githubusercontent.com/caurnaudthia/1182dd60b7c28437eb27f1bb52f60751/raw/e5741236f9db3dcea3dca2fe8c832557f34581d9/mutliblend.executor";

/// Makes a batch of hugin panoramas. Default operation: Operate on all `.*\.pto`.
#[derive(Args, Debug)]
pub struct HuginBatch {
    #[arg(short, long, default_value_t = false, action = ArgAction::SetTrue)]
    recurse: bool,
    /// hidden files?
    #[arg(long, default_value_t = false, action = ArgAction::SetTrue)]
    hidden: bool,
    /// override hugin executor? Default: true.
    #[arg(short, long, default_value_t = true, action = ArgAction::SetFalse)]
    over: bool,
    /// executor to process. Default: inbuilt multiblend configuration.
    executor: Option<PathBuf>,
    /// directory to process. Default: cwd.
    dir: Option<PathBuf>,
}
impl Executable for HuginBatch {
    /// executes this utility.
    fn exec(&self) -> DynResult<()> {
        info!("Welcome to HuginBatch");
        trace!("Running on {self:#?}");
        let bind: PathBuf = self.dir.clone().unwrap_or(get_cwd());
        let dir: &Path = &bind;
        debug!("Parsed working directory: {dir:#?}");
        let matches = match_files(
            dir, 
            HUGIN_PROJECT_FILE_QUERY, 
            self.recurse, 
            self.hidden)?
                .into_iter()
                .map(|e| e.unwrap().into_path());
        let mut children: Vec<Child> = Vec::new();
        match &self.over {
            true => {
                debug!("operating with overriden execution sequence!");
                let execution_config: PathBuf;
                if let Some(execution_config) = &self.executor { 
                    debug!("Taking user-specified executor {execution_config:#?}");
                } else {
                    // TODO autodetect .executor files for override
                    debug!("operating on default execution sequence: {HUGIN_EXECUTION_SEQUENCE_NAME}!");
                    if let Some(config_dir) = dirs::config_dir() { 
                        let mut reshi_config: PathBuf = config_dir.join(Path::new(RESHI_CONFIG_NAME));
                        reshi_config.push(HUGIN_DEF_EXECUTOR_FILENAME);
                        debug!("checking and/or downloading {reshi_config:#?}");
                        execution_config = check_or_download_standalone(&reshi_config, HUGIN_DEF_EXECUTOR_URL)?;
                        debug!("queueing jobs...");
                        for mat in matches {
                            debug!("executing {mat:#?}");
                            children.push(Command::new("hugin_executor")
                                .arg("-s")
                                .arg("-p")
                                .arg(mat.file_stem().unwrap())
                                .arg("-u")
                                .arg(&execution_config)
                                .arg(mat)
                                .spawn()
                                .expect("failed to start hugin"));
                        }
                    } else {
                        error!("unable to find config directory!");
                        return Err("config not found".into());
                    }
                }
            },
            false => {
                debug!("queueing jobs");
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
            }
        }
        await_children(children, "failed to wait for hugin", &|_| {})?;
        Ok(())
    }
    
    /// returns string to be displayed in logging
    fn display(&self) -> &str { "HuginBatch" }
}
