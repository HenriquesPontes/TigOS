# UCA White Paper

**Scientific & Systems Vision for Universal Computing Architecture**

## 1. Abstract

Legacy desktop and mobile operating systems were designed around single-machine timesharing, ambient file-system authority (`root`/ACL hierarchies), and static process boundaries. As computing shifts toward heterogeneous silicon (CPUs, GPUs, NPUs), distributed personal devices, and native AI reasoning, these abstractions create friction, fragility, and systemic security exposure.

**Universal Computing Architecture (UCA)** proposes a unified systems model built on six interlocking primitives:

1. **Object-Capability (oCap) Security Substrate**
2. **Universal Hardware Interface (UHI)**
3. **Portable Component Execution**
4. **Location-Transparent Capability IPC**
5. **Continuous Versioned Workspace Graphs**
6. **Capability-Bounded Native Intelligence**

## 2. Scientific Foundations

### 2.1 Capability Isolation & Least Authority
Rather than verifying *who* a process is against global ACLs, UCA binds authority directly to unforgeable `CapId` tokens carrying explicit `Rights` bitmasks. Authority can only be **attenuated** (`subset_rights ⊆ parent.rights`) and supports **cascading revocation**, ensuring compromised drivers, apps, or AI agents cannot escalate privileges or retain stale access.

### 2.2 Decoupling Silicon via UHI
Traditional monolithic kernels embed millions of lines of privileged C driver code in ring 0 / EL1. Under UCA, a minimal kernel exposes hardware MMIO/interrupt primitives through capability-tagged **UHI descriptors** (`UhiDeviceDesc`), allowing drivers to execute in isolated userspace sandboxes across virtualized (`virtio-mmio`, `ramfb`) and physical (`PCIe`, `NVMe`, `USB`) fabrics.

### 2.3 Portable Execution & Deterministic Sandboxing
By pairing capability handles with a portable WebAssembly (Wasm / WASI Component Model) execution contract, software becomes independent of host ISA (`aarch64`, `x86_64`, `riscv64`) while preserving near-native performance and deterministic resource accounting.

### 2.4 Distributed Computing via Location-Transparent IPC
When local IPC endpoints (`EndpointId`) and capability delegation share one message-passing contract, extending communication across physical devices requires only encapsulating capability tokens over authenticated, encrypted transport (e.g., QUIC + Noise). Compute, storage, and inference workloads migrate naturally across trusted nodes.

### 2.5 Continuous Personal Workspace
Instead of treating application state as disposable RAM flushed manually to hierarchical files, UCA models personal state as an append-only, versioned object store (`WorkspaceStore`) backed by content-addressed storage and conflict-free replication (CRDTs) across devices.

### 2.6 Native Intelligence as a Bounded Service
In UCA, AI reasoning is neither an unrestricted cloud wrapper nor an ad-hoc user app. Inference runs as an architectural service (`ObjectKind::Inference`) scheduled over local NPU/GPU UHI devices, granted only explicit, revocable capabilities (`Rights::AI_INVOKE`) to read scoped workspace context or propose structured intents to the adaptive shell.

## 3. Reference Implementation

**TigOS** serves as the flagship reference operating system implementing UCA from first principles, beginning with the Phase 1 `TigKernel` (`crates/tigos-kernel`) and shared `tigos-abi` (`crates/tigos-abi`) verified in the macOS QEMU AArch64 simulator.
