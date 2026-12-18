# TigOS

An independent operating system built from scratch in `no_std` Rust around an object-capability microkernel, Universal Hardware Interface (UHI), and continuous workspace architecture.

## Running the TigOS Simulator on macOS

### Prerequisites

- **QEMU** (`brew install qemu`)
- **Rust** (`rustup` with `aarch64-unknown-uefi` target)

### Quick Start

Launch TigOS in the macOS graphical simulator window (Cocoa) with an interactive serial shell in your terminal:

```bash
./scripts/run-sim.sh
```

Run in headless serial-only mode (for CI or terminal-only testing):

```bash
./scripts/run-sim.sh --headless
```

### Interactive Shell Commands

Once booted to the `tigos>` prompt, try:

- `help` — list available commands
- `sysinfo` — display CPU exception level, uptime, heap, and framebuffer geometry
- `uhi` — list Universal Hardware Interface & VirtIO MMIO discovered devices
- `caps` — inspect the Object-Capability table and run live attenuation/revocation tests
- `ipc-test` — verify capability-gated IPC send/receive and unauthorized rejection
- `workspace list` / `workspace put <key> <value>` / `workspace get <key>` — interact with the versioned workspace store
- `pillars` — show status of all 9 TigOS platform pillars
- `clear` — clear the graphical console and terminal
- `reboot` / `shutdown` — trigger PSCI system reset or power-off

## Open Source & Contributing

TigOS is open-source software licensed under the [MIT License](LICENSE). Contributions are welcome—see [CONTRIBUTING.md](CONTRIBUTING.md) and [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) to get started.
