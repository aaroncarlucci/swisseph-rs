//! Sidereal zodiac and ayanamsa functions.

use crate::error::{error_from_buffer, Error, Result};
use crate::flags::{Ayanamsa, CalcFlags};

/// Set the sidereal mode for subsequent calculations.
///
/// This affects all calculations that use the `SIDEREAL` flag.
///
/// # Arguments
/// * `ayanamsa` - The ayanamsa system to use
///
/// # Note
/// This function uses thread-local storage, so each thread must call
/// it independently to set its sidereal mode.
///
/// # Example
/// ```ignore
/// use swisseph::{set_sid_mode, Ayanamsa, calc_ut, Body, CalcFlags};
///
/// // Set Lahiri ayanamsa
/// set_sid_mode(Ayanamsa::Lahiri);
///
/// // Now calculate with sidereal zodiac
/// let pos = calc_ut(jd, Body::Moon, CalcFlags::SPEED | CalcFlags::SIDEREAL)?;
/// ```
pub fn set_sid_mode(ayanamsa: Ayanamsa) {
    unsafe {
        swisseph_sys::swe_set_sid_mode(ayanamsa.as_raw(), 0.0, 0.0);
    }
}

/// Set a custom sidereal mode.
///
/// # Arguments
/// * `mode` - The sidereal mode (can include SE_SIDBIT_* flags)
/// * `t0` - Reference epoch (Julian Day)
/// * `ayan_t0` - Ayanamsa value at the reference epoch
pub fn set_sid_mode_custom(mode: i32, t0: f64, ayan_t0: f64) {
    unsafe {
        swisseph_sys::swe_set_sid_mode(mode, t0, ayan_t0);
    }
}

/// Get the ayanamsa value for a given Julian Day.
///
/// The ayanamsa is the difference between tropical and sidereal longitudes.
/// You must call [`set_sid_mode`] first to set the ayanamsa system.
///
/// # Arguments
/// * `jd_ut` - Julian Day in Universal Time
///
/// # Returns
/// Ayanamsa value in degrees.
///
/// # Example
/// ```ignore
/// use swisseph::{set_sid_mode, get_ayanamsa_ut, Ayanamsa};
///
/// set_sid_mode(Ayanamsa::Lahiri);
/// let ayan = get_ayanamsa_ut(2460000.5);
/// println!("Lahiri ayanamsa: {:.4}°", ayan);
/// ```
pub fn get_ayanamsa_ut(jd_ut: f64) -> f64 {
    unsafe { swisseph_sys::swe_get_ayanamsa_ut(jd_ut) }
}

/// Get the ayanamsa value (Ephemeris Time version).
///
/// # Arguments
/// * `jd_et` - Julian Day in Ephemeris Time (TT)
pub fn get_ayanamsa(jd_et: f64) -> f64 {
    unsafe { swisseph_sys::swe_get_ayanamsa(jd_et) }
}

/// Get the ayanamsa value with error handling.
///
/// This extended version allows specifying flags and returns errors.
///
/// # Arguments
/// * `jd_ut` - Julian Day in Universal Time
/// * `flags` - Calculation flags
///
/// # Returns
/// Ayanamsa value in degrees, or an error.
pub fn get_ayanamsa_ex_ut(jd_ut: f64, flags: CalcFlags) -> Result<f64> {
    let mut daya: f64 = 0.0;
    let mut serr = [0i8; 256];

    let result = unsafe {
        swisseph_sys::swe_get_ayanamsa_ex_ut(jd_ut, flags.bits(), &mut daya, serr.as_mut_ptr())
    };

    if result < 0 {
        let msg = unsafe { error_from_buffer(&serr) };
        return Err(Error::Calculation(msg));
    }

    Ok(daya)
}

/// Get the ayanamsa value with error handling (ET version).
///
/// # Arguments
/// * `jd_et` - Julian Day in Ephemeris Time
/// * `flags` - Calculation flags
pub fn get_ayanamsa_ex(jd_et: f64, flags: CalcFlags) -> Result<f64> {
    let mut daya: f64 = 0.0;
    let mut serr = [0i8; 256];

    let result = unsafe {
        swisseph_sys::swe_get_ayanamsa_ex(jd_et, flags.bits(), &mut daya, serr.as_mut_ptr())
    };

    if result < 0 {
        let msg = unsafe { error_from_buffer(&serr) };
        return Err(Error::Calculation(msg));
    }

    Ok(daya)
}

/// Get the name of an ayanamsa system.
///
/// # Arguments
/// * `ayanamsa` - The ayanamsa system
///
/// # Returns
/// Name of the ayanamsa as returned by the C library.
pub fn get_ayanamsa_name(ayanamsa: Ayanamsa) -> String {
    let name = unsafe { swisseph_sys::swe_get_ayanamsa_name(ayanamsa.as_raw()) };

    if name.is_null() {
        return String::new();
    }

    unsafe {
        std::ffi::CStr::from_ptr(name)
            .to_string_lossy()
            .into_owned()
    }
}

/// Convert tropical longitude to sidereal.
///
/// This is a convenience function that subtracts the ayanamsa.
///
/// # Arguments
/// * `tropical_longitude` - Longitude in tropical zodiac (degrees)
/// * `ayanamsa_value` - Ayanamsa value to subtract
///
/// # Returns
/// Longitude in sidereal zodiac (degrees, 0-360)
pub fn tropical_to_sidereal(tropical_longitude: f64, ayanamsa_value: f64) -> f64 {
    let mut sidereal = tropical_longitude - ayanamsa_value;
    if sidereal < 0.0 {
        sidereal += 360.0;
    }
    sidereal % 360.0
}

/// Convert sidereal longitude to tropical.
///
/// # Arguments
/// * `sidereal_longitude` - Longitude in sidereal zodiac (degrees)
/// * `ayanamsa_value` - Ayanamsa value to add
///
/// # Returns
/// Longitude in tropical zodiac (degrees, 0-360)
pub fn sidereal_to_tropical(sidereal_longitude: f64, ayanamsa_value: f64) -> f64 {
    (sidereal_longitude + ayanamsa_value) % 360.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::date::{julday, Calendar};

    #[test]
    fn test_lahiri_ayanamsa() {
        set_sid_mode(Ayanamsa::Lahiri);
        let jd = julday(2024, 1, 1, 0.0, Calendar::Gregorian);
        let ayan = get_ayanamsa_ut(jd);

        // Lahiri ayanamsa in 2024 should be around 24 degrees
        assert!(ayan > 23.0 && ayan < 25.0);
    }

    #[test]
    fn test_ayanamsa_name() {
        let name = get_ayanamsa_name(Ayanamsa::Lahiri);
        assert!(name.contains("Lahiri"));
    }

    #[test]
    fn test_conversion() {
        let tropical = 100.0;
        let ayanamsa = 24.0;

        let sidereal = tropical_to_sidereal(tropical, ayanamsa);
        assert!((sidereal - 76.0).abs() < 0.0001);

        let back = sidereal_to_tropical(sidereal, ayanamsa);
        assert!((back - tropical).abs() < 0.0001);
    }
}
