# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased

Ptah has not been released yet, so this describes everything in the project so
far.

### Added

- Colors defined in RGB, HSL, or OKLCH, with optional alpha. Each color is
  available in all three formats.
- WCAG contrast ratios and signed APCA lightness contrast (Lc), each with the
  highest threshold met. Translucent foregrounds are blended over the background
  before measuring.
- Color schemes with one palette or several named palettes. Themes are shared
  between palettes, and a palette can replace the UI, terminal, or code editor
  theme. Code editor themes have no colors to set yet.
- UI themes made of named surfaces: a primary surface, any number of secondary
  surfaces, actions (primary and danger), and statuses (error, info, success, and
  warning).
- Foreground pairings that record what each color is used for, such as body text,
  large text, or icons, because this sets the contrast it needs.
- Overlays for hover and selection backgrounds, active indicators, and focus
  rings.
- Terminal themes with default, cursor, and selection colors and a 16 color
  palette.
- Optional accessibility claims for a color scheme: a WCAG level, APCA bands, or
  both.
- Color scheme validation that reports every structural problem at once: missing
  palettes or themes, invalid or duplicate names, palettes that do not match,
  colors that do not exist, and translucent backgrounds.
- Contrast report from color scheme validation, with the WCAG and APCA contrast of
  every pairing in every palette. Overlays are blended before measuring. If the
  color scheme claims an accessibility level, the report shows which pairings fall
  short and by how much.
- JSON schema for color scheme files. It does not match the current color scheme
  model yet.
- Temporary web viewer that shows the contrast report for each variant and compares
  foreground colors across backgrounds.
