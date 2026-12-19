#!/usr/bin/env bash
set -euo pipefail

export PATH="$HOME/.cargo/bin:$PATH"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

echo "[tigOS Test] Building with -D warnings..."
RUSTFLAGS="-D warnings" cargo build --manifest-path "$ROOT_DIR/Cargo.toml" --release --target aarch64-unknown-uefi -p tigos-boot-uefi

echo "[tigOS Test] Running automated headless QEMU regression suite..."
python3 - <<PY
import os, select, subprocess, sys, time

proc = subprocess.Popen(
    ["$ROOT_DIR/scripts/run-sim.sh", "--headless"],
    stdin=subprocess.PIPE,
    stdout=subprocess.PIPE,
    stderr=subprocess.STDOUT,
    bufsize=0,
)

os.set_blocking(proc.stdout.fileno(), False)
output = bytearray()
deadline = time.time() + 35.0

def wait_for_prompt(start_len, timeout=15.0):
    end = min(deadline, time.time() + timeout)
    while time.time() < end:
        r, _, _ = select.select([proc.stdout], [], [], 0.1)
        if r:
            chunk = proc.stdout.read(4096)
            if chunk:
                output.extend(chunk)
                sys.stdout.buffer.write(chunk)
                sys.stdout.buffer.flush()
                if b"tigos> " in output[start_len:]:
                    return True
        if proc.poll() is not None:
            return False
    return False

cmds = [
    b"sysinfo\n",
    b"mem\n",
    b"vm-test\n",
    b"uhi\n",
    b"caps\n",
    b"ipc-test\n",
    b"workspace put audit v1\n",
    b"workspace put audit v2\n",
    b"workspace get audit\n",
    b"workspace history audit\n",
    b"pillars\n",
    b"shutdown\n",
]

try:
    if not wait_for_prompt(0, 15.0):
        print("\n[FAIL] Timed out waiting for initial tigos> prompt", file=sys.stderr)
        proc.kill()
        sys.exit(1)

    for cmd in cmds:
        start = len(output)
        proc.stdin.write(cmd)
        proc.stdin.flush()
        if cmd == b"shutdown\n":
            break
        if not wait_for_prompt(start, 6.0):
            print(f"\n[FAIL] Timed out waiting for prompt after {cmd!r}", file=sys.stderr)
            proc.kill()
            sys.exit(1)

    rc = proc.wait(timeout=10)
    while True:
        chunk = proc.stdout.read(4096)
        if not chunk:
            break
        output.extend(chunk)
        sys.stdout.buffer.write(chunk)

    text = output.decode("utf-8", errors="replace")

    if rc != 0:
        print(f"\n[FAIL] QEMU exited with non-zero code {rc}", file=sys.stderr)
        sys.exit(1)

    forbidden = ["[ERR]", "[tigOS TRAP]", "[PANIC]"]
    for bad in forbidden:
        if bad in text:
            print(f"\n[FAIL] Forbidden marker found in output: {bad}", file=sys.stderr)
            sys.exit(1)

    required = [
        "[OK] MMU active (4K L0-L3)",
        "[DENIED] Double-free check: Err(AlreadyFree)",
        "magic=0x5449474f53564d32, post-unmap=None",
        "[DENIED] W^X policy (RWX): Err(WxViolation)",
        "[DENIED] Non-canonical VA: Err(NonCanonicalVa)",
        "[DENIED] Unprivileged map_4k_with_cap: Err(Cap(InsufficientRights))",
        "AddressSpace Drop reclaimed frames:",
        "IPC endpoints destroyed:",
        "leaked=0",
        "[DENIED] Non-grantable cap delegation: Err(InvalidDelegatedCap(InsufficientRights))",
        "[OK] 'audit' v2",
        "Workspace History 'audit' (2 revisions)",
        "v1 @",
        "v2 @",
    ]
    missing = [r for r in required if r not in text]
    if missing:
        print("\n[FAIL] Missing required assertions:", file=sys.stderr)
        for m in missing:
            print(f"  - {m}", file=sys.stderr)
        sys.exit(1)

    if text.count("leaked=0") < 2:
        print("\n[FAIL] Expected leaked=0 for both AddressSpace and IPC endpoints", file=sys.stderr)
        sys.exit(1)

    print("\n[PASS] All tigOS / TigKernel 0.0.2 regression checks passed!")
finally:
    if proc.poll() is None:
        proc.kill()
PY
