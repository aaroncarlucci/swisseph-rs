//! Error types for Swiss Ephemeris operations.

use std::ffi::CStr;
use thiserror::Error;

/// Errors that can occur during Swiss Ephemeris calculations.
#[derive(Debug, Error)]
pub enum Error {
    /// Calculation error returned by the library.
    #[error("Calculation error: {0}")]
    Calculation(String),

    /// Invalid body/planet number.
    #[error("Invalid body: {0}")]
    InvalidBody(i32),

    /// Invalid house system character.
    #[error("Invalid house system: {0}")]
    InvalidHouseSystem(char),

    /// Invalid date.
    #[error("Invalid date: {0}")]
    InvalidDate(String),

    /// Ephemeris file not found or inaccessible.
    #[error("Ephemeris error: {0}")]
    Ephemeris(String),

    /// Invalid UTF-8 in string from C library.
    #[error("Invalid UTF-8 string")]
    InvalidUtf8,
}

/// Result type for Swiss Ephemeris operations.
pub type Result<T> = std::result::Result<T, Error>;

/// Extract an error message from a C error buffer.
///
/// # Safety
/// The buffer must be a valid null-terminated C string.
pub(crate) unsafe fn error_from_buffer(serr: &[i8]) -> String {
    let c_str = CStr::from_ptr(serr.as_ptr());
    c_str.to_string_lossy().into_owned()
}
