//! process management utilities for `reshi` executables.

// list of general imports
use std::process::{Command, Child};
use std::fs::remove_file;
use std::path::{Path, PathBuf};
use log::{error, debug};

// list of internal imports
use crate::util::DynResult;

// ------------- CODE BEGINS HERE --------- 

/// A struct that describes an executable trait.
pub struct ExecutableScript {
    /// the process associated with this file.
    process: Child,
    /// the script file associated with this script.
    script: PathBuf,
}

// <<<< FUNCTIONS >>>>

/// after queuing of a list of external processes, use this to ensure that code waits for those
/// processes to resolve before continuing.
/// # Arguments
/// * `children` - `Vec<Child>` - a [`Vec`] of [`Child`]ren that represents the child processes to wait for.
/// * `msg` - `&str` - a message to display if there are some issues with waiting for the children.
/// * `action` - `Fn(Child) -> ()` - a closure for an additional operation to perform on each process.
/// # Returns
/// * `void` - Ok if successful, Err if error.
pub fn await_children<F: Fn(Child)>(children: Vec<Child>, msg: &str, action: &F) -> DynResult<()> {
    for mut child in children {
        match child.wait() {
            Ok(_exit_status) => {
                action(child);
                // TODO: do something with exit status
            },
            Err(e) => {
                error!("{msg}");
                return Err(e.into());
            }
        }
    }
    Ok(())
}

/// equivalent to [`await_children`](`await_children`) but for scripts.
/// # Arguments
/// * `scripts` - `Vec<ExecutableScript>` - list of scripts to wait for.
/// * `msg` - `&str` - a message to display if there are issues with waiting for a child.
/// * `action` - `Fn(ExecutableScript) -> ()` - a closure for an additional operation to perform on each script.
/// # Returns
/// * `void` - Ok if successful, Err if error.
pub fn await_scripts<F: Fn(ExecutableScript)>(scripts: Vec<ExecutableScript>, msg: &str, action: &F) -> DynResult<()> {
    for mut script in scripts {
        match script.process.wait() {
            Ok(_exit_status) => {
                debug!("removing script at: {:?}..", &script.script);
                remove_file(&script.script)?;
                action(script);
                // TODO: do something with exit status
            },
            Err(e) => {
                error!("{msg}");
                return Err(e.into());
            }
        }
    }
    Ok(())
}

/// queues a shell script to be run and appends it to a list of child processes.
/// # Arguments
/// * `scripts` - `&mut Vec<ExecutableScript>` - a mutable reference to the scripts attached to this process.
/// * `script` - `&Path` - the script path to target.
/// * `msg` - `&str` - a message to print if something goes wrong
/// # Returns
/// * `void` - Ok if successful, Err if error.
pub fn queue_script(scripts: &mut Vec<ExecutableScript>, script: &Path, msg: &str) -> DynResult<()> {
    if let Ok(shell) = std::env::var("SHELL") {
        let process: Child = match Command::new(&shell).arg(script).spawn() {
            Ok(child) => child,
            Err(e) => {
                error!("{msg}");
                return Err(e.into());
            }
        };
        scripts.push(ExecutableScript {
            process,
            script: PathBuf::from(script)
        });
        Ok(())
    }
    else {
        error!("shell environment variable not found!");
        Err("shell not found.".into())
    }
}

