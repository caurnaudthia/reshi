//! string utility functions.

// list of general imports
use log::{error, debug, trace};
use std::collections::HashMap;

// ------- CODE BEGINS HERE ---------

/// calculates the mode of a vector of strings.
/// # Arguments
/// * `v` - `&[String]` - vector slice of [`String`]s.
/// # Returns
/// * [`String`] - the mode of the vector slice.
/// # Example:
/// ```rust,ignore
/// let mode: String = mode_string_vec(["test", "test", "one"]); // -> "test"
/// assert_eq!(mode, "test");
/// ```
#[must_use]
pub fn mode_string_vec(v: &[String]) -> String {
    debug!("-------mode_string_vec({v:#?})-------");
    let mut modes: HashMap<String, usize> = HashMap::new();
    for i in v {
        let count = modes.entry(String::from(i)).or_insert(0_usize);
        *count += 1;
    }
    let mut max_count: usize = 0;
    let mut max_val: String = String::new();
    for (v, count) in &modes {
        if count > &max_count {
            debug!("\tmax_count {max_count} => {count}");
            max_count = *count;
            max_val.clone_from(v);
        }
    }
    
    max_val
}

/// calculates the length of a positive integer as a string.
/// #  Arguments
/// * `inp` - `usize` - positive integer as input.
/// # Returns
/// * `isize` - the length of `inp` as a string.
/// # Example:
/// ```rust,ignore
/// let ex: usize = int_length(43) // -> ex = 2
/// ```
#[must_use]
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]
pub fn int_length(inp: usize) -> usize {
    trace!("----int_length({inp})----");
    (inp as f32).log10().floor() as usize + 1
}

/// pads a positive integer to the given length. Throws an error if an invalid length is
/// encountered.
/// # Arguments
/// * `val` - `usize` - positive integer to pad.
/// * `len` - `usize` - positive integer greater than or equal to in length to `val` to pad `val` to.
/// # Returns:
/// * `Result<String, &'static str>` - a `Result` that contains either the padded string or a str literal error.
/// # Example:
/// ```rust,ignore
/// let ex: String = pad_by_length(12, 4)?; // -> ex = "0012"
/// ```
#[allow(dead_code)]
pub fn pad_by_length(val: usize, len: usize) -> Result<String, &'static str> {
    debug!("----pad_by_length(val: {val}, len: {len})----");
    let val_digits: usize = int_length(val);
    debug!("int_length(val) => {val_digits}");
    if val_digits > len { 
        error!("val ({val}) is longer than len ({len})");
        return Err::<String, &'static str>("length mismatch."); 
    }

    let mut out: String = String::new();
    let padding: usize = len - val_digits;
    debug!("padding with {padding} 0s.");
    
    for i in 1..=padding {
        trace!("adding 0 number {i}...");
        out.push('0');
    }

    debug!("padding complete: prefix: {out}");
    out.push_str(&val.to_string());
    Ok(out)
}

/// pads a positive integer to the given range. Throws an error if an invalid range is
/// encountered.
/// # Arguments
/// * `val` - `usize` - positive integer to pad.
/// * `max` - 'usize' - positive integer >= `val` to specify the maximum length and also where to
///   pad to.
/// # Returns:
/// * `Result<String>` - a `Result` that contains either the padded string or a str
///   literal error.
/// # Example:
/// ```rust,ignore
/// let ex: String = pad_by_max(12, 999)?; // -> ex = "012"
/// ```
pub fn pad_by_max(val: usize, max: usize) -> super::DynResult<String> {
    debug!("----pad_by_max(val: {val}, max: {max})----");
    debug!("Finding difference in length to pad: val: {val}, max: {max}.");
    let padding: isize = isize::try_from(int_length(max))? - isize::try_from(int_length(val))?;
    if padding < 0 || val > max {
        error!("val ({val}) is out of bounds [0, {max}]");
        return Err("target out of bounds.".into());
    } 
    let mut out: String = String::new();
    debug!("padding with {padding} 0s.");

    for i in 1..=padding {
        trace!("adding 0 number {i}...");
        out.push('0');
    }

    debug!("padding complete: prefix: {out}");
    out.push_str(&val.to_string());
    Ok(out)
}
