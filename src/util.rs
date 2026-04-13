//! Utility module for this cli project.

// list of general imports
use std::error::Error;

// list of submodules
#[cfg(test)]
mod testing {
    mod test_file_ops;
    mod test_string;
}
pub mod file_ops;
pub mod string;

/// An alias for a dynamic error of any type
pub type DynResult<T> = Result<T, Box<dyn Error>>;

/// The name of the primary directory of this project's configuration
pub const RESHI_CONFIG_NAME: &str = "reshi";
