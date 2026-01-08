//! Celestial body definitions.

use crate::error::{Error, Result};

/// Celestial bodies that can be calculated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum Body {
    // Main planets
    Sun = 0,
    Moon = 1,
    Mercury = 2,
    Venus = 3,
    Mars = 4,
    Jupiter = 5,
    Saturn = 6,
    Uranus = 7,
    Neptune = 8,
    Pluto = 9,

    // Lunar nodes
    MeanNode = 10,
    TrueNode = 11,

    // Lunar apogee (Black Moon Lilith)
    MeanApogee = 12,
    OsculatingApogee = 13,

    // Earth (for heliocentric calculations)
    Earth = 14,

    // Centaurs
    Chiron = 15,
    Pholus = 16,

    // Main asteroids
    Ceres = 17,
    Pallas = 18,
    Juno = 19,
    Vesta = 20,

    // Interpolated lunar apogee/perigee
    InterpretedApogee = 21,
    InterpretedPerigee = 22,
}

impl Body {
    /// Convert to the raw integer value used by the C library.
    #[inline]
    pub fn as_raw(self) -> i32 {
        self as i32
    }

    /// Create from a raw integer value.
    pub fn from_raw(value: i32) -> Result<Self> {
        match value {
            0 => Ok(Body::Sun),
            1 => Ok(Body::Moon),
            2 => Ok(Body::Mercury),
            3 => Ok(Body::Venus),
            4 => Ok(Body::Mars),
            5 => Ok(Body::Jupiter),
            6 => Ok(Body::Saturn),
            7 => Ok(Body::Uranus),
            8 => Ok(Body::Neptune),
            9 => Ok(Body::Pluto),
            10 => Ok(Body::MeanNode),
            11 => Ok(Body::TrueNode),
            12 => Ok(Body::MeanApogee),
            13 => Ok(Body::OsculatingApogee),
            14 => Ok(Body::Earth),
            15 => Ok(Body::Chiron),
            16 => Ok(Body::Pholus),
            17 => Ok(Body::Ceres),
            18 => Ok(Body::Pallas),
            19 => Ok(Body::Juno),
            20 => Ok(Body::Vesta),
            21 => Ok(Body::InterpretedApogee),
            22 => Ok(Body::InterpretedPerigee),
            _ => Err(Error::InvalidBody(value)),
        }
    }

    /// Get the English name of this body.
    pub fn name(self) -> &'static str {
        match self {
            Body::Sun => "Sun",
            Body::Moon => "Moon",
            Body::Mercury => "Mercury",
            Body::Venus => "Venus",
            Body::Mars => "Mars",
            Body::Jupiter => "Jupiter",
            Body::Saturn => "Saturn",
            Body::Uranus => "Uranus",
            Body::Neptune => "Neptune",
            Body::Pluto => "Pluto",
            Body::MeanNode => "Mean Node",
            Body::TrueNode => "True Node",
            Body::MeanApogee => "Mean Apogee",
            Body::OsculatingApogee => "Osculating Apogee",
            Body::Earth => "Earth",
            Body::Chiron => "Chiron",
            Body::Pholus => "Pholus",
            Body::Ceres => "Ceres",
            Body::Pallas => "Pallas",
            Body::Juno => "Juno",
            Body::Vesta => "Vesta",
            Body::InterpretedApogee => "Interpolated Apogee",
            Body::InterpretedPerigee => "Interpolated Perigee",
        }
    }
}

impl std::fmt::Display for Body {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name())
    }
}

/// Fictitious bodies (Uranian planets, etc.)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum FictitiousBody {
    Cupido = 40,
    Hades = 41,
    Zeus = 42,
    Kronos = 43,
    Apollon = 44,
    Admetos = 45,
    Vulkanus = 46,
    Poseidon = 47,
    Isis = 48,
    Nibiru = 49,
    Harrington = 50,
    NeptuneLeverrier = 51,
    NeptuneAdams = 52,
    PlutoLowell = 53,
    PlutoPickering = 54,
    Vulcan = 55,
    WhiteMoon = 56,
    Proserpina = 57,
    Waldemath = 58,
}

impl FictitiousBody {
    /// Convert to the raw integer value used by the C library.
    #[inline]
    pub fn as_raw(self) -> i32 {
        self as i32
    }
}

/// Asteroid by catalog number.
///
/// Use `Asteroid::new(number)` to create an asteroid body.
/// The number is the asteroid's catalog number (e.g., 1 for Ceres, 433 for Eros).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Asteroid(pub i32);

impl Asteroid {
    /// Create a new asteroid from its catalog number.
    pub fn new(number: i32) -> Self {
        Asteroid(number)
    }

    /// Convert to the raw integer value used by the C library.
    #[inline]
    pub fn as_raw(self) -> i32 {
        swisseph_sys::SE_AST_OFFSET as i32 + self.0
    }
}

/// Any calculable body (planet, asteroid, or fictitious).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AnyBody {
    Planet(Body),
    Fictitious(FictitiousBody),
    Asteroid(Asteroid),
}

impl AnyBody {
    /// Convert to the raw integer value used by the C library.
    pub fn as_raw(self) -> i32 {
        match self {
            AnyBody::Planet(b) => b.as_raw(),
            AnyBody::Fictitious(b) => b.as_raw(),
            AnyBody::Asteroid(a) => a.as_raw(),
        }
    }
}

impl From<Body> for AnyBody {
    fn from(body: Body) -> Self {
        AnyBody::Planet(body)
    }
}

impl From<FictitiousBody> for AnyBody {
    fn from(body: FictitiousBody) -> Self {
        AnyBody::Fictitious(body)
    }
}

impl From<Asteroid> for AnyBody {
    fn from(asteroid: Asteroid) -> Self {
        AnyBody::Asteroid(asteroid)
    }
}
