//! Basic example demonstrating Swiss Ephemeris Rust bindings.

use swisseph::date::{julday, Calendar};
use swisseph::{
    calc_ut, get_ayanamsa_ut, houses, set_sid_mode, version, Ayanamsa, Body, CalcFlags,
    HouseSystem,
};

fn main() -> swisseph::Result<()> {
    println!("Swiss Ephemeris version: {}\n", version());

    // Define a date: January 1, 2024 at noon UT
    let jd = julday(2024, 1, 1, 12.0, Calendar::Gregorian);
    println!("Julian Day: {:.6}", jd);

    // Calculate Sun position
    let sun = calc_ut(jd, Body::Sun, CalcFlags::SPEED)?;
    println!("\n=== Sun Position (Tropical) ===");
    println!("Longitude:  {:.4}°", sun.longitude);
    println!("Latitude:   {:.4}°", sun.latitude);
    println!("Distance:   {:.6} AU", sun.distance);
    println!("Speed:      {:.4}°/day", sun.longitude_speed);
    println!(
        "Sign:       {} ({:.2}° in sign)",
        zodiac_sign_name(sun.zodiac_sign()),
        sun.sign_degree()
    );

    // Calculate Moon position
    let moon = calc_ut(jd, Body::Moon, CalcFlags::SPEED)?;
    println!("\n=== Moon Position (Tropical) ===");
    println!("Longitude:  {:.4}°", moon.longitude);
    println!("Speed:      {:.4}°/day", moon.longitude_speed);
    println!(
        "Sign:       {} ({:.2}° in sign)",
        zodiac_sign_name(moon.zodiac_sign()),
        moon.sign_degree()
    );

    // Calculate all planets
    println!("\n=== All Planets (Tropical) ===");
    let planets = [
        Body::Sun,
        Body::Moon,
        Body::Mercury,
        Body::Venus,
        Body::Mars,
        Body::Jupiter,
        Body::Saturn,
        Body::Uranus,
        Body::Neptune,
        Body::Pluto,
    ];

    for planet in planets {
        let pos = calc_ut(jd, planet, CalcFlags::SPEED)?;
        let retro = if pos.is_retrograde() { " R" } else { "" };
        println!(
            "{:10} {:>7.2}° {} {:>5.2}°/day{}",
            planet.name(),
            pos.longitude,
            zodiac_sign_abbrev(pos.zodiac_sign()),
            pos.longitude_speed,
            retro
        );
    }

    // Calculate houses for New York
    let lat = 40.7128;
    let lon = -74.0060;
    let cusps = houses(jd, lat, lon, HouseSystem::Placidus)?;

    println!("\n=== Houses (Placidus) for New York ===");
    println!("Ascendant:  {:.2}°", cusps.ascendant);
    println!("MC:         {:.2}°", cusps.mc);
    println!("Vertex:     {:.2}°", cusps.vertex);
    println!();
    for i in 1..=12 {
        println!("House {:2}:   {:>7.2}°", i, cusps.cusp(i));
    }

    // Sidereal calculations (Lahiri ayanamsa)
    set_sid_mode(Ayanamsa::Lahiri);
    let ayanamsa = get_ayanamsa_ut(jd);
    println!("\n=== Sidereal (Lahiri) ===");
    println!("Ayanamsa:   {:.4}°", ayanamsa);

    let sun_sid = calc_ut(jd, Body::Sun, CalcFlags::SPEED | CalcFlags::SIDEREAL)?;
    let moon_sid = calc_ut(jd, Body::Moon, CalcFlags::SPEED | CalcFlags::SIDEREAL)?;
    println!(
        "Sun:        {:.4}° {}",
        sun_sid.longitude,
        zodiac_sign_name(sun_sid.zodiac_sign())
    );
    println!(
        "Moon:       {:.4}° {}",
        moon_sid.longitude,
        zodiac_sign_name(moon_sid.zodiac_sign())
    );

    Ok(())
}

fn zodiac_sign_name(sign: i32) -> &'static str {
    const SIGNS: [&str; 12] = [
        "Aries",
        "Taurus",
        "Gemini",
        "Cancer",
        "Leo",
        "Virgo",
        "Libra",
        "Scorpio",
        "Sagittarius",
        "Capricorn",
        "Aquarius",
        "Pisces",
    ];
    SIGNS.get(sign as usize).unwrap_or(&"Unknown")
}

fn zodiac_sign_abbrev(sign: i32) -> &'static str {
    const ABBREVS: [&str; 12] = [
        "Ari", "Tau", "Gem", "Can", "Leo", "Vir", "Lib", "Sco", "Sag", "Cap", "Aqu", "Pis",
    ];
    ABBREVS.get(sign as usize).unwrap_or(&"???")
}
