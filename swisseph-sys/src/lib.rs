//! Raw FFI bindings to the Swiss Ephemeris library.
//!
//! This crate provides low-level, unsafe bindings to the Swiss Ephemeris C library.
//! For a safe, idiomatic Rust API, use the `swisseph` crate instead.
//!
//! # Thread Safety
//!
//! The Swiss Ephemeris library uses thread-local storage for its global state,
//! making it safe to call from multiple threads. Each thread gets its own
//! isolated configuration (ephemeris path, sidereal mode, topocentric position).
//!
//! # License
//!
//! Swiss Ephemeris is dual-licensed under AGPL-3.0 or a commercial license.
//! See <https://www.astro.com/swisseph/> for details.

#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CStr;

    #[test]
    fn test_version() {
        unsafe {
            let mut buf = [0i8; 256];
            let version = swe_version(buf.as_mut_ptr());
            let version_str = CStr::from_ptr(version).to_str().unwrap();
            assert!(!version_str.is_empty());
            println!("Swiss Ephemeris version: {}", version_str);
        }
    }

    #[test]
    fn test_julday() {
        unsafe {
            // January 1, 2000 at noon
            let jd = swe_julday(2000, 1, 1, 12.0, SE_GREG_CAL as i32);
            // J2000.0 epoch is JD 2451545.0
            assert!((jd - 2451545.0).abs() < 0.0001);
        }
    }

    #[test]
    fn test_calc_sun() {
        unsafe {
            let jd = swe_julday(2024, 1, 1, 12.0, SE_GREG_CAL as i32);
            let mut xx = [0.0f64; 6];
            let mut serr = [0i8; 256];

            let result = swe_calc_ut(
                jd,
                SE_SUN as i32,
                SEFLG_SPEED as i32,
                xx.as_mut_ptr(),
                serr.as_mut_ptr(),
            );

            assert!(result >= 0, "swe_calc_ut failed");
            // Sun longitude should be around 280 degrees on Jan 1
            assert!(xx[0] > 270.0 && xx[0] < 290.0);
            println!("Sun position on 2024-01-01: {:.4}°", xx[0]);
        }
    }
}
