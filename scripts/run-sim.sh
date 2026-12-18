#!/usr/bin/env bash
set -euo pipefail

export PATH="$HOME/.cargo/bin:$PATH"

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ESP_DIR="$ROOT_DIR/build/esp"
EFI_BIN="$ROOT_DIR/target/aarch64-unknown-uefi/release/tigos-boot-uefi.efi"

HEADLESS=0
if [[ "${1:-}" == "--headless" ]]; then
  HEADLESS=1
fi

if ! command -v cargo >/dev/null 2>&1; then
  echo "Error: cargo not found in PATH ($PATH)" >&2
  exit 1
fi

if ! command -v qemu-system-aarch64 >/dev/null 2>&1; then
  echo "Error: qemu-system-aarch64 not found. Install with: brew install qemu" >&2
  exit 1
fi

QEMU_PREFIX="$(brew --prefix qemu 2>/dev/null || dirname "$(dirname "$(command -v qemu-system-aarch64)")")"
UEFI_FW="$QEMU_PREFIX/share/qemu/edk2-aarch64-code.fd"
if [[ ! -f "$UEFI_FW" ]]; then
  echo "Error: UEFI firmware not found at $UEFI_FW" >&2
  exit 1
fi

echo "[TigOS] Building aarch64-unknown-uefi image..."
cargo build --manifest-path "$ROOT_DIR/Cargo.toml" --release --target aarch64-unknown-uefi -p tigos-boot-uefi

mkdir -p "$ESP_DIR/EFI/BOOT"
cp "$EFI_BIN" "$ESP_DIR/EFI/BOOT/BOOTAA64.EFI"

QEMU_ARGS=(
  -M virt
  -cpu cortex-a72
  -m 512M
  -drive "if=pflash,format=raw,readonly=on,file=$UEFI_FW"
  -drive "format=raw,file=fat:rw:$ESP_DIR"
  -device ramfb
  -device virtio-rng-device
)

if [[ "$HEADLESS" -eq 1 ]]; then
  echo "[TigOS] Starting QEMU simulator (headless serial mode)..."
  exec qemu-system-aarch64 "${QEMU_ARGS[@]}" -display none -serial stdio -monitor none
else
  echo "[TigOS] Starting QEMU simulator (macOS Cocoa display + serial shell)..."
  exec qemu-system-aarch64 "${QEMU_ARGS[@]}" -display cocoa -serial mon:stdio
fi
