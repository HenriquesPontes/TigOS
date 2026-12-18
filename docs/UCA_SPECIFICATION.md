# UCA Specification (v0.1 Draft)

**Universal Computing Architecture — Open Architectural Standard**

This document specifies the core abstractions of UCA and maps them to the v0.1 reference ABI in [`crates/tigos-abi/src/lib.rs`](../crates/tigos-abi/src/lib.rs).

---

## 1. Conformance & Separation

- **UCA** defines the abstract interfaces, security invariants, and data contracts.
- **TigOS** (`TigKernel`, `TigRuntime`, `Tig Intelligence`, `Tig Connect`, `Tig Studio`, `Tig Design`) is the reference operating system implementing UCA.
- Any compliant UCA kernel or runtime MUST enforce the capability invariants in Section 3 regardless of target CPU architecture (`aarch64`, `x86_64`, `riscv64`).

## 2. Boot & Platform Handoff Contract (`BootInfo`)

A UCA-compliant bootloader hands off immutable platform discovery metadata to the kernel via `BootInfo`:
- `framebuffer: FramebufferInfo` — linear pixel buffer base, byte size, width, height, scanline stride, and `PixelFormat` (`Bgrx` | `Rgbx`).
- `memory_map: MemoryMap` — physical regions classified as `Usable`, `Reserved`, `Bootloader`, or `Framebuffer`.
- `image_base`, `image_size` — loaded kernel/loader footprint excluded from dynamic heap allocation.

## 3. Object-Capability Security Model (`CapId`, `Rights`, `ObjectKind`)

1. **No Ambient Authority:** No entity may access a kernel object without presenting a valid `CapId`.
2. **Typed Objects (`ObjectKind`):** `Kernel`, `Device`, `Endpoint`, `Workspace`, `Inference`.
3. **Explicit Rights Bitmask (`Rights`):**
   - `READ` (`1 << 0`), `WRITE` (`1 << 1`), `EXEC` (`1 << 2`)
   - `GRANT` (`1 << 3`), `REVOKE` (`1 << 4`)
   - `DEVICE` (`1 << 5`), `IPC_SEND` (`1 << 6`), `IPC_RECV` (`1 << 7`)
   - `WORKSPACE_RW` (`1 << 8`), `AI_INVOKE` (`1 << 9`)
4. **Monotonic Attenuation:** Deriving a child capability requires `GRANT` on the parent and MUST enforce `subset_rights ⊆ parent.rights`. Any escalation attempt MUST be rejected (`RightsEscalation`).
5. **Cascading Revocation:** Revoking a capability requires `REVOKE` and MUST immediately invalidate the target capability and all descendants derived from it.

## 4. Universal Hardware Interface (UHI)

Hardware resources are surfaced uniformly via `UhiDeviceDesc`:
- `class: UhiDeviceClass` (`Console`, `Display`, `Timer`, `Rng`, `Block`, `Network`, `Input`, `Accelerator`, `Unknown(u32)`).
- `mmio_base`, `mmio_size`, `irq`, `name`, `bus`.
- Each registered UHI device is bound to a minted `ObjectKind::Device` capability (`Rights::DEVICE`).

## 5. Inter-Process & Distributed Communication (`IpcMessage`)

- Communication occurs over typed endpoints (`EndpointId`) gated by `ObjectKind::Endpoint` capabilities (`IPC_SEND` / `IPC_RECV`).
- Messages (`IpcMessage`) carry `sender`, `tag`, fixed inline payload (`[u8; 64]`, `len`), and an optional `delegated_cap: Option<CapId>` validated against the capability table before enqueueing.
- Future revisions extend `IpcRouter` transparently across physical nodes via **Tig Connect** (QUIC + Noise).

## 6. Continuous Workspace & Native Intelligence Contracts

- **Workspace:** Keyed objects stored with monotonic revision versions and timestamps (`ObjectKind::Workspace`, gated by `Rights::WORKSPACE_RW` + `READ`/`WRITE`).
- **Intelligence:** Scheduled inference requests (`ObjectKind::Inference`, gated by `Rights::AI_INVOKE`) operate solely on explicitly delegated workspace or UI capabilities.
