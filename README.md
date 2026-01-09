# Swiss Ephemeris Rust Bindings

Safe, idiomatic Rust bindings to the [Swiss Ephemeris](https://www.astro.com/swisseph/) library for astronomical and astrological calculations.

## Overview

This workspace contains two crates:

- **swisseph-sys**: Raw FFI bindings to the Swiss Ephemeris C library
- **swisseph**: Safe, high-level Rust API

## Features

- 🪐 **Planetary positions**: Calculate positions of Sun, Moon, planets, asteroids, and more
- 🏠 **House systems**: Support for 20+ house systems (Placidus, Koch, Whole Sign, etc.)
- ⭐ **Sidereal zodiac**: Support for 40+ ayanamsa systems (Lahiri, Fagan-Bradley, etc.)
- 📅 **Date/time**: Julian Day conversions and delta-T calculations
- 🔒 **Thread-safe**: Each thread has isolated state (ephemeris path, sidereal mode, etc.)

## Quick Start

Add this to your `Cargo.toml`:

```toml
[dependencies]
swisseph = { path = "swisseph" }
```

Example usage:

```rust
use swisseph::{Body, CalcFlags, HouseSystem, calc_ut, houses};
use swisseph::date::{julday, Calendar};

// Calculate Sun position for January 1, 2024 at noon
let jd = julday(2024, 1, 1, 12.0, Calendar::Gregorian);
let sun = calc_ut(jd, Body::Sun, CalcFlags::SPEED)?;
println!("Sun longitude: {:.4}°", sun.longitude);

// Calculate house cusps for New York
let cusps = houses(jd, 40.7128, -74.0060, HouseSystem::Placidus)?;
println!("Ascendant: {:.2}°", cusps.ascendant);
```

## Prerequisites

To build this project, you need:

1. **Swiss Ephemeris C source code**: Download from https://www.astro.com/ftp/swisseph/
   - Place the C source files in a `swisseph/` directory at the workspace root
   - Required files: `swedate.c`, `swehouse.c`, `swejpl.c`, `swemmoon.c`, `swemplan.c`, `sweph.c`, `swephlib.c`, `swecl.c`, `swehel.c`, and the header files

2. **Rust toolchain**: Install from https://rustup.rs/

3. **C compiler**: Required for building the C library
   - Linux: `gcc` or `clang`
   - macOS: Xcode Command Line Tools
   - Windows: MSVC or MinGW

4. **Build dependencies**:
   ```bash
   # The project uses:
   # - cc = "1.2" for compiling C code
   # - bindgen = "0.71" for generating FFI bindings
   ```

## Project Structure

```
swisseph-rs/
├── swisseph/          # C library source files (you need to add these)
├── swisseph-sys/      # Raw FFI bindings
│   ├── build.rs       # Build script (compiles C code)
│   ├── wrapper.h      # Header for bindgen
│   └── src/lib.rs     # Generated bindings
└── swisseph/          # Safe Rust API
    ├── src/
    │   ├── lib.rs     # Main library
    │   ├── body.rs    # Celestial body definitions
    │   ├── calc.rs    # Position calculations
    │   ├── date.rs    # Date/time conversions
    │   ├── error.rs   # Error types
    │   ├── flags.rs   # Calculation flags
    │   ├── houses.rs  # House calculations
    │   └── sidereal.rs # Sidereal/ayanamsa functions
    └── examples/
        └── basic.rs   # Example usage
```

## Building

### Step 1: Get Swiss Ephemeris C source

```bash
# Download and extract Swiss Ephemeris
cd swisseph-rs
mkdir -p swisseph
cd swisseph
# Download files from https://www.astro.com/ftp/swisseph/
# Or use wget/curl to get the files
```

### Step 2: Build the project

```bash
cd swisseph-rs
cargo build --release
```

### Step 3: Run the example

```bash
cargo run --example basic
```

## Ephemeris Files (Optional)

For most accurate calculations, download ephemeris data files:

1. Download from: https://www.astro.com/ftp/swisseph/ephe/
2. Place files in a directory (e.g., `/usr/share/swisseph/ephe`)
3. Set the path in your code:

```rust
use swisseph::set_ephe_path;

set_ephe_path("/usr/share/swisseph/ephe");
```

Without ephemeris files, the library uses the Moshier ephemeris (slightly less accurate but requires no data files).

## Thread Safety

The Swiss Ephemeris library uses thread-local storage for all global state. Each thread gets its own:

- Ephemeris path configuration
- Sidereal mode settings
- Topocentric position
- Calculation cache

Call configuration functions (`set_ephe_path`, `set_sid_mode`, etc.) on each thread that performs calculations.

## Documentation

Run `cargo doc --open` to generate and view the full API documentation.

## Examples

### Calculate planetary positions

```rust
use swisseph::{Body, CalcFlags, calc_ut};
use swisseph::date::{julday, Calendar};

let jd = julday(2024, 1, 1, 12.0, Calendar::Gregorian);

// Calculate Sun
let sun = calc_ut(jd, Body::Sun, CalcFlags::SPEED)?;
println!("Sun: {:.2}° (speed: {:.2}°/day)",
         sun.longitude, sun.longitude_speed);

// Calculate Moon
let moon = calc_ut(jd, Body::Moon, CalcFlags::SPEED)?;
println!("Moon: {:.2}°", moon.longitude);
```

### Calculate houses

```rust
use swisseph::{houses, HouseSystem};
use swisseph::date::{julday, Calendar};

let jd = julday(2024, 1, 1, 12.0, Calendar::Gregorian);
let cusps = houses(jd, 40.7128, -74.0060, HouseSystem::Placidus)?;

println!("Ascendant: {:.2}°", cusps.ascendant);
println!("MC: {:.2}°", cusps.mc);

for i in 1..=12 {
    println!("House {}: {:.2}°", i, cusps.cusp(i));
}
```

### Sidereal calculations

```rust
use swisseph::{set_sid_mode, get_ayanamsa_ut, calc_ut};
use swisseph::{Ayanamsa, Body, CalcFlags};
use swisseph::date::{julday, Calendar};

// Set Lahiri ayanamsa
set_sid_mode(Ayanamsa::Lahiri);

let jd = julday(2024, 1, 1, 12.0, Calendar::Gregorian);

// Get ayanamsa value
let ayanamsa = get_ayanamsa_ut(jd);
println!("Ayanamsa: {:.4}°", ayanamsa);

// Calculate sidereal position
let sun = calc_ut(jd, Body::Sun, CalcFlags::SPEED | CalcFlags::SIDEREAL)?;
println!("Sun (sidereal): {:.4}°", sun.longitude);
```

## License

Swiss Ephemeris is dual-licensed:
- **AGPL-3.0-or-later**: Free for open source projects
- **Commercial license**: Required for closed-source commercial use

See https://www.astro.com/swisseph/ for license details.

These Rust bindings are also licensed under AGPL-3.0-or-later.

## Credits

- Swiss Ephemeris by Astrodienst AG: https://www.astro.com/swisseph/
- Rust bindings created with Claude Code

## Resources

- Swiss Ephemeris Documentation: https://www.astro.com/swisseph/swisseph.htm
- Ephemeris Files: https://www.astro.com/ftp/swisseph/ephe/
- Swiss Ephemeris Programmer's Manual: https://www.astro.com/swisseph/swephprg.htm
