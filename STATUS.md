# SigmaOS-player — Status, Connections & AI Agent Development Rules

> **Last Inspected:** 2026-12-08 | **Component ID:** `sigmaos-player` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** Video player (mpv-backed)
- **Working State:** **Implemented & Tested**
- **Component Metadata:** Name `SigmaOS-player` · Version `0.1.0` · Kind `media_player` · Category `Creative`
- **Declared Maturity:** `Implemented` | **Active Registry (`COMPONENTS-ACTIVE.toml`):** No
- **Test Evidence:** 15 unit tests passing with cargo test --offline
- **Next Milestone:** libmpv IPC socket bindings and hardware decode
- **Primary Language & Build:** `Rust` (`Cargo.toml`, `Makefile`)
- **Codebase Footprint:** 7 source file(s), 1529 non-empty LOC, 2 dedicated test file(s), Unit/Inline Tests: Yes
- **Rust Safety Guard:** Yes (`#![forbid(unsafe_code)]` present)
- **Cargo Crates:** `anyhow`, `env_logger`, `log`, `serde`, `serde_json`, `thiserror`, `toml`
- **CI Workflows:** `ci.yml`
- **Git State:** Branch `main` · Remote `https://github.com/AaryanSinghChauhan09/SigmaOS-player.git` · Last Commit: `769565b (2026-12-08) Player CLI: playlist mgmt, playback state machine, volume/speed/mute, subtitles, keybindings, JSON persistence` · Dirty Paths: 2

## 2. Connection Status (SigmaOS Fleet Interconnectivity)

- **Provides:** None declared
- **Consolidation / Suite Status:** Canonical suite `multimedia` (`SigmaOS-player`)
- **Consolidated Constituents (7):** `SigmaOS-audio`, `SigmaOS-audio-tuner`, `SigmaOS-indicator-sound`, `SigmaOS-player-library`, `SigmaOS-radio-stream`, `SigmaOS-reel`, `SigmaOS-stream`
- **Fleet Control Plane (`SigmaOS`):** `tools-sigmaos.sh` Present · `AGENTS.md` Present · `COMPONENTS.toml` Registered
- **GitHub Wiki Staging (`wiki/`):** Present (WARNING: contains unreplaced `$comp` placeholder)
- **Reverse Dependents (0):** None
- **Declared Dependencies (1, 0 unresolved):**
- `SigmaOS-system` -> Resolved to sibling `SigmaOS-system` (Maturity: `Implemented`, LOC: 535)

## 3. AI Agent Rules for Future Development

### 3.1 Core SigmaOS Engineering Rules (Mandatory)

- **No Demo & No Stub:** Every scaffold or placeholder must be upgraded to real, tested, production-ready code. Never leave `todo!()`, `unimplemented!()`, or dummy outputs.
- **SigmaOS Identity Only:** Shipped code, comments, UI strings, and docs must carry SigmaOS identity only — never reference upstream/external project names in shipped code or UI.
- **Verification Gate:** Before marking any change done:
  - Enforce `#![forbid(unsafe_code)]` in crate root (`src/lib.rs` / `src/main.rs`).
  - Run `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo build`, and `cargo test`.
- **Testing Standard (AAA + FIRST):** Write Fast, Isolated, Repeatable, Self-Validating, Timely tests using Arrange-Act-Assert, including deterministic failure-path tests.
- **Security & Git Hygiene:** Single `main` branch (feature branches only for tested work, merged after tests pass). Never commit secrets/keys/tokens; use env vars or SigmaOS secret manager. Maintain `GPL-3.0-or-later` licensing and SOLID/DRY/KISS/YAGNI principles.
- **Registry Sync:** Keep `COMPONENT.toml` truthful and run `make verify` in `SigmaOS` when changing `[contract]` `provides` or `depends_on`.

### 3.2 Domain-Specific Rules (Craft Creative Suite, 3D, CAD, EDA & Media Editing)

Architectural and reliability patterns inspired by mature open-source components in this domain:

- **Comparable Open-Source Inspirations:** Blender & Krita (non-destructive node graphs & undo stacks); Inkscape & KiCad (precision vector/EDA geometry & DRC); Audacity & FFmpeg (timeline processing & codec pipelines).

- Model edits as reversible commands (Command pattern) to guarantee deterministic multi-level undo/redo.
- Keep color-space, geometry, and DSP math deterministic and isolated from GUI toolkit bindings.
- Stream large media/mesh assets rather than duplicating whole buffers in memory.
- Add golden-output regression tests for filters, geometry exports, and DRC/validation passes.

## 4. Future Development Plan (Open-Source Inspired Roadmap)

### 4.1 Immediate Actions (Stabilize & Verify)

- [ ] Replace `$comp` template placeholders in `wiki/` and sync to the SigmaOS GitHub Wiki.
- [ ] Deliver declared next milestone: libmpv IPC socket bindings and hardware decode.

### 4.2 Architecture & Feature Roadmap (Craft Creative Suite, 3D, CAD, EDA & Media Editing)

1. Build a non-destructive command/node evaluation graph with deterministic multi-level undo/redo (Blender/Krita pattern).
2. Isolate DSP, color-management, and geometry/DRC kernels from GUI toolkits with golden-output regression tests.
3. Connect shared asset pipelines with `SigmaOS-craft-core`.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** libmpv IPC socket bindings and hardware decode
- **Test evidence:** 15 unit tests passing with cargo test --offline
- Declared next milestone: libmpv IPC socket bindings and hardware decode
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
