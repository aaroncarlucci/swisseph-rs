//! Calculation flags and options.

use bitflags::bitflags;

bitflags! {
    /// Flags for controlling calculation behavior.
    ///
    /// Combine flags using the `|` operator:
    /// ```ignore
    /// let flags = CalcFlags::SPEED | CalcFlags::EQUATORIAL;
    /// ```
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct CalcFlags: i32 {
        /// Use JPL ephemeris (requires DE files).
        const JPLEPH = 1;
        /// Use Swiss Ephemeris (default).
        const SWIEPH = 2;
        /// Use Moshier ephemeris (lower precision, no files needed).
        const MOSEPH = 4;

        /// Return heliocentric positions.
        const HELIOCENTRIC = 8;
        /// Return true/geometric position (not apparent).
        const TRUE_POSITION = 16;
        /// Use J2000 equinox (no precession).
        const J2000 = 32;
        /// No nutation (mean equinox of date).
        const NO_NUTATION = 64;
        /// Calculate speed values.
        const SPEED = 256;
        /// Turn off gravitational deflection.
        const NO_GRAVITATIONAL_DEFLECTION = 512;
        /// Turn off aberration of light.
        const NO_ABERRATION = 1024;
        /// Astrometric position (no aberration or deflection).
        const ASTROMETRIC = 512 | 1024;
        /// Return equatorial coordinates (RA/Dec).
        const EQUATORIAL = 2048;
        /// Return Cartesian coordinates (X/Y/Z).
        const CARTESIAN = 4096;
        /// Return values in radians (not degrees).
        const RADIANS = 8192;
        /// Barycentric position.
        const BARYCENTRIC = 16384;
        /// Topocentric position (requires swe_set_topo).
        const TOPOCENTRIC = 32768;
        /// Sidereal zodiac (requires swe_set_sid_mode).
        const SIDEREAL = 65536;
        /// ICRS reference frame.
        const ICRS = 131072;
        /// JPL Horizons compatibility mode.
        const JPL_HORIZONS = 262144;
    }
}

impl Default for CalcFlags {
    fn default() -> Self {
        CalcFlags::SWIEPH
    }
}

/// House system types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HouseSystem {
    /// Placidus (most common in Western astrology)
    Placidus,
    /// Koch
    Koch,
    /// Porphyrius
    Porphyrius,
    /// Regiomontanus
    Regiomontanus,
    /// Campanus
    Campanus,
    /// Equal houses (from Ascendant)
    Equal,
    /// Vehlow equal houses
    VehlowEqual,
    /// Whole sign houses
    WholeSign,
    /// Meridian houses (Axial)
    Meridian,
    /// Horizontal (Azimuthal)
    Horizontal,
    /// Polich/Page (Topocentric)
    Topocentric,
    /// Alcabitius
    Alcabitius,
    /// Morinus
    Morinus,
    /// Krusinski-Pisa
    KrusinskiPisa,
    /// Gauquelin sectors
    Gauquelin,
    /// APC houses
    Apc,
    /// Sunshine houses (Makransky)
    Sunshine,
    /// Sunshine/Treindl houses
    SunshineTreindl,
    /// Pullen SD (sinusoidal delta)
    PullenSd,
    /// Pullen SR (sinusoidal ratio)
    PullenSr,
    /// Sripati
    Sripati,
    /// Carter Poli-Equatorial
    Carter,
}

impl HouseSystem {
    /// Convert to the character code used by the C library.
    pub fn as_char(self) -> i32 {
        match self {
            HouseSystem::Placidus => b'P' as i32,
            HouseSystem::Koch => b'K' as i32,
            HouseSystem::Porphyrius => b'O' as i32,
            HouseSystem::Regiomontanus => b'R' as i32,
            HouseSystem::Campanus => b'C' as i32,
            HouseSystem::Equal => b'E' as i32,
            HouseSystem::VehlowEqual => b'V' as i32,
            HouseSystem::WholeSign => b'W' as i32,
            HouseSystem::Meridian => b'X' as i32,
            HouseSystem::Horizontal => b'H' as i32,
            HouseSystem::Topocentric => b'T' as i32,
            HouseSystem::Alcabitius => b'B' as i32,
            HouseSystem::Morinus => b'M' as i32,
            HouseSystem::KrusinskiPisa => b'U' as i32,
            HouseSystem::Gauquelin => b'G' as i32,
            HouseSystem::Apc => b'Y' as i32,
            HouseSystem::Sunshine => b'i' as i32,
            HouseSystem::SunshineTreindl => b'I' as i32,
            HouseSystem::PullenSd => b'Q' as i32,
            HouseSystem::PullenSr => b'L' as i32,
            HouseSystem::Sripati => b'S' as i32,
            HouseSystem::Carter => b'F' as i32,
        }
    }

    /// Get the name of this house system.
    pub fn name(self) -> &'static str {
        match self {
            HouseSystem::Placidus => "Placidus",
            HouseSystem::Koch => "Koch",
            HouseSystem::Porphyrius => "Porphyrius",
            HouseSystem::Regiomontanus => "Regiomontanus",
            HouseSystem::Campanus => "Campanus",
            HouseSystem::Equal => "Equal",
            HouseSystem::VehlowEqual => "Vehlow Equal",
            HouseSystem::WholeSign => "Whole Sign",
            HouseSystem::Meridian => "Meridian",
            HouseSystem::Horizontal => "Horizontal",
            HouseSystem::Topocentric => "Topocentric",
            HouseSystem::Alcabitius => "Alcabitius",
            HouseSystem::Morinus => "Morinus",
            HouseSystem::KrusinskiPisa => "Krusinski-Pisa",
            HouseSystem::Gauquelin => "Gauquelin",
            HouseSystem::Apc => "APC",
            HouseSystem::Sunshine => "Sunshine",
            HouseSystem::SunshineTreindl => "Sunshine/Treindl",
            HouseSystem::PullenSd => "Pullen SD",
            HouseSystem::PullenSr => "Pullen SR",
            HouseSystem::Sripati => "Sripati",
            HouseSystem::Carter => "Carter",
        }
    }
}

impl std::fmt::Display for HouseSystem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name())
    }
}

/// Sidereal modes (ayanamsa systems).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum Ayanamsa {
    FaganBradley = 0,
    Lahiri = 1,
    DeLuce = 2,
    Raman = 3,
    Ushashashi = 4,
    Krishnamurti = 5,
    DjwhalKhul = 6,
    Yukteshwar = 7,
    JnBhasin = 8,
    BabylonianKugler1 = 9,
    BabylonianKugler2 = 10,
    BabylonianKugler3 = 11,
    BabylonianHuber = 12,
    BabylonianEtpsc = 13,
    Aldebaran15Tau = 14,
    Hipparchos = 15,
    Sassanian = 16,
    GalacticCenter0Sag = 17,
    J2000 = 18,
    J1900 = 19,
    B1950 = 20,
    SuryaSiddhanta = 21,
    SuryaSiddhantaMsun = 22,
    Aryabhata = 23,
    AryabhataMsun = 24,
    SsRevati = 25,
    SsCitra = 26,
    TrueCitra = 27,
    TrueRevati = 28,
    TruePushya = 29,
    GalacticCenterGilbrand = 30,
    GalacticEquatorIau1958 = 31,
    GalacticEquatorTrue = 32,
    GalacticEquatorMula = 33,
    GalacticAlignMardyks = 34,
    TrueMula = 35,
    GalacticCenterMulaWilhelm = 36,
    Aryabhata522 = 37,
    BabylonianBritton = 38,
    TrueSheoran = 39,
    GalacticCenterCochrane = 40,
    GalacticEquatorFiorenza = 41,
    ValensMoon = 42,
    Lahiri1940 = 43,
    LahiriVp285 = 44,
    KrishnamurtiVp291 = 45,
    LahiriIcrc = 46,
}

impl Ayanamsa {
    /// Convert to the raw integer value used by the C library.
    #[inline]
    pub fn as_raw(self) -> i32 {
        self as i32
    }

    /// Get the name of this ayanamsa.
    pub fn name(self) -> &'static str {
        match self {
            Ayanamsa::FaganBradley => "Fagan-Bradley",
            Ayanamsa::Lahiri => "Lahiri",
            Ayanamsa::DeLuce => "De Luce",
            Ayanamsa::Raman => "Raman",
            Ayanamsa::Ushashashi => "Ushashashi",
            Ayanamsa::Krishnamurti => "Krishnamurti",
            Ayanamsa::DjwhalKhul => "Djwhal Khul",
            Ayanamsa::Yukteshwar => "Yukteshwar",
            Ayanamsa::JnBhasin => "J.N. Bhasin",
            Ayanamsa::BabylonianKugler1 => "Babylonian (Kugler 1)",
            Ayanamsa::BabylonianKugler2 => "Babylonian (Kugler 2)",
            Ayanamsa::BabylonianKugler3 => "Babylonian (Kugler 3)",
            Ayanamsa::BabylonianHuber => "Babylonian (Huber)",
            Ayanamsa::BabylonianEtpsc => "Babylonian (ETPSC)",
            Ayanamsa::Aldebaran15Tau => "Aldebaran 15° Tau",
            Ayanamsa::Hipparchos => "Hipparchos",
            Ayanamsa::Sassanian => "Sassanian",
            Ayanamsa::GalacticCenter0Sag => "Galactic Center 0° Sag",
            Ayanamsa::J2000 => "J2000",
            Ayanamsa::J1900 => "J1900",
            Ayanamsa::B1950 => "B1950",
            Ayanamsa::SuryaSiddhanta => "Surya Siddhanta",
            Ayanamsa::SuryaSiddhantaMsun => "Surya Siddhanta (Mean Sun)",
            Ayanamsa::Aryabhata => "Aryabhata",
            Ayanamsa::AryabhataMsun => "Aryabhata (Mean Sun)",
            Ayanamsa::SsRevati => "SS Revati",
            Ayanamsa::SsCitra => "SS Citra",
            Ayanamsa::TrueCitra => "True Citra",
            Ayanamsa::TrueRevati => "True Revati",
            Ayanamsa::TruePushya => "True Pushya",
            Ayanamsa::GalacticCenterGilbrand => "Galactic Center (Gilbrand)",
            Ayanamsa::GalacticEquatorIau1958 => "Galactic Equator (IAU 1958)",
            Ayanamsa::GalacticEquatorTrue => "Galactic Equator (True)",
            Ayanamsa::GalacticEquatorMula => "Galactic Equator (Mula)",
            Ayanamsa::GalacticAlignMardyks => "Galactic Alignment (Mardyks)",
            Ayanamsa::TrueMula => "True Mula",
            Ayanamsa::GalacticCenterMulaWilhelm => "Galactic Center (Mula/Wilhelm)",
            Ayanamsa::Aryabhata522 => "Aryabhata 522",
            Ayanamsa::BabylonianBritton => "Babylonian (Britton)",
            Ayanamsa::TrueSheoran => "True Sheoran",
            Ayanamsa::GalacticCenterCochrane => "Galactic Center (Cochrane)",
            Ayanamsa::GalacticEquatorFiorenza => "Galactic Equator (Fiorenza)",
            Ayanamsa::ValensMoon => "Valens Moon",
            Ayanamsa::Lahiri1940 => "Lahiri 1940",
            Ayanamsa::LahiriVp285 => "Lahiri VP285",
            Ayanamsa::KrishnamurtiVp291 => "Krishnamurti VP291",
            Ayanamsa::LahiriIcrc => "Lahiri ICRC",
        }
    }
}

impl std::fmt::Display for Ayanamsa {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name())
    }
}

/// Calendar type for date conversions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Calendar {
    /// Julian calendar (before Oct 15, 1582).
    Julian,
    /// Gregorian calendar (after Oct 15, 1582).
    #[default]
    Gregorian,
}

impl Calendar {
    /// Convert to the integer flag used by the C library.
    pub fn as_raw(self) -> i32 {
        match self {
            Calendar::Julian => 0,
            Calendar::Gregorian => 1,
        }
    }
}
