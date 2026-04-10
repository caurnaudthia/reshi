//! wisteria's cli utility processing executable.
//! # To add a new module:
//! 1. implement [`executable::Executable`] with the code that is desired to be run.
//! 2. add to the [`define_cli!`] macro with the following format:
//!     * `$Name, $struct`

// modules
mod util;
mod executable;
mod executables;
mod arg_def;

// imports
use crate::executables::{hugin, exif};

define_cli!(Hugin: hugin::HuginBatch, Exif: exif::ExifBatch);

fn main() -> crate::util::DynResult<()> {
    let arg: Cli = Cli::parse();
    arg.exe()?;
    Ok(())
}
