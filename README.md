# Ptah

[![Discord](https://img.shields.io/discord/452233740408717313?color=b4befe&label=discord&labelColor=1e1e2e&logo=discord&style=flat)](https://discord.gg/KTgshSbEUU)
[![License](https://img.shields.io/badge/License-BSD_3--Clause-89b4fa?labelColor=1e1e2e&logo=bsd&logoColor=white&style=flat)](https://opensource.org/license/bsd-3-clause)
[![Build](https://git.9dev.tech/9-Developers/Ptah/badges/workflows/build.yml/badge.svg?branch=main&event=push&label=Build&labelColor=1e1e2e&style=flat&logo=forgejo&logoColor=white)](https://git.9dev.tech/9-Developers/Ptah/actions?workflow=build.yml)
[![Security](https://git.9dev.tech/9-Developers/Ptah/badges/workflows/security.yml/badge.svg?branch=main&event=push&label=Security&labelColor=1e1e2e&style=flat&logo=trivy&logoColor=white)](https://git.9dev.tech/9-Developers/Ptah/actions?workflow=security.yml)

Colorscheme creator.

## Run locally

Building Ptah requires Rust, Cargo, and the [standalone Tailwind CSS CLI](https://github.com/tailwindlabs/tailwindcss/releases)
4.1 or later in v4, on `PATH` as `tailwindcss`. Start the server with:

```sh
cargo run --locked -p ptah-web
```

Open <http://localhost:3005>.

Each variant shows its primary surface first, followed by a panel for each other
surface, background overlay, and terminal background. Compare the same foreground
row across panels to see how its WCAG ratio and APCA score change. Panels and
foreground rows show the color name, sRGB hex, and CSS `oklch()` value. Foregrounds
include alpha if they are translucent, and panels show the color after blending
overlays.
The WCAG badge shows the highest ratio met; open **WCAG threshold key** for the
corresponding text sizes and levels. The APCA badge shows the highest band
reached by the magnitude of the signed Lc value.

## Measure APCA text contrast in Rust

Pass the text color first and its opaque background second. The lightness contrast
(Lc) is negative for light text on dark and positive for dark text on light. The
class gives the highest threshold reached by the score's magnitude.

```rust
use ptah::{colorscheme::Rgb, contrast::Apca};

let text = Rgb::from([0xcd, 0xd6, 0xf4]);
let background = Rgb::from([0x1e, 0x1e, 0x2e]);
let result = Apca::from_rgb(&text, &background);
println!("{:.2} Lc ({:?})", result.contrast, result.class); // -79.97 Lc (Lc75)
```

## Check a color scheme in Rust

`ColorScheme::validate` returns an error if the color scheme is malformed.
Otherwise, it reports the WCAG and APCA contrast of every pairing, even if some
fall short of the accessibility level that the color scheme claims:

```rust
use ptah::{Error, colorscheme::ColorScheme};

fn check(scheme: &ColorScheme) -> Result<(), Error> {
    let report = scheme.validate()?;
    for pairing in report.shortfalls() {
        println!(
            "{} on {}: {}",
            pairing.foreground.name(),
            pairing.background.name(),
            pairing.contrast.wcag,
        );
    }

    report.require_claim()?; // Fails if any pairing falls short of the claim
    Ok(())
}
```

![9 Developers logo](9%20Developers%20Logo.png)
