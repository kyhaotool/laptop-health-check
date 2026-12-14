# Third-party notices

Laptop Health Check is licensed under the MIT License (see [LICENSE](LICENSE)).
It depends on separate open-source components. This file lists the main ones;
the full dependency graph and exact versions are in [Cargo.lock](Cargo.lock).

## Separate programs managed by the app (not bundled)

The app can download, launch or guide the installation of these programs.
They are **not** included in this repository or in the app binary. Their own
licenses apply to them.

| Program | License | Project |
|---|---|---|
| Sunshine | GPL-3.0 | https://github.com/SunshineStream/Sunshine |
| Moonlight | GPL-3.0 | https://github.com/moonlight-stream/moonlight-qt |
| Tailscale | BSD-3-Clause | https://tailscale.com/ |

Sunshine is downloaded as the official AppImage from the SunshineStream GitHub
releases (or installed from the system package manager / Flathub). The app
manages it as a separate process and communicates with its local HTTPS API.
Moonlight is installed separately by the technician, or through Flathub on
Linux. Tailscale is an optional system package.

Because these programs are separate works, their GPL/BSD obligations apply to
their own distributions, not to this MIT-licensed codebase. If you redistribute
a bundle that includes Sunshine or Moonlight, you must comply with their
licenses and provide the corresponding source code.

## Rust crates

The app is built with the Rust crates below. Each crate retains its own
copyright and license. Most are dual-licensed MIT/Apache-2.0; consult the
crate's `Cargo.toml` or repository for the exact text.

| Crate | Typical license | Project |
|---|---|---|
| eframe / egui | MIT OR Apache-2.0 | https://github.com/emilk/egui |
| sysinfo | MIT | https://github.com/GuillaumeGomez/sysinfo |
| walkdir | MIT OR Unlicense | https://github.com/BurntSushi/walkdir |
| rusqlite | MIT | https://github.com/rusqlite/rusqlite |
| serde / serde_json | MIT OR Apache-2.0 | https://github.com/serde-rs/serde |
| chrono | MIT OR Apache-2.0 | https://github.com/chronotope/chrono |
| rfd | MIT | https://github.com/PolyMeilex/rfd |
| rand | MIT OR Apache-2.0 | https://github.com/rust-random/rand |

Transitive dependencies are listed in `Cargo.lock`. To generate a complete
license report locally, use a tool such as `cargo-about` or `cargo-deny`.

## System libraries

On Linux the binary dynamically links system libraries provided by the
distribution, including GTK3 (LGPL-2.1), Wayland/X11 client libraries, Mesa /
OpenGL and the C runtime. These libraries are not distributed with the app.

## Original artwork

The application icon (`packaging/icons/`) is original artwork for this project
and is covered by the project's MIT license. The UI uses system fonts and does
not bundle a third-party font file.
