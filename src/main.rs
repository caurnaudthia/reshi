#![warn(missing_docs)]
//! wisteria's cli utility processing executable.
//! # To add a new module:
//! 1. implement [`Executable`] with the code that is desired to be run.
//! 2. add an option in [`Commands`] that has a bound `struct` with your desired implementation of
//!    [`Executable`].
//! 3. in [`main`], add a `match` case for your new `struct` following the format
//!    `Commands::Example(exe) => execute(exe)?,`

// imports
use clap::{Parser, Subcommand};
use log::{warn, info, debug};

// modules
mod util;
mod executable;
mod executables;
mod arg_def;

// local imports
// util
use crate::util::DynResult;
// subcommands
use crate::executable::execute;
use crate::executables::{debug_utilities, hugin, exif};

/// Aggregation of various CLI utilities.
#[derive(Parser)]
#[command(version)]
struct Cli {
    /// executable to run
    #[command(subcommand)]
    command: Commands,
}

/// Enum of possible subcommands.
#[derive(Subcommand, Debug)]
enum Commands {
    // Panorama group
    Hugin(hugin::HuginBatch),
    // Exif group
    Exif(exif::ExifBatch),
    // Testing group
    #[command(hide=true)]
    Pad(debug_utilities::Pad),
    #[command(hide=true)]
    Count(debug_utilities::Count),
    #[command(hide=true)]
    Match(debug_utilities::Match),
    #[command(hide=true)]
    Sed(debug_utilities::Sed),
    #[command(hide=true)]
    Grep(debug_utilities::Grep),
}

/// Primary running function of the project.
fn main() -> DynResult<()> {
    let arg: Cli = Cli::parse();
    colog::init();
    info!("logging initialized!");

    debug!("matching {:#?}", &arg.command);
    match &arg.command {
        Commands::Hugin(exe) => execute(exe)?,
        Commands::Exif(exe) => execute(exe)?,
        Commands::Pad(exe) => execute(exe)?,
        Commands::Count(exe) => execute(exe)?,
        Commands::Match(exe) => execute(exe)?,
        Commands::Sed(exe) => execute(exe)?,
        Commands::Grep(exe) => execute(exe)?,
    }
    Ok(())
}
