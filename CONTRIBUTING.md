# Contributing to tigOS

Thank you for your interest in contributing to **tigOS**!

## Development & Simulator Setup

1. Install prerequisites on macOS:
   - `brew install qemu`
   - Rust via `rustup` with the `aarch64-unknown-uefi` target (`rustup target add aarch64-unknown-uefi`)
2. Build and run the simulator:
   ```bash
   ./scripts/run-sim.sh
   ```
   Or run headless for automated/CI verification:
   ```bash
   ./scripts/run-sim.sh --headless
   ```

## Guidelines

- **Keep `tigos-abi` minimal and `#![no_std]`**: Changes to ABI types affect both the bootloader and kernel.
- **Verify zero warnings & boot tests**: Run `./scripts/test-sim.sh` before opening a pull request (enforces `-D warnings` and verifies `sysinfo`, `mem`, `vm-test`, `uhi`, `caps`, `ipc-test`, `workspace`, and `shutdown` inside headless QEMU).
- **Issues & Pull Requests**: Open an issue to discuss architectural changes before large PRs.

## License

All contributions are licensed under the [MIT License](LICENSE).
