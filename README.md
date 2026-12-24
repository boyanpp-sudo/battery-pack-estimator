[![Listed on Rustyard](https://rustyard.store/badge.svg)](https://rustyard.store/apps/battery-pack-estimator/)

# battery-pack-estimator

A 2D battery pack layout and wiring visualizer built with Rust and `egui`, designed for non-crossing series links, intra-series busbar routing, and real-time collision checks.

## Security & VirusTotal Scan

![VirusTotal scan for pack-estimator-windows-x64.exe](assets/virustotal_pack_estimate.png)

## Download (Windows EXE)

1. Go to **Releases** on `boyanpp-sudo/battery-pack-estimator`.
2. Download `pack-estimator-windows-x64.exe` (or the `.exe` attached to the latest `v*` release).
3. Double-click to run—no Rust toolchain required.

### Verify Build Provenance
Releases built via GitHub Actions use `actions/attest-build-provenance` so you can confirm the `.exe` came from this repository:

```bash
gh attestation verify pack-estimator-windows-x64.exe --repo boyanpp-sudo/battery-pack-estimator
```

## Features

- **Pack patterns & shapes:** Grid and hexagonal staggered cell packing across rectangular, rounded rectangle, capsule, L-shape, triangle, and rounded triangle enclosures.
- **Polarity-aware wiring plan:** Alternating group polarities with `B-` and `B+` terminal badges and hover inspection for link lengths and flags.
- **Intra-series busbars:** Nearest-neighbor MST busbar lines and weld pads connecting cells within each parallel group.
- **High-contrast series palette:** Distinct 14-hue palette (with fallback for higher series counts) to separate adjacent `S` groups.
- **Electrical audit:** Live footer flagging incomplete groups, cell/strap crossings, and maximum strap length.

## From Source (Optional)

```bash
cargo run --release
```

Checks:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## License

MIT — see [LICENSE](LICENSE).
