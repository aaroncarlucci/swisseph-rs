# Swiss Ephemeris Rust Project - Setup Guide

## Project Overview

I've successfully imported and set up your Swiss Ephemeris Rust bindings project. The project is now ready to work with, though it requires the Swiss Ephemeris C source files to compile.

## What Has Been Created

### Project Structure

```
swisseph-rs/
├── Cargo.toml                    # Workspace configuration
├── README.md                      # Complete project documentation
├── .gitignore                     # Git ignore rules
│
├── swisseph-sys/                  # Low-level FFI bindings
│   ├── Cargo.toml
│   ├── build.rs                   # Compiles C code and generates bindings
│   ├── wrapper.h                  # Header for bindgen
│   └── src/
│       └── lib.rs                 # Raw FFI bindings with tests
│
└── swisseph/                      # High-level safe API
    ├── Cargo.toml
    ├── src/
    │   ├── lib.rs                 # Main library with common exports
    │   ├── body.rs                # Celestial body definitions
    │   ├── calc.rs                # Position calculations
    │   ├── date.rs                # Date/time conversions
    │   ├── error.rs               # Error types
    │   ├── flags.rs               # Calculation flags and enums
    │   ├── houses.rs              # House calculations
    │   └── sidereal.rs            # Sidereal/ayanamsa functions
    └── examples/
        └── basic.rs               # Comprehensive example
```

## What You Need to Do Next

### Critical: Add Swiss Ephemeris C Source Files

The project won't compile until you add the Swiss Ephemeris C source files:

1. **Download Swiss Ephemeris**:
   ```bash
   cd swisseph-rs
   mkdir swisseph
   cd swisseph
   ```

2. **Get the files** from: https://www.astro.com/ftp/swisseph/

   You need these C source files:
   - swedate.c
   - swehouse.c
   - swejpl.c
   - swemmoon.c
   - swemplan.c
   - sweph.c
   - swephlib.c
   - swecl.c
   - swehel.c
   - swephexp.h (and other .h files)

3. **Download method**:
   ```bash
   # Option 1: Direct download
   wget https://www.astro.com/ftp/swisseph/swe_unix_src_2.10.03.tar.gz
   tar -xzf swe_unix_src_2.10.03.tar.gz
   mv src/* .

   # Option 2: Manual download
   # Visit https://www.astro.com/ftp/swisseph/
   # Download and extract to swisseph-rs/swisseph/
   ```

### Building the Project

Once you have the C source files:

```bash
cd swisseph-rs

# Build everything
cargo build --release

# Run tests
cargo test

# Run the example
cargo run --example basic

# Build documentation
cargo doc --open
```

## Key Features Implemented

### 1. Planetary Calculations
- Calculate positions for Sun, Moon, planets, asteroids
- Support for speed calculations (retrograde detection)
- Tropical and sidereal zodiac
- Heliocentric and geocentric positions

### 2. House Systems
- 20+ house systems (Placidus, Koch, Whole Sign, Equal, etc.)
- Calculate cusps and angles (ASC, MC, Vertex, etc.)
- House position calculations

### 3. Sidereal/Ayanamsa
- 40+ ayanamsa systems (Lahiri, Fagan-Bradley, etc.)
- Easy conversion between tropical and sidereal
- Custom ayanamsa support

### 4. Date/Time Functions
- Julian Day conversions
- UTC ↔ Julian Day conversions
- Delta T calculations
- Day of week, sidereal time

### 5. Safety & Ergonomics
- Type-safe enums for bodies, flags, house systems
- Comprehensive error handling
- Thread-safe (thread-local storage)
- Idiomatic Rust API

## Example Usage

### Basic Planetary Positions

```rust
use swisseph::{Body, CalcFlags, calc_ut};
use swisseph::date::{julday, Calendar};

let jd = julday(2024, 1, 1, 12.0, Calendar::Gregorian);
let sun = calc_ut(jd, Body::Sun, CalcFlags::SPEED)?;

println!("Sun: {:.2}°", sun.longitude);
println!("Retrograde: {}", sun.is_retrograde());
```

### House Calculations

```rust
use swisseph::{houses, HouseSystem};

let cusps = houses(jd, 40.7128, -74.0060, HouseSystem::Placidus)?;
println!("Ascendant: {:.2}°", cusps.ascendant);
```

### Sidereal Calculations

```rust
use swisseph::{set_sid_mode, Ayanamsa, CalcFlags};

set_sid_mode(Ayanamsa::Lahiri);
let sun = calc_ut(jd, Body::Sun, CalcFlags::SPEED | CalcFlags::SIDEREAL)?;
```

## Testing

The project includes comprehensive tests:

```bash
# Test FFI bindings
cargo test -p swisseph-sys

# Test high-level API
cargo test -p swisseph

# Run all tests
cargo test --all
```

## Thread Safety

The Swiss Ephemeris uses thread-local storage, so each thread needs to:
- Set its own ephemeris path
- Configure its own sidereal mode
- Set its own topocentric position

This is already handled safely by the Rust bindings.

## Optional: Ephemeris Data Files

For maximum accuracy, download ephemeris files:

```bash
mkdir -p ~/swisseph/ephe
cd ~/swisseph/ephe
# Download files from https://www.astro.com/ftp/swisseph/ephe/
```

Then in your code:
```rust
use swisseph::set_ephe_path;
set_ephe_path("/home/user/swisseph/ephe");
```

Without these files, the library uses the Moshier ephemeris (slightly less accurate but requires no data).

## Troubleshooting

### Build Errors

**Error: "No such file or directory: swisseph/swedate.c"**
- You need to add the Swiss Ephemeris C source files (see above)

**Error: "bindgen failed"**
- Install libclang: `apt install libclang-dev` (Linux) or install Xcode CLI tools (macOS)

**Error: Linking errors**
- Make sure you have a C compiler installed

### Runtime Issues

**Calculation errors**
- Check that Julian Day values are reasonable (positive, > 0)
- Verify latitude/longitude are in correct range
- For topocentric calculations, call `set_topo()` first

## Next Steps

1. **Add C source files** (required to compile)
2. **Build the project**: `cargo build`
3. **Run the example**: `cargo run --example basic`
4. **Read the docs**: `cargo doc --open`
5. **Write your own calculations** using the high-level API

## Resources

- Swiss Ephemeris docs: https://www.astro.com/swisseph/swisseph.htm
- Programmer's manual: https://www.astro.com/swisseph/swephprg.htm
- Download files: https://www.astro.com/ftp/swisseph/

## License

The project is under AGPL-3.0-or-later, matching Swiss Ephemeris licensing.
For commercial use, you may need a commercial license from Astrodienst.

---

The project is now ready to use once you add the Swiss Ephemeris C source files!
