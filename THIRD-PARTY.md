# Third-party content

## Wooting Analog SDK 0.9.1: MPL-2.0

The Windows package includes Wooting's `wooting_analog_sdk_dist.dll` from the
[official v0.9.1 release](https://github.com/WootingKb/wooting-analog-sdk/releases/tag/v0.9.1).
Its source is available in the [SDK repository](https://github.com/WootingKb/wooting-analog-sdk).
The Mozilla Public License 2.0 text is shipped as `WOOTING-LICENSE.txt`.

## Kenney "Input Prompts" 1.5a: CC0 1.0

By Kenney (www.kenney.nl), public domain (Creative Commons Zero). License text:
`assets/kenney/License.txt`.

- `assets/kenney/`: controller button pictures (Xbox Series set) and the mouse scroll picture,
  used as they are.
- `assets/keycaps/`: the keyboard and mouse keycaps are Kenney's "Keyboard & Mouse" pictures with
  their see-through labels filled dark and their content scaled up 20%.

## The bindings editor: ClearW0lf's truekeys editor, GPL-3.0-or-later

The app's Bindings tab (`installer/src/editor/`) is ported from ClearW0lf's truekeys keybind
editor, a JavaScript editor for `truekeys.ini` released under the GNU GPL version 3 or later and
used here under version 3: its lossless ini handling, the per-state model of what each key does, its
edits, presets and checks, the keyboard layout data, and the way saves while the game runs hold
`[native]` changes back. Thanks to ClearW0lf.

## DejaVu Sans Bold: Bitstream Vera / DejaVu license

The trigger pressure meter's letters (`crates/controls/src/meter_font.rs`, made by
`tools/build_meter_movie.py`) are DejaVu Sans Bold outlines, flattened to polygons. DejaVu fonts
are free to use, change and pass on under the Bitstream Vera Fonts license (with the DejaVu
changes in the public domain); the font file itself is not included. Arev / Bitstream Vera
copyright (c) 2003 Bitstream, Inc.; DejaVu changes are in the public domain.

## Our own drawings

The numpad keycaps (`Num0`–`Num9`, `NumAdd`, `NumSub`, `NumMul`, `NumDiv`, `NumDecimal`) and the
stick pictures in `assets/keycaps/sticks/` (built from the keycaps above) are part of this
project (GPL v3.0). The numpad labels are set in Noto Sans (SIL Open Font License 1.1); the font itself
is not included.
