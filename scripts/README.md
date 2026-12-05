# Desktop Scripts

This directory is the script index for `wt-media-desktop`. It states the
classification and the placement rule only — no per-file walkthrough, no runtime
parameters.

## Classification

| Purpose | What the category answers | Scripts (file names only) |
| --- | --- | --- |
| Operations | Bring the local shell up / confirm it is up / stop it | see [`../bin/control.sh`](../bin/control.sh) |
| Development | Rebuild / regenerate / stage / package after a change | `prepare-release-sidecar.sh`, `stage-release-config.sh`, `repair-macos-signing.sh`, `build-release-macos.sh`, `package-release-macos.sh`, `release-versions.sh`, `test.sh` |
| Verification | Prove something holds, or does not | `verify-release-macos.sh`, `test.sh`, `release-versions.sh`, `package-release-macos.sh` |

Multiple membership is a property, not a mistake: `test.sh` builds and asserts
(the Rust workspace plus the suites under `../tests/`), so it is both;
`release-versions.sh` stamps versions when preparing a release and checks them
when gating one; `package-release-macos.sh` builds the bundle and verifies its
signature and embedded sidecar in the same run.

The Operations row is the one that moved: process start/stop and liveness live in
`bin/`, not here.

## Where a new script goes

- A new **development** script → `scripts/dev/`.
- A new **delivery artifact verification tool** → `scripts/verify/`.
- A new **regression or acceptance test** → `tests/op/` or `tests/pack/`; see [`../tests/README.md`](../tests/README.md). Rust unit tests stay with their modules.
- **Start/stop and health checks always go to [`bin/`](../bin/)**; do not add them
  under `scripts/`.
- **Existing scripts do not move.** The flat files in this directory are the
  historical landing spots and are left alone. `dev/` and `verify/` take scripts
  written from here on — they are not a target shape to migrate the current files
  into.

`dev/desktop_version.py` derives the Tauri version overlay and embedded build provenance from release inputs. Formal builds require a product Tag and a verified Desktop source Tag; local builds use a development, test or local suffix. This tool does not query Workspace or a remote release.

## Inputs by build step

- **Tauri development** starts the Desktop frontend from the sibling Cloud checkout's `web/` directory. The development and build hooks are declared in [`tauri.conf.json`](../src-tauri/tauri.conf.json).
- **Building from source** uses the Workspace `scripts/build-desktop-frontend.sh` helper and sibling Cloud `web/` sources to build and stamp the frontend. Desktop builds the native sidecar from the Agent checkout and stages its `config_online/`. The Agent checkout for this step can be selected with `WT_MEDIA_AGENT_SOURCE_DIR`. See [`prepare-release-inputs.sh`](prepare-release-inputs.sh).
- **Packaging prebuilt inputs** with `WT_MEDIA_RELEASE_PREBUILT=1` skips those source preparation steps. The same hook verifies the target sidecar binary against its build manifest, the stamped frontend and the staged Agent configuration, then prepares the bundled sidecar record.
- **Additional macOS release steps** have their own inputs. The version gate reads the Workspace contract map and Agent version sources alongside the build records. Frontend stamping reads the Cloud Web checkout at build time. The macOS configuration staging script reads the sibling Agent checkout even after prebuilt input verification. See [`release-versions.sh`](release-versions.sh) and [`stage-release-config.sh`](stage-release-config.sh).

## What this file does not own

Per-file facts are not here. Directory facts and the no-scan zones belong to
[`../DIRECTORY_MAP.md`](../DIRECTORY_MAP.md); what CI runs belongs to
[`../.github/workflows/`](../.github/workflows/); the release-gate commands belong
to `config/release-matrix.yaml` in `wt-media-workspace`.

**Numeric runtime parameters — ports, addresses, credentials, timeout and
retention defaults — have their single landing point in configuration files.**
Neither this file nor [`../bin/control.sh`](../bin/control.sh) restates them:
`bin/control.sh` dispatches verbs only, and the address it probes is a fact of
the configuration it reads, not of that file.
