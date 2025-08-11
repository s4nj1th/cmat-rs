<div align="center">
    <h1>cmat-rs</h1>
</div>

A high-performance Rust implementation of the classic Matrix "digital rain" effect.
Built with [crossterm](https://crates.io/crates/crossterm) for smooth terminal graphics and dynamic behavior.

## Installation

Clone the repository and build with Cargo:

```bash
git clone https://github.com/s4nj1th/cmat-rs.git
cd cmat-rs
cargo build --release
```

Or use the included **Makefile** for convenience:

```bash
make build
```

### Installing system-wide

```bash
sudo make install
```

This installs `cmat-rs` to `/usr/local/bin` so it can be run from anywhere:

```bash
cmat-rs
```

## Usage

Run directly from Cargo:

```bash
cargo run --release
```

Or after installing:

```bash
cmat-rs
```

## Requirements

- Rust
- A terminal that supports ANSI escape sequences
- GNU Make

## License

This project is licensed under the [GNU GPLv3](./COPYING).
