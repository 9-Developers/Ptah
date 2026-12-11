# Intent: Color scheme creator

Status: accepted
Linear: P-9DEV-12
Repos: Ptah

## Problem

Creating a color scheme with well-defined usage is hard. Many schemes leave
it informal, incomplete, or missing which colors belong on which
backgrounds and what each one is for; Catppuccin's own style guide is
described as a work in progress. Without that, authors cannot easily tell
how accessible their scheme is. Finding out means measuring every
foreground against every background it can appear on, in every variant,
and repeating the work after each tweak. When a pairing falls short, the
author also has to work out by trial and error how far to move the color.

As a result, accessibility claims such as "meets WCAG AA" often go
unchecked.

Authors also define each color in one notation, then convert it to every
other format they need by hand or with separate tools.

## Outcome

Ptah helps authors create color schemes with well-defined usage and see how
accessible they are. It is published as a Rust crate with a CLI. Ptah
helps; it does not do all the work for the author.

- A theme author writes a scheme against Ptah's published schema. The
  schema is how the author defines usage. The scheme defines each color
  once, in any supported notation. It declares which foregrounds are valid
  on which backgrounds and what each pairing is for, such as a UI element,
  large text, or normal text. It can also define overlays, such as
  translucent hover colors and active indicators, and declares what kind
  each overlay is.
- Running the CLI reports how accessible every declared pairing is: the
  WCAG level and APCA Lc band it reaches. Translucent foregrounds are
  blended over their background before they are measured. Overlays are
  blended over each background and measured on their own, according to
  their declared kind: a background overlay, such as a hover color, is
  measured against the foregrounds drawn on it, and a UI overlay, such as
  an active indicator, is measured against the background beneath it.
- A scheme can optionally claim an accessibility level for the whole
  scheme: a WCAG level (AA or AAA), an APCA Lc band, or both. With a claim,
  the report shows which pairings fall short and by how much, and Ptah
  fails. Without a claim, Ptah still reports every result and does not
  fail.
- For each pairing that falls short of the claim, the report suggests a
  fix, including the nearest lightness that meets it.
- Ptah writes the scheme out as CSS variables or as a normalized scheme
  file, in any supported color format: `rgb()`, `hsl()`, `oklch()`, or
  `#rrggbbaa`. Authors put that output wherever they need it, and other
  tools can turn the normalized file into app-specific themes, such as a
  VS Code theme.
- Rust developers can use the same reporting, verification, suggestions,
  and conversion as a library.

## Success criteria

- A scheme with no claim produces a full report of the level each pairing
  reaches and does not fail.
- Schemes for a few widely used themes (Catppuccin, Tokyo Night, GitHub)
  pass or fail as hand-checked results predict. For example, a Catppuccin
  scheme that claims WCAG AA and treats every accent color as valid on
  `base` fails.
- A translucent foreground or overlay that meets the claim only before
  blending is reported as a failure.
- A color outside the sRGB gamut is rejected, and `--fix` clamps it into
  gamut.
- Every pairing that falls short of the claim comes with a suggested fix,
  and applying the suggested lightness makes the pairing meet it.
- A scheme that defines colors in one notation can be emitted in each
  supported output format.
- The crate is published on crates.io.

## Scope

In:

- A versioned, published schema for color schemes, covering colors,
  variants, foreground/background pairings and their uses, overlays and
  their kinds, and an optional claimed WCAG level, APCA level, or both.
- WCAG and APCA reporting for every declared pairing.
- Verification against the claimed level, when one is declared.
- Translucent foregrounds are blended over their background before they
  are measured.
- Overlays, such as hover colors and active indicators, are translucent
  colors that declare their kind, are blended over each background, and
  are measured separately according to that kind.
- Rejecting colors outside the sRGB gamut, with a CLI `--fix` option that
  clamps them into gamut.
- Suggested fixes for pairings that fall short of the claim.
- Output as CSS variables first, then as a normalized scheme file, in any
  supported color format.
- A CLI for theme authors, which is the priority, and a library API for
  Rust developers.

Out:

- Usage guidelines beyond the schema definition.
- Generating style guides or other documentation. Documentation is left to
  theme authors.
- Generating palettes or schemes from scratch.
- Color-blindness simulation.
- Color spaces and gamuts beyond sRGB.
- Theme formats for specific apps, such as VS Code or terminal themes.
  Other tools can build them from the normalized output.
- A web viewer or editor. A temporary one lives in this repository during
  development, and the Axum/Askama site code moves to 9dev.tech once that
  site is migrated to Rust.

## Constraints

- Colors outside the sRGB gamut are rejected.
- BSD-3-Clause license, Semantic Versioning, and Keep a Changelog.

## Open questions

- What does the normalized scheme file look like? Deferred to a spec.
- Does `--fix` only clamp out-of-gamut colors, or can it also apply
  suggested lightness fixes?
