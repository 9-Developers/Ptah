# Ptah

[![Discord](https://img.shields.io/discord/452233740408717313?color=b4befe&label=discord&labelColor=1e1e2e&logo=discord&style=flat)](https://discord.gg/KTgshSbEUU)
[![License](https://img.shields.io/badge/License-BSD_3--Clause-89b4fa?labelColor=1e1e2e&logo=bsd&logoColor=white&style=flat)](https://opensource.org/license/bsd-3-clause)
[![Build](https://git.9dev.tech/9-Developers/Ptah/badges/workflows/build.yml/badge.svg?branch=main&event=push&label=Build&labelColor=1e1e2e&style=flat&logo=forgejo&logoColor=white)](https://git.9dev.tech/9-Developers/Ptah/actions/workflows/build.yml)
[![Security](https://git.9dev.tech/9-Developers/Ptah/badges/workflows/security.yml/badge.svg?branch=main&event=push&label=Security&labelColor=1e1e2e&style=flat&logo=trivy&logoColor=white)](https://git.9dev.tech/9-Developers/Ptah/actions/workflows/security.yml)

Colorscheme creator.

## Run locally

Building Ptah requires Rust, Cargo, and the [standalone Tailwind CSS v4 CLI](https://github.com/tailwindlabs/tailwindcss/releases)
on `PATH` as `tailwindcss`. Start the server with:

```sh
cargo run --locked
```

Open <http://localhost:3004>.

Each variant shows its primary background’s name, sRGB hex, and CSS `oklch()`
value above the foreground table. Each foreground row shows the same details,
including alpha for translucent colors, and its contrast against that background.
The WCAG badge shows the highest ratio met; open **WCAG threshold key** for the
corresponding text sizes and levels. The APCA badge shows the highest band
reached by the magnitude of the signed Lc value.

## Measure APCA text contrast in Rust

Pass the text color first and its opaque background second. The lightness contrast
(Lc) is negative for light text on dark and positive for dark text on light. The
class gives the highest threshold reached by the score's magnitude.

```rust
use ptah::theme::{Rgb, apca_contrast};

let text = Rgb::from([0xcd, 0xd6, 0xf4]);
let background = Rgb::from([0x1e, 0x1e, 0x2e]);
let result = apca_contrast(&text, &background);
println!("{:.2} Lc ({:?})", result.contrast, result.class); // -79.97 Lc (Lc75)
```

![9 Developers logo](9%20Developers%20Logo.png)
