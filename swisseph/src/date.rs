//! Date and time conversion functions.

use crate::error::{Error, Result};

// Re-export Calendar from flags for convenience
pub use crate::flags::Calendar;

/// Convert a calendar date to Julian Day number.
///
/// # Arguments
/// * `year` - Year (negative for BCE)
/// * `month` - Month (1-12)
/// * `day` - Day of month (1-31)
/// * `hour` - Hour as decimal (0.0-24.0, e.g., 14.5 for 2:30 PM)
/// * `calendar` - Calendar type (Gregorian or Julian)
///
/// # Returns
/// Julian Day number (JD)
///
/// # Example
/// ```
/// use swisseph::date::{julday, Calendar};
///
/// // January 1, 2000 at noon (J2000.0 epoch)
/// let jd = julday(2000, 1, 1, 12.0, Calendar::Gregorian);
/// assert!((jd - 2451545.0).abs() < 0.0001);
/// ```
pub fn julday(year: i32, month: i32, day: i32, hour: f64, calendar: Calendar) -> f64 {
    unsafe { swisseph_sys::swe_julday(year, month, day, hour, calendar.as_raw()) }
}

/// Date components returned by [`revjul`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DateComponents {
    pub year: i32,
    pub month: i32,
    pub day: i32,
    /// Hour as decimal (0.0-24.0)
    pub hour: f64,
}

impl DateComponents {
    /// Get the hour, minute, and second from the decimal hour.
    pub fn time_components(&self) -> (i32, i32, f64) {
        let hours = self.hour.floor() as i32;
        let minutes_frac = (self.hour - hours as f64) * 60.0;
        let minutes = minutes_frac.floor() as i32;
        let seconds = (minutes_frac - minutes as f64) * 60.0;
        (hours, minutes, seconds)
    }
}

/// Convert a Julian Day number to calendar date.
///
/// # Arguments
/// * `jd` - Julian Day number
/// * `calendar` - Calendar type (Gregorian or Julian)
///
/// # Returns
/// Date components (year, month, day, hour)
///
/// # Example
/// ```
/// use swisseph::date::{revjul, Calendar};
///
/// let date = revjul(2451545.0, Calendar::Gregorian);
/// assert_eq!(date.year, 2000);
/// assert_eq!(date.month, 1);
/// assert_eq!(date.day, 1);
/// assert!((date.hour - 12.0).abs() < 0.0001);
/// ```
pub fn revjul(jd: f64, calendar: Calendar) -> DateComponents {
    let mut year: i32 = 0;
    let mut month: i32 = 0;
    let mut day: i32 = 0;
    let mut hour: f64 = 0.0;

    unsafe {
        swisseph_sys::swe_revjul(
            jd,
            calendar.as_raw(),
            &mut year,
            &mut month,
            &mut day,
            &mut hour,
        );
    }

    DateComponents {
        year,
        month,
        day,
        hour,
    }
}

/// Convert UTC to Julian Day numbers.
///
/// # Arguments
/// * `year` - Year
/// * `month` - Month (1-12)
/// * `day` - Day of month
/// * `hour` - Hour (0-23)
/// * `minute` - Minute (0-59)
/// * `second` - Second (0.0-60.0, allows leap seconds)
/// * `calendar` - Calendar type
///
/// # Returns
/// Tuple of (Julian Day ET, Julian Day UT) on success.
///
/// Note: ET (Ephemeris Time) = TT (Terrestrial Time) for modern dates.
/// UT (Universal Time) differs from ET by Delta T.
pub fn utc_to_jd(
    year: i32,
    month: i32,
    day: i32,
    hour: i32,
    minute: i32,
    second: f64,
    calendar: Calendar,
) -> Result<(f64, f64)> {
    let mut dret = [0.0f64; 2];
    let mut serr = [0i8; 256];

    let result = unsafe {
        swisseph_sys::swe_utc_to_jd(
            year,
            month,
            day,
            hour,
            minute,
            second,
            calendar.as_raw(),
            dret.as_mut_ptr(),
            serr.as_mut_ptr(),
        )
    };

    if result < 0 {
        let msg = unsafe { crate::error::error_from_buffer(&serr) };
        return Err(Error::InvalidDate(msg));
    }

    Ok((dret[0], dret[1]))
}

/// UTC components returned by [`jd_to_utc`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UtcComponents {
    pub year: i32,
    pub month: i32,
    pub day: i32,
    pub hour: i32,
    pub minute: i32,
    pub second: f64,
}

/// Convert Julian Day (ET/TT) to UTC.
///
/// # Arguments
/// * `jd_et` - Julian Day in Ephemeris Time (TT)
/// * `calendar` - Calendar type
///
/// # Returns
/// UTC date/time components
pub fn jdet_to_utc(jd_et: f64, calendar: Calendar) -> UtcComponents {
    let mut year: i32 = 0;
    let mut month: i32 = 0;
    let mut day: i32 = 0;
    let mut hour: i32 = 0;
    let mut minute: i32 = 0;
    let mut second: f64 = 0.0;

    unsafe {
        swisseph_sys::swe_jdet_to_utc(
            jd_et,
            calendar.as_raw(),
            &mut year,
            &mut month,
            &mut day,
            &mut hour,
            &mut minute,
            &mut second,
        );
    }

    UtcComponents {
        year,
        month,
        day,
        hour,
        minute,
        second,
    }
}

/// Convert Julian Day (UT1) to UTC.
///
/// # Arguments
/// * `jd_ut` - Julian Day in Universal Time
/// * `calendar` - Calendar type
///
/// # Returns
/// UTC date/time components
pub fn jdut1_to_utc(jd_ut: f64, calendar: Calendar) -> UtcComponents {
    let mut year: i32 = 0;
    let mut month: i32 = 0;
    let mut day: i32 = 0;
    let mut hour: i32 = 0;
    let mut minute: i32 = 0;
    let mut second: f64 = 0.0;

    unsafe {
        swisseph_sys::swe_jdut1_to_utc(
            jd_ut,
            calendar.as_raw(),
            &mut year,
            &mut month,
            &mut day,
            &mut hour,
            &mut minute,
            &mut second,
        );
    }

    UtcComponents {
        year,
        month,
        day,
        hour,
        minute,
        second,
    }
}

/// Get Delta T (difference between TT and UT) for a given Julian Day.
///
/// Delta T = TT - UT1
///
/// # Arguments
/// * `jd` - Julian Day number
///
/// # Returns
/// Delta T in days
pub fn deltat(jd: f64) -> f64 {
    unsafe { swisseph_sys::swe_deltat(jd) }
}

/// Get the day of week for a Julian Day.
///
/// # Returns
/// 0 = Monday, 1 = Tuesday, ..., 6 = Sunday
pub fn day_of_week(jd: f64) -> i32 {
    unsafe { swisseph_sys::swe_day_of_week(jd) }
}

/// Get the sidereal time at Greenwich for a given Julian Day.
///
/// # Arguments
/// * `jd_ut` - Julian Day in Universal Time
///
/// # Returns
/// Sidereal time in hours (0-24)
pub fn sidtime(jd_ut: f64) -> f64 {
    unsafe { swisseph_sys::swe_sidtime(jd_ut) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_julday_j2000() {
        let jd = julday(2000, 1, 1, 12.0, Calendar::Gregorian);
        assert!((jd - 2451545.0).abs() < 0.0001);
    }

    #[test]
    fn test_revjul_roundtrip() {
        let jd = 2460000.5;
        let date = revjul(jd, Calendar::Gregorian);
        let jd2 = julday(date.year, date.month, date.day, date.hour, Calendar::Gregorian);
        assert!((jd - jd2).abs() < 0.0001);
    }

    #[test]
    fn test_day_of_week() {
        // January 1, 2024 was a Monday
        let jd = julday(2024, 1, 1, 12.0, Calendar::Gregorian);
        assert_eq!(day_of_week(jd), 0); // Monday = 0
    }
}
