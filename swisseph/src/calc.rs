//! Planetary position calculations.

use crate::body::AnyBody;
use crate::error::{error_from_buffer, Error, Result};
use crate::flags::CalcFlags;

/// Position and velocity of a celestial body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    /// Ecliptic longitude in degrees (0-360).
    pub longitude: f64,
    /// Ecliptic latitude in degrees (-90 to +90).
    pub latitude: f64,
    /// Distance from Earth in AU (or from Sun for heliocentric).
    pub distance: f64,
    /// Daily motion in longitude (degrees/day).
    pub longitude_speed: f64,
    /// Daily motion in latitude (degrees/day).
    pub latitude_speed: f64,
    /// Daily motion in distance (AU/day).
    pub distance_speed: f64,
}

impl Position {
    /// Create a Position from raw calculation output.
    pub(crate) fn from_raw(xx: &[f64; 6]) -> Self {
        Position {
            longitude: xx[0],
            latitude: xx[1],
            distance: xx[2],
            longitude_speed: xx[3],
            latitude_speed: xx[4],
            distance_speed: xx[5],
        }
    }

    /// Check if the body is retrograde (negative longitude speed).
    pub fn is_retrograde(&self) -> bool {
        self.longitude_speed < 0.0
    }

    /// Get the zodiac sign (0 = Aries, 11 = Pisces).
    pub fn zodiac_sign(&self) -> i32 {
        (self.longitude / 30.0).floor() as i32
    }

    /// Get the degree within the zodiac sign (0-30).
    pub fn sign_degree(&self) -> f64 {
        self.longitude % 30.0
    }
}

/// Equatorial coordinates (Right Ascension and Declination).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EquatorialPosition {
    /// Right Ascension in degrees (0-360).
    pub right_ascension: f64,
    /// Declination in degrees (-90 to +90).
    pub declination: f64,
    /// Distance in AU.
    pub distance: f64,
    /// Daily motion in RA (degrees/day).
    pub ra_speed: f64,
    /// Daily motion in declination (degrees/day).
    pub dec_speed: f64,
    /// Daily motion in distance (AU/day).
    pub distance_speed: f64,
}

impl EquatorialPosition {
    pub(crate) fn from_raw(xx: &[f64; 6]) -> Self {
        EquatorialPosition {
            right_ascension: xx[0],
            declination: xx[1],
            distance: xx[2],
            ra_speed: xx[3],
            dec_speed: xx[4],
            distance_speed: xx[5],
        }
    }
}

/// Calculate the position of a celestial body.
///
/// # Arguments
/// * `jd_ut` - Julian Day in Universal Time
/// * `body` - The celestial body to calculate
/// * `flags` - Calculation flags
///
/// # Returns
/// Position struct with longitude, latitude, distance, and speeds.
///
/// # Example
/// ```ignore
/// use swisseph::{calc_ut, Body, CalcFlags};
///
/// let jd = 2460000.5;
/// let pos = calc_ut(jd, Body::Sun, CalcFlags::SPEED)?;
/// println!("Sun longitude: {:.4}°", pos.longitude);
/// ```
pub fn calc_ut<B: Into<AnyBody>>(jd_ut: f64, body: B, flags: CalcFlags) -> Result<Position> {
    let body = body.into();
    let mut xx = [0.0f64; 6];
    let mut serr = [0i8; 256];

    let result = unsafe {
        swisseph_sys::swe_calc_ut(
            jd_ut,
            body.as_raw(),
            flags.bits(),
            xx.as_mut_ptr(),
            serr.as_mut_ptr(),
        )
    };

    if result < 0 {
        let msg = unsafe { error_from_buffer(&serr) };
        return Err(Error::Calculation(msg));
    }

    Ok(Position::from_raw(&xx))
}

/// Calculate the position of a celestial body (Ephemeris Time).
///
/// Use this version if you have a Julian Day in ET/TT rather than UT.
///
/// # Arguments
/// * `jd_et` - Julian Day in Ephemeris Time (TT)
/// * `body` - The celestial body to calculate
/// * `flags` - Calculation flags
pub fn calc<B: Into<AnyBody>>(jd_et: f64, body: B, flags: CalcFlags) -> Result<Position> {
    let body = body.into();
    let mut xx = [0.0f64; 6];
    let mut serr = [0i8; 256];

    let result = unsafe {
        swisseph_sys::swe_calc(
            jd_et,
            body.as_raw(),
            flags.bits(),
            xx.as_mut_ptr(),
            serr.as_mut_ptr(),
        )
    };

    if result < 0 {
        let msg = unsafe { error_from_buffer(&serr) };
        return Err(Error::Calculation(msg));
    }

    Ok(Position::from_raw(&xx))
}

/// Calculate equatorial coordinates (RA/Dec) of a celestial body.
///
/// This is equivalent to calling [`calc_ut`] with the `EQUATORIAL` flag.
pub fn calc_ut_equatorial<B: Into<AnyBody>>(
    jd_ut: f64,
    body: B,
    flags: CalcFlags,
) -> Result<EquatorialPosition> {
    let body = body.into();
    let mut xx = [0.0f64; 6];
    let mut serr = [0i8; 256];

    let result = unsafe {
        swisseph_sys::swe_calc_ut(
            jd_ut,
            body.as_raw(),
            (flags | CalcFlags::EQUATORIAL).bits(),
            xx.as_mut_ptr(),
            serr.as_mut_ptr(),
        )
    };

    if result < 0 {
        let msg = unsafe { error_from_buffer(&serr) };
        return Err(Error::Calculation(msg));
    }

    Ok(EquatorialPosition::from_raw(&xx))
}

/// Get the name of a planet/body.
///
/// # Arguments
/// * `body` - Raw body number
///
/// # Returns
/// Name of the body as a string.
pub fn get_planet_name(body: i32) -> String {
    let mut name = [0i8; 256];
    unsafe {
        swisseph_sys::swe_get_planet_name(body, name.as_mut_ptr());
        std::ffi::CStr::from_ptr(name.as_ptr())
            .to_string_lossy()
            .into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::Body;
    use crate::date::{julday, Calendar};

    #[test]
    fn test_calc_sun() {
        let jd = julday(2024, 1, 1, 12.0, Calendar::Gregorian);
        let pos = calc_ut(jd, Body::Sun, CalcFlags::SPEED).unwrap();

        // Sun should be around 280° on January 1
        assert!(pos.longitude > 270.0 && pos.longitude < 290.0);
        // Sun speed should be about 1°/day
        assert!(pos.longitude_speed > 0.9 && pos.longitude_speed < 1.1);
    }

    #[test]
    fn test_calc_moon() {
        let jd = julday(2024, 1, 1, 12.0, Calendar::Gregorian);
        let pos = calc_ut(jd, Body::Moon, CalcFlags::SPEED).unwrap();

        // Moon speed should be about 12-14°/day
        assert!(pos.longitude_speed.abs() > 10.0);
    }

    #[test]
    fn test_retrograde() {
        // Find a date when Mercury is retrograde (roughly)
        let jd = julday(2024, 4, 1, 12.0, Calendar::Gregorian);
        let pos = calc_ut(jd, Body::Mercury, CalcFlags::SPEED).unwrap();
        println!("Mercury speed: {:.4}°/day, retrograde: {}", pos.longitude_speed, pos.is_retrograde());
    }

    #[test]
    fn test_zodiac_sign() {
        let jd = julday(2024, 1, 1, 12.0, Calendar::Gregorian);
        let pos = calc_ut(jd, Body::Sun, CalcFlags::SPEED).unwrap();

        // Sun on Jan 1 is in Capricorn (sign 9)
        assert_eq!(pos.zodiac_sign(), 9);
    }

    #[test]
    fn test_planet_name() {
        let name = get_planet_name(0);
        assert_eq!(name, "Sun");

        let name = get_planet_name(1);
        assert_eq!(name, "Moon");
    }
}
