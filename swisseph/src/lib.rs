//! Safe, idiomatic Rust bindings to the Swiss Ephemeris library.
//!
//! This crate provides a high-level API for astronomical and astrological
//! calculations using the Swiss Ephemeris library.
//!
//! # Features
//!
//! - **Planetary positions**: Calculate positions of Sun, Moon, planets, asteroids, and more
//! - **House systems**: Support for 20+ house systems (Placidus, Koch, Whole Sign, etc.)
//! - **Sidereal zodiac**: Support for 40+ ayanamsa systems (Lahiri, Fagan-Bradley, etc.)
//! - **Date/time**: Julian Day conversions and delta-T calculations
//! - **Thread-safe**: Each thread has isolated state (ephemeris path, sidereal mode, etc.)
//!
//! # Quick Start
//!
//! ```ignore
//! use swisseph::{Body, CalcFlags, HouseSystem, calc_ut, houses};
//! use swisseph::date::{julday, Calendar};
//!
//! // Calculate Sun position for January 1, 2024 at noon
//! let jd = julday(2024, 1, 1, 12.0, Calendar::Gregorian);
//! let sun = calc_ut(jd, Body::Sun, CalcFlags::SPEED)?;
//! println!("Sun longitude: {:.4}°", sun.longitude);
//!
//! // Calculate house cusps for New York
//! let cusps = houses(jd, 40.7128, -74.0060, HouseSystem::Placidus)?;
//! println!("Ascendant: {:.2}°", cusps.ascendant);
//! ```
//!
//! # Thread Safety
//!
//! The Swiss Ephemeris library uses thread-local storage for all global state,
//! making it safe to use from multiple threads without any Rust-side synchronization.
//! Each thread gets its own:
//!
//! - Ephemeris path
//! - Sidereal mode configuration
//! - Topocentric position
//! - Cached calculation data
//!
//! This means you need to call configuration functions like [`set_ephe_path`] and
//! [`set_sid_mode`] on each thread that will perform calculations.
//!
//! # Ephemeris Files
//!
//! For most accurate calculations, you need Swiss Ephemeris data files.
//! Without them, the library falls back to the less accurate Moshier ephemeris.
//!
//! Download files from: <https://www.astro.com/ftp/swisseph/ephe/>
//!
//! ```ignore
//! use swisseph::set_ephe_path;
//!
//! // Set the path to ephemeris files
//! set_ephe_path("/path/to/ephe");
//! ```
//!
//! # License
//!
//! Swiss Ephemeris is dual-licensed under AGPL-3.0 or a commercial license.
//! See <https://www.astro.com/swisseph/> for details.

pub mod body;
pub mod calc;
pub mod date;
pub mod error;
pub mod flags;
pub mod houses;
pub mod sidereal;

// Re-export commonly used types at crate root
pub use body::{AnyBody, Asteroid, Body, FictitiousBody};
pub use calc::{calc, calc_ut, calc_ut_equatorial, get_planet_name, EquatorialPosition, Position};
pub use error::{Error, Result};
pub use flags::{Ayanamsa, CalcFlags, Calendar, HouseSystem};
pub use houses::{house_pos, houses, houses_ex, houses_ex2, HouseCusps, HouseCuspsWithSpeeds};
pub use sidereal::{
    get_ayanamsa, get_ayanamsa_ex, get_ayanamsa_ex_ut, get_ayanamsa_name, get_ayanamsa_ut,
    set_sid_mode, set_sid_mode_custom, sidereal_to_tropical, tropical_to_sidereal,
};

use std::ffi::CString;

/// Set the path to ephemeris files.
///
/// This should be called before any calculations if you have ephemeris files.
/// Without ephemeris files, the library uses the Moshier ephemeris which is
/// slightly less accurate.
///
/// # Arguments
/// * `path` - Path to directory containing ephemeris files (e.g., "sepl*.se1" files)
///
/// # Note
/// This function uses thread-local storage, so each thread must call it independently.
///
/// # Example
/// ```ignore
/// use swisseph::set_ephe_path;
///
/// set_ephe_path("/usr/share/swisseph/ephe");
/// ```
pub fn set_ephe_path(path: &str) {
    let c_path = CString::new(path).expect("Invalid path string");
    unsafe {
        swisseph_sys::swe_set_ephe_path(c_path.as_ptr());
    }
}

/// Set the topocentric observer position.
///
/// This is required for topocentric calculations (using `CalcFlags::TOPOCENTRIC`).
///
/// # Arguments
/// * `longitude` - Geographic longitude in degrees (positive = East)
/// * `latitude` - Geographic latitude in degrees (positive = North)
/// * `altitude` - Altitude above sea level in meters
///
/// # Note
/// This function uses thread-local storage, so each thread must call it independently.
///
/// # Example
/// ```ignore
/// use swisseph::{set_topo, calc_ut, Body, CalcFlags};
///
/// // New York City
/// set_topo(-74.0060, 40.7128, 10.0);
///
/// let jd = 2460000.5;
/// let pos = calc_ut(jd, Body::Moon, CalcFlags::SPEED | CalcFlags::TOPOCENTRIC)?;
/// ```
pub fn set_topo(longitude: f64, latitude: f64, altitude: f64) {
    unsafe {
        swisseph_sys::swe_set_topo(longitude, latitude, altitude);
    }
}

/// Close Swiss Ephemeris and release resources.
///
/// This closes any open ephemeris files and frees memory.
/// It's automatically called when the program exits, but you can
/// call it explicitly if needed.
///
/// # Note
/// This function uses thread-local storage, so it only affects the current thread.
pub fn close() {
    unsafe {
        swisseph_sys::swe_close();
    }
}

/// Get the Swiss Ephemeris library version.
///
/// # Returns
/// Version string (e.g., "2.10.03")
pub fn version() -> String {
    let mut buf = [0i8; 256];
    unsafe {
        swisseph_sys::swe_version(buf.as_mut_ptr());
        std::ffi::CStr::from_ptr(buf.as_ptr())
            .to_string_lossy()
            .into_owned()
    }
}

/// Normalize an angle to the range 0-360 degrees.
pub fn degnorm(x: f64) -> f64 {
    unsafe { swisseph_sys::swe_degnorm(x) }
}

/// Normalize an angle to the range 0-2π radians.
pub fn radnorm(x: f64) -> f64 {
    unsafe { swisseph_sys::swe_radnorm(x) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version() {
        let v = version();
        assert!(!v.is_empty());
        println!("Swiss Ephemeris version: {}", v);
    }

    #[test]
    fn test_full_calculation() {
        // Calculate Sun position
        let jd = date::julday(2024, 1, 1, 12.0, Calendar::Gregorian);
        let sun = calc_ut(jd, Body::Sun, CalcFlags::SPEED).unwrap();

        println!("Sun on 2024-01-01 12:00 UT:");
        println!("  Longitude: {:.4}°", sun.longitude);
        println!("  Latitude: {:.4}°", sun.latitude);
        println!("  Distance: {:.6} AU", sun.distance);
        println!("  Speed: {:.4}°/day", sun.longitude_speed);
        println!("  Sign: {} ({:.2}°)", sun.zodiac_sign(), sun.sign_degree());

        // Calculate houses for New York
        let cusps = houses(jd, 40.7128, -74.0060, HouseSystem::Placidus).unwrap();
        println!("\nHouses (Placidus) for New York:");
        println!("  Ascendant: {:.2}°", cusps.ascendant);
        println!("  MC: {:.2}°", cusps.mc);

        // Calculate with sidereal zodiac
        set_sid_mode(Ayanamsa::Lahiri);
        let moon_sidereal =
            calc_ut(jd, Body::Moon, CalcFlags::SPEED | CalcFlags::SIDEREAL).unwrap();
        println!("\nMoon (Lahiri sidereal): {:.4}°", moon_sidereal.longitude);
    }

    #[test]
    fn test_degnorm() {
        assert!((degnorm(370.0) - 10.0).abs() < 0.0001);
        assert!((degnorm(-10.0) - 350.0).abs() < 0.0001);
    }
}
