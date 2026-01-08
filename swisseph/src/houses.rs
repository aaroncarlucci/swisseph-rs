//! House calculations.

use crate::error::{error_from_buffer, Error, Result};
use crate::flags::{CalcFlags, HouseSystem};

/// House cusps and angles.
#[derive(Debug, Clone, PartialEq)]
pub struct HouseCusps {
    /// House cusps 1-12 in degrees (0-360).
    /// Index 0 = House 1 (Ascendant), Index 11 = House 12.
    pub cusps: [f64; 12],
    /// Ascendant in degrees.
    pub ascendant: f64,
    /// Midheaven (MC) in degrees.
    pub mc: f64,
    /// ARMC (sidereal time at birth location, in degrees).
    pub armc: f64,
    /// Vertex in degrees.
    pub vertex: f64,
    /// Equatorial Ascendant in degrees.
    pub equatorial_ascendant: f64,
    /// Co-Ascendant (Koch) in degrees.
    pub co_ascendant_koch: f64,
    /// Co-Ascendant (Munkasey) in degrees.
    pub co_ascendant_munkasey: f64,
    /// Polar Ascendant in degrees.
    pub polar_ascendant: f64,
}

impl HouseCusps {
    /// Get a specific house cusp (1-12).
    ///
    /// # Panics
    /// Panics if house_num is not in range 1-12.
    pub fn cusp(&self, house_num: usize) -> f64 {
        assert!(house_num >= 1 && house_num <= 12);
        self.cusps[house_num - 1]
    }
}

/// Calculate house cusps and angles.
///
/// # Arguments
/// * `jd_ut` - Julian Day in Universal Time
/// * `latitude` - Geographic latitude in degrees (positive = North)
/// * `longitude` - Geographic longitude in degrees (positive = East)
/// * `system` - House system to use
///
/// # Returns
/// HouseCusps struct with all house cusps and angles.
///
/// # Example
/// ```ignore
/// use swisseph::{houses, HouseSystem};
///
/// // New York City coordinates
/// let cusps = houses(2460000.5, 40.7128, -74.0060, HouseSystem::Placidus)?;
/// println!("Ascendant: {:.2}°", cusps.ascendant);
/// println!("MC: {:.2}°", cusps.mc);
/// for i in 1..=12 {
///     println!("House {}: {:.2}°", i, cusps.cusp(i));
/// }
/// ```
pub fn houses(
    jd_ut: f64,
    latitude: f64,
    longitude: f64,
    system: HouseSystem,
) -> Result<HouseCusps> {
    // Swiss Ephemeris uses a 13-element array (index 0 unused, 1-12 for houses)
    let mut cusps = [0.0f64; 13];
    // ascmc array: 0=ASC, 1=MC, 2=ARMC, 3=Vertex, 4=equasc, 5=coasc1, 6=coasc2, 7=polasc
    let mut ascmc = [0.0f64; 10];

    let result = unsafe {
        swisseph_sys::swe_houses(
            jd_ut,
            latitude,
            longitude,
            system.as_char(),
            cusps.as_mut_ptr(),
            ascmc.as_mut_ptr(),
        )
    };

    if result < 0 {
        return Err(Error::Calculation(format!(
            "House calculation failed for system {}",
            system
        )));
    }

    Ok(HouseCusps {
        // Copy cusps 1-12 (indices 1-12 in the C array)
        cusps: [
            cusps[1], cusps[2], cusps[3], cusps[4], cusps[5], cusps[6], cusps[7], cusps[8],
            cusps[9], cusps[10], cusps[11], cusps[12],
        ],
        ascendant: ascmc[0],
        mc: ascmc[1],
        armc: ascmc[2],
        vertex: ascmc[3],
        equatorial_ascendant: ascmc[4],
        co_ascendant_koch: ascmc[5],
        co_ascendant_munkasey: ascmc[6],
        polar_ascendant: ascmc[7],
    })
}

/// Calculate house cusps with additional flags (extended version).
///
/// # Arguments
/// * `jd_ut` - Julian Day in Universal Time
/// * `flags` - Calculation flags (e.g., for sidereal zodiac)
/// * `latitude` - Geographic latitude in degrees
/// * `longitude` - Geographic longitude in degrees
/// * `system` - House system to use
pub fn houses_ex(
    jd_ut: f64,
    flags: CalcFlags,
    latitude: f64,
    longitude: f64,
    system: HouseSystem,
) -> Result<HouseCusps> {
    let mut cusps = [0.0f64; 13];
    let mut ascmc = [0.0f64; 10];

    let result = unsafe {
        swisseph_sys::swe_houses_ex(
            jd_ut,
            flags.bits(),
            latitude,
            longitude,
            system.as_char(),
            cusps.as_mut_ptr(),
            ascmc.as_mut_ptr(),
        )
    };

    if result < 0 {
        return Err(Error::Calculation(format!(
            "House calculation failed for system {}",
            system
        )));
    }

    Ok(HouseCusps {
        cusps: [
            cusps[1], cusps[2], cusps[3], cusps[4], cusps[5], cusps[6], cusps[7], cusps[8],
            cusps[9], cusps[10], cusps[11], cusps[12],
        ],
        ascendant: ascmc[0],
        mc: ascmc[1],
        armc: ascmc[2],
        vertex: ascmc[3],
        equatorial_ascendant: ascmc[4],
        co_ascendant_koch: ascmc[5],
        co_ascendant_munkasey: ascmc[6],
        polar_ascendant: ascmc[7],
    })
}

/// House cusps with speed values.
#[derive(Debug, Clone, PartialEq)]
pub struct HouseCuspsWithSpeeds {
    /// House data (cusps and angles).
    pub cusps: HouseCusps,
    /// Speeds for house cusps 1-12 (degrees/day).
    pub cusp_speeds: [f64; 12],
    /// Speeds for angles: ASC, MC, ARMC, Vertex, etc.
    pub angle_speeds: [f64; 8],
}

/// Calculate house cusps with speeds.
///
/// This extended version also calculates the rate of change of house cusps.
pub fn houses_ex2(
    jd_ut: f64,
    flags: CalcFlags,
    latitude: f64,
    longitude: f64,
    system: HouseSystem,
) -> Result<HouseCuspsWithSpeeds> {
    let mut cusps = [0.0f64; 13];
    let mut ascmc = [0.0f64; 10];
    let mut cusp_speed = [0.0f64; 13];
    let mut ascmc_speed = [0.0f64; 10];
    let mut serr = [0i8; 256];

    let result = unsafe {
        swisseph_sys::swe_houses_ex2(
            jd_ut,
            flags.bits(),
            latitude,
            longitude,
            system.as_char(),
            cusps.as_mut_ptr(),
            ascmc.as_mut_ptr(),
            cusp_speed.as_mut_ptr(),
            ascmc_speed.as_mut_ptr(),
            serr.as_mut_ptr(),
        )
    };

    if result < 0 {
        let msg = unsafe { error_from_buffer(&serr) };
        return Err(Error::Calculation(msg));
    }

    Ok(HouseCuspsWithSpeeds {
        cusps: HouseCusps {
            cusps: [
                cusps[1], cusps[2], cusps[3], cusps[4], cusps[5], cusps[6], cusps[7], cusps[8],
                cusps[9], cusps[10], cusps[11], cusps[12],
            ],
            ascendant: ascmc[0],
            mc: ascmc[1],
            armc: ascmc[2],
            vertex: ascmc[3],
            equatorial_ascendant: ascmc[4],
            co_ascendant_koch: ascmc[5],
            co_ascendant_munkasey: ascmc[6],
            polar_ascendant: ascmc[7],
        },
        cusp_speeds: [
            cusp_speed[1],
            cusp_speed[2],
            cusp_speed[3],
            cusp_speed[4],
            cusp_speed[5],
            cusp_speed[6],
            cusp_speed[7],
            cusp_speed[8],
            cusp_speed[9],
            cusp_speed[10],
            cusp_speed[11],
            cusp_speed[12],
        ],
        angle_speeds: [
            ascmc_speed[0],
            ascmc_speed[1],
            ascmc_speed[2],
            ascmc_speed[3],
            ascmc_speed[4],
            ascmc_speed[5],
            ascmc_speed[6],
            ascmc_speed[7],
        ],
    })
}

/// Calculate the house position of a point.
///
/// # Arguments
/// * `armc` - ARMC (sidereal time in degrees)
/// * `latitude` - Geographic latitude
/// * `obliquity` - Obliquity of ecliptic
/// * `system` - House system
/// * `longitude` - Ecliptic longitude of the point
/// * `ecliptic_latitude` - Ecliptic latitude of the point
///
/// # Returns
/// House position as a decimal (e.g., 1.5 = middle of 1st house).
pub fn house_pos(
    armc: f64,
    latitude: f64,
    obliquity: f64,
    system: HouseSystem,
    longitude: f64,
    ecliptic_latitude: f64,
) -> Result<f64> {
    let mut xpin = [longitude, ecliptic_latitude];
    let mut serr = [0i8; 256];

    let pos = unsafe {
        swisseph_sys::swe_house_pos(
            armc,
            latitude,
            obliquity,
            system.as_char(),
            xpin.as_mut_ptr(),
            serr.as_mut_ptr(),
        )
    };

    if pos < 0.0 {
        let msg = unsafe { error_from_buffer(&serr) };
        return Err(Error::Calculation(msg));
    }

    Ok(pos)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::date::{julday, Calendar};

    #[test]
    fn test_houses_placidus() {
        let jd = julday(2024, 1, 1, 12.0, Calendar::Gregorian);
        // New York coordinates
        let cusps = houses(jd, 40.7128, -74.0060, HouseSystem::Placidus).unwrap();

        // ASC should be in a reasonable range
        assert!(cusps.ascendant >= 0.0 && cusps.ascendant < 360.0);
        assert!(cusps.mc >= 0.0 && cusps.mc < 360.0);

        // All 12 cusps should be valid
        for i in 1..=12 {
            assert!(cusps.cusp(i) >= 0.0 && cusps.cusp(i) < 360.0);
        }
    }

    #[test]
    fn test_houses_whole_sign() {
        let jd = julday(2024, 1, 1, 12.0, Calendar::Gregorian);
        let cusps = houses(jd, 40.7128, -74.0060, HouseSystem::WholeSign).unwrap();

        // In whole sign houses, each house cusp should be exactly 30° apart
        for i in 1..12 {
            let diff = (cusps.cusp(i + 1) - cusps.cusp(i) + 360.0) % 360.0;
            assert!((diff - 30.0).abs() < 0.01);
        }
    }

    #[test]
    fn test_different_house_systems() {
        let jd = julday(2024, 1, 1, 12.0, Calendar::Gregorian);
        let lat = 40.7128;
        let lon = -74.0060;

        // All these should work without error
        houses(jd, lat, lon, HouseSystem::Placidus).unwrap();
        houses(jd, lat, lon, HouseSystem::Koch).unwrap();
        houses(jd, lat, lon, HouseSystem::Equal).unwrap();
        houses(jd, lat, lon, HouseSystem::WholeSign).unwrap();
        houses(jd, lat, lon, HouseSystem::Campanus).unwrap();
    }
}
