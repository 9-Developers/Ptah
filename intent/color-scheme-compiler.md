# Intent: Color scheme compiler

Status: draft
Linear: P-9DEV-12
Repos: Ptah

## Problem

Color scheme authors often say their schemes meet an accessibility standard,
such as WCAG AA, but nothing checks the claim. Checking it by hand means
measuring every foreground against every background it can appear on, in
every variant, and repeating the work after each tweak. When a pair fails,
the author also has to work out by trial and error how far to move the color.

Authors also define each color once, in one notation, then convert it to
every other format they need by hand or with separate tools.

## Outcome

Ptah is a color scheme compiler, published as a Rust crate with a CLI.

- A theme author writes a scheme against Ptah's published schema. The
  scheme defines each color once, in any supported notation. It declares
  which foregrounds are valid on which backgrounds and what each pairing is
  for, such as a UI element, large text, or normal text. It can also define
  overlays, such as translucent hover colors and active indicators, and
  declares what kind each overlay is. It declares
  the accessibility level the whole scheme claims: a WCAG level (AA or AAA),
  an APCA Lc band, or both.
- Running the CLI checks every declared pairing against the claimed level.
  Translucent foregrounds are blended over their background before they are
  checked. Overlays are blended over each background and checked on their own,
  according to their declared kind: a background overlay, such as a hover
  color, is checked against the foregrounds drawn on it, and a UI overlay,
  such as an active indicator, is checked against the background beneath it.
  The output is a report showing what passes, what fails, and by how much.
  For each failure, the report suggests a fix, including the nearest
  lightness that passes.
- Ptah writes the scheme out as CSS variables or as a normalized scheme
  file, in any supported color format: `rgb()`, `hsl()`, `oklch()`, or
  `#rrggbbaa`. Authors put that output wherever they need it, and other
  tools can turn the normalized file into app-specific themes, such as a
  VS Code theme.
- Rust developers can use the same verification, suggestions, and
  conversion as a library.

## Success criteria

- Schemes for a few widely used themes (Catppuccin, Tokyo Night, GitHub)
  pass or fail as hand-checked results predict. For example, a Catppuccin
  scheme that treats every accent color as valid on `base` fails WCAG AA.
- A translucent foreground or overlay that passes only before blending is
  reported as a failure.
- A color outside the sRGB gamut is rejected, and `--fix` clamps it into
  gamut.
- Every failing pairing in the report comes with a suggested fix, and
  applying the suggested lightness makes the pairing pass.
- A scheme that defines colors in one notation can be emitted in each
  supported output format.
- The crate is published on crates.io.

## Scope

In:

- A versioned, published schema for color schemes, covering colors,
  variants, foreground/background pairings and their uses, overlays and
  their kinds, and the
  scheme's claimed WCAG level, APCA level, or both.
- WCAG and APCA verification of every declared pairing.
- Translucent foregrounds are blended over their background before
  checking.
- Overlays, such as hover colors and active indicators, are translucent
  colors that declare their kind, are blended over each background, and are
  checked separately according to that kind.
- Rejecting colors outside the sRGB gamut, with a CLI `--fix` option that
  clamps them into gamut.
- A report of the results with suggested fixes.
- Output as CSS variables first, then as a normalized scheme file, in any
  supported color format.
- A CLI for theme authors, which is the priority, and a library API for
  Rust developers.

Out:

- Generating palettes or schemes from scratch.
- Color-blindness simulation.
- Color spaces and gamuts beyond sRGB.
- Theme formats for specific apps, such as VS Code or terminal themes.
  Other tools can build them from the normalized output.
- A web viewer or editor in the published crate. A temporary one lives in
  this repository during development, and the Axum/Askama site code moves
  to 9dev.tech once that site is migrated to Rust.

## Constraints

- Colors outside the sRGB gamut are rejected.
- BSD-3-Clause license, Semantic Versioning, and Keep a Changelog.

## Open questions

- What does the normalized scheme file look like? Deferred to a spec.
- Does `--fix` only clamp out-of-gamut colors, or can it also apply
  suggested lightness fixes?
