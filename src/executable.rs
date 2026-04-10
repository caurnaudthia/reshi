//! Executable module; supermodule for all executables for this project. Also carries some utility
//! code.

// list of general imports
use log::info;

// list of internal imports
use crate::util::DynResult;

// list of submodules
pub mod debug_utilities;
pub mod process;

// ------ CODE BEGINS HERE --------

/// A trait representing an executable utility that derives [`clap::Args`].
/// 
/// # Example implementation as follows:
/// Suppose the following is in a submodule of `utilities`:
/// ```rust,ignore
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
    /// its function. 
    /// # Arguments
    /// * `&self` - mutable reference to the implementing struct itself.
    /// # Returns
    /// * `void` - Ok if successful, Err otherwise.
    fn exec(&self) -> DynResult<()>;
    /// returns a string representation for this partiuclar executable
    fn display(&self) -> &str; 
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
