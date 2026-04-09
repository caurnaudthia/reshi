//! Executable module; supermodule for all executables for this project. Also carries some utility
//! code.

// list of general imports
use std::process::{Command, Child};
use std::path::{Path, PathBuf};
use std::fs::remove_file;
use log::{info, debug};

// list of internal imports
use crate::util::DynResult;

// list of submodules

// ------ CODE BEGINS HERE --------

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
/// impl super::Executable for example {
///     fn exec(&self) -> super::DynResult<()> {
///         ...
///     }
///     fn display(&self) -> &str { return "example"; } 
/// }
/// ```
pub trait Executable {
    /// An abstract function to be implemented by implementations of trait utility that represents
    /// its function. Default implementation does nothing.
    /// # Arguments
    /// * `&self` - mutable reference to the implementing struct itself.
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

// <<<< FUNCTIONS >>>>

/// takes in a [`Executable`] and returns it back after calling its
/// [`display`](`crate::executable::Executable::display`) function.
/// # Arguments
/// * `target` - `&impl Executable`: the [`Executable`] in question.
/// # Returns
/// * `void` - Ok if succeeded, Err otherwise.
pub fn execute(target: &impl Executable) -> DynResult<()> {
    info!("matched executable: {}", target.display());
    target.exec()?;
    Ok(())
}

/// after queuing of a list of external processes, use this to ensure that code waits for those
/// processes to resolve before continuing.
/// # Arguments
/// * `children` - `Vec<Child>` - a [`Vec`] of [`Child`]ren that represents the child processes to wait for.
/// * `msg` - `&str` - a message to display if there are some issues with waiting for the children.
/// * `action` - `Fn(Child) -> ()` - a closure for an additional operation to perform on each process.
/// # Returns
/// * `void` - Ok if successful, Err if error.
pub fn await_children<F: Fn(Child) -> ()>(children: Vec<Child>, msg: &str, action: &F) -> DynResult<()> {
    for mut child in children {
        let _ = child.wait().expect(msg);
        action(child);
    }
    Ok(())
}

/// equivalent to [`await_children`](`crate::executable::await_children`) but for scripts.
/// # Arguments
/// * `scripts` - `Vec<ExecutableScript>` - list of scripts to wait for.
/// * `msg` - `&str` - a message to display if there are issues with waiting for a child.
/// * `action` - `Fn(ExecutableScript) -> ()` - a closure for an additional operation to perform on each script.
/// # Returns
/// * `void` - Ok if successful, Err if error.
pub fn await_scripts<F: Fn(ExecutableScript) -> ()>(scripts: Vec<ExecutableScript>, msg: &str, action: &F) -> DynResult<()> {
    for mut script in scripts {
        let _ = script.process.wait().expect(msg);
        debug!("removing script at: {}..", &script.script.to_str().unwrap());
        remove_file(&script.script)?;
        action(script);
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
    scripts.push(ExecutableScript {
        process: Command::new(std::env::var("SHELL").unwrap())
            .arg(&script)
            .spawn()
            .expect(msg),
        script: PathBuf::from(script)
    });
    Ok(())
}

