# Tig Design System — tigOS User Interface Concept

**tigOS** combines the visual refinement of macOS, the productivity and window management of Windows, and the flexibility of Linux, while establishing its own visual identity.

It is designed to feel familiar from the first interaction—not like an experimental AI interface.

> *Familiar enough to use immediately, different enough to redefine computing.*

---

## 1. Tig Design System

The visual foundation of tigOS is **Tig Design**:

| Design Element | Direction |
| :--- | :--- |
| **Typography** | Clean, contemporary sans-serif |
| **Materials** | Frosted glass and solid surfaces |
| **Windows** | Soft corners, subtle shadows |
| **Colours** | Neutral graphite, silver, and adaptive accents |
| **Icons** | Consistent, minimal, dimensional |
| **Animations** | Fluid and purposeful |
| **Themes** | Light, dark, and automatic |
| **Intelligence** | Contextual, integrated, and unobtrusive |

---

## 2. The Six Primary Interfaces

1. **01. Desktop** — Familiar workspace with a unified dock and status bar.
2. **02. Tig Files** — Unified local, remote, and distributed storage.
3. **03. Tig Launcher** — One library for applications from different platforms (`Tig Native`, `TigBridge Linux`, `TigBridge NT`, `TigBridge Web`).
4. **04. Tig Settings** — Consistent system-wide configuration (Appearance, Security & oCap, Tig Connect, System).
5. **05. Tig Intelligence** — Native intelligence accessible unobtrusively from any workspace.
6. **06. Tig Spaces** — Window snapping, multitasking, and virtual workspaces.

---

## 3. What tigOS Inherits and Improves

| From macOS | From Windows | Unique to tigOS |
| :--- | :--- | :--- |
| Visual refinement | Window snapping | Universal app library |
| Consistent typography | Task management | Distributed workspace |
| Fluid animations | Keyboard navigation | Native AI agents |
| Trackpad gestures | Multi-monitor productivity | Cross-device continuity |
| Minimal interface | Flexible window layouts | Intent-based computing |

---

## 4. Two Ways to Interact

Both interaction methods belong to the same operating system. AI enhances the desktop rather than forcing users to abandon it:

- **Classic Workspace:** Traditional desktop, windows, applications, files, keyboard, and mouse.
- **Intelligent Workspace:** Contextual assistance, natural language commands, autonomous tasks, and adaptive interfaces.

---

## 5. Interactive Simulation & High-Resolution Previews

- **Interactive Desktop Design Simulation:** Open [`docs/simulation/index.html`](simulation/index.html) in any browser to try the unified dock, **Tig Files**, **Tig Launcher**, **Tig Settings** (with live Light / Dark / Automatic themes and accent colors), **Tig Intelligence** drawer, and **Tig Spaces** window snapping.
- **4K Desktop Previews (Dark Graphite & Light Silver):**
  - Dark Graphite: [docs/assets/tigos-desktop-concept.png](assets/tigos-desktop-concept.png)
  - Light Silver: [docs/assets/tigos-desktop-light.png](assets/tigos-desktop-light.png)

*Note: The visual references and interactive simulation are initial design directions, not final tigOS screens. For the current Phase 1 bare-metal/QEMU kernel framebuffer implementation (`#0D1117`, `#121821`, `#39C5BB`, `#58A6FF`, `#3FB950`), see [`crates/tigos-kernel/src/ui/framebuffer.rs`](../crates/tigos-kernel/src/ui/framebuffer.rs).*
