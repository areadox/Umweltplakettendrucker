# Umweltplakettendrucker

[🇩🇪 Deutsch](README.md) · 🇬🇧 English

A small desktop program (Rust/egui) for Windows, Linux and macOS that prints **licence plate numbers on blank German emissions badges** (“Umweltplaketten”). There are three modes:

- **Badge sheet** with several badges for laser or inkjet printers (one PDF page = one sheet)
- **Single badge**: a badge that has already been separated, on an A4 carrier sheet or template (one PDF page = one badge)
- **Label roll** for label printers (one PDF page = one label)

On Windows it prints **directly from the program** to the selected printer. Optionally, and always on Linux and macOS, it creates a PDF in original size.

> Only the licence plate number is printed, on genuine, official blank badges. The program does not produce the badge itself.

## Download

The ready-made program files are under **[Releases](https://github.com/areadox/Umweltplakettendrucker/releases/latest)**:

| System | File |
|---|---|
| Windows (64-bit) | `umweltplakettendrucker-windows-x86_64.exe` |
| Linux (64-bit) | `umweltplakettendrucker-linux-x86_64` |
| macOS (Apple Silicon) | `umweltplakettendrucker-macos-aarch64` |
| macOS (Intel) | `umweltplakettendrucker-macos-x86_64` |

No installation is needed: download the file and start it.

- **Linux:** make it executable first with `chmod +x umweltplakettendrucker-linux-x86_64`.
- **macOS:** the file is not signed by Apple. It must be made executable (`chmod +x …`). At the first start, open it once via right-click → “Open”, or remove the quarantine: `xattr -d com.apple.quarantine umweltplakettendrucker-macos-*`.
- **Windows:** SmartScreen may show a warning at the first start because the file is not signed. Continue with “More info” → “Run anyway”.

## Updates

At start the program checks in the background whether there is a newer version on GitHub. If so, a green bar appears at the top:

1. **“Update now”** downloads the right file for your system and replaces the program.
2. **“Restart now”** starts the new version.

Settings, calibration and log are kept. At the top right you see the installed version and a ⟳ button with which you can check for updates yourself at any time. The same check is in the **Info** menu. Without internet nothing else happens, and the program can be used normally.

The program uses the system's certificates and proxy settings (`HTTPS_PROXY`). Updates therefore also work on company networks.

## Features

- **Direct printing** (Windows) via the Windows printing interface (GDI), without a detour through a PDF viewer. The printer is selected in the program and saved per mode: sheet and single badge share a printer, the roll has its own.
- **Selectable paper source** (Windows): below the printer selection there is a list of the trays the printer itself reports, for example manual feed, tray 1 or multi-purpose tray. The choice is saved together with the printer per mode. With “Printer setting” the paper source stays as configured in the driver. If you change the printer, the paper source goes back to “Printer setting” because trays have different names on every printer.
- The program passes the paper size to the driver: A4 for badge sheet and carrier sheet, the label size for the roll. It works in real millimetres and takes the printer's non-printable margin into account; no scaling takes place.
- Before printing, the program checks whether the print fits on the page the driver has actually set up. If not, a message with both dimensions appears instead of the printer ejecting an empty sheet.
- “As PDF” is still available as an alternative, for example for archiving or checking.

- Enter licence plates (Enter = add), badge colour 4/3/2 and an optional remark
- Queue with any number of licence plates; if the sheet is not enough, it continues on the next sheet
- **Start position**: keep using partly used sheets. The program remembers the next free position automatically; it can also be set by clicking in the sheet preview
- The font size adjusts automatically so that long licence plates also fit in the field
- **Sheet layout** freely adjustable (columns, rows, spacing, plate field)
- **Calibration**: printer offset in mm plus test print on plain paper
- **Print log** `druckprotokoll.csv` (date, time, licence plate, badge, sheet, position, remark), opens directly in Excel
- Notice for an unusual licence plate format
- Update function via GitHub releases
- **German and English**: at the first start the language follows the system. Switch at the top right with **DE/EN** or in the **Info** menu. The test prints and the log also follow the selected language.
- **Info** menu with **help** (also with **F1**), **about**, update check and language selection

## Single badge (separated badge)

Intended for sheets from which the badges are separated individually. Such a sheet is then no longer complete and cannot be fed properly any more.

1. Choose the single badge mode at the top.
2. Under **Layout & calibration** click **“Print template / carrier sheet”** and print it on plain paper or slightly thicker paper (e.g. 120 g). The sheet shows the badge circle, the plate field, corner marks and an arrow for the feed direction. You can use this carrier sheet again and again.
3. Place the badge **including its backing paper** exactly on the circle. Fix it at the edge with two strips of removable adhesive tape, for example masking tape or Post-it tape. Do not tape over the plate field.
4. Put the carrier sheet into the **manual feed or multi-purpose tray** with the arrow first. Choose the same tray under “Paper source” and print.
5. The first time, print a sample licence plate and enter the deviation as an offset under calibration. The offset only applies to this mode.

With several licence plates, one page is printed per badge. Place the badges one after the other.

Inkjet printers are less critical here. In a laser printer the badge gets hot in the fuser. Try it with a single badge first. It should not curl, and the tape should hold.

## Label roll (label printer)

1. Choose the label roll mode at the top.
2. Under **Layout & calibration** enter the label size. This means the entire label on the roll, not just the badge. Also enter the position of the badge centre on it.
3. In the **Windows printer driver** of the label printer set the same label size. With Zebra, Brother and similar devices this is usually called “paper format” or “label stock”. Also set the label detection (gap or black mark) there to match the roll.
4. Make a test print on an empty label and enter the offset. The label printer has its own offset, separate from the sheet printer.
5. When printing, there is exactly one label per licence plate. There is no start position.

With thermal transfer printers use a ribbon that suits the badge material (usually resin or wax/resin). This makes the print smudge-proof and weatherproof.

**Which printer is suitable?** A **thermal transfer printer with a ribbon** is suitable. A pure **direct thermal printer** without a ribbon only blackens heat-sensitive thermal paper; nothing appears on normal badge material. The program sends a page in the configured label size to the driver, by default 90 × 90 mm, at most as wide as the printer can print. Your badge supplier can tell you whether the badge roll is intended for your printer.

**Not suitable: DYMO LabelWriter 550 / 5XL.** Both print with the direct thermal method and only accept original DYMO rolls with a chip. So badge rolls cannot be printed with them.

The settings for sheet and roll are saved separately. Nothing is lost when you change modes, not even the next free sheet position.

## Partly used sheets

This section only applies to sheets where the badges that have been peeled off do **not** cut up the carrier sheet. If the badges are separated, use the **single badge** mode.

The sheet always goes through the printer **whole**. The program only prints on the free positions; the used ones stay empty in the PDF.

- Always insert the sheet **the same way round** as for the first print. Which edge is fed first and which side is up depends on the printer. It is best to mark a corner with an arrow.
- It is best to use the **manual feed or multi-purpose tray** and select it in the program under “Paper source”. The paper path is straight there, and the driver lets you set “labels” as the paper type.
- Where badges have already been peeled off, the edges of the remaining badges may stick up. With laser printers such a sheet can get stuck in the fuser. So smooth the edges flat first. Do not send sheets with raised or loose badges through again.

## Building it yourself

```
cargo build --release
```

The finished file is then `target/release/umweltplakettendrucker` (with `.exe` on Windows). The font is embedded, nothing else is needed.

On Linux you need the usual development packages for egui to build, for example on Debian/Ubuntu:

```
sudo apt install libxkbcommon-dev libgl1-mesa-dev libxcursor-dev libxrandr-dev libxi-dev libwayland-dev
```

The Windows printing code can also be checked for type errors on Linux or macOS:

```
RUSTFLAGS="--cfg gdi_check" cargo check
```

## Creating a release

1. Increase the version in `Cargo.toml`, for example to `0.0.5`, and push to `main`.
2. On GitHub click **Actions → “Release” → “Run workflow”** and leave the field “Tag” empty.
3. The workflow reads the version from `Cargo.toml` and creates the tag `v0.0.5` on the current `main`. It then builds Windows, Linux and macOS (Apple Silicon and Intel) and publishes the release with all files.

A release can also be created in other ways: via a pushed tag (`v0.0.5` or `0.0.5`) or as a release directly on GitHub. In both cases the workflow builds the files automatically. If the tag does not match the version in `Cargo.toml`, it aborts.

If files are missing from an existing release, start “Run workflow” with the tag of this release. They are then built again.

The file names in the release must match `src/update.rs`, because the update function looks for exactly these names.

## Setting up the badge sheet (once)

1. Open the tab **Layout & calibration**. Sheet mode is active.
2. Measure the real sheet with a ruler and enter:
   - columns and rows
   - centre of the first badge (top left), measured from the left and top paper edge
   - distance from centre to centre, horizontally and vertically
   - position of the plate field relative to the badge centre (only if necessary, see below)
3. Select the printer and print the **“Test print on plain paper”**. Only if you print via “As PDF” instead: choose **“Actual size” / 100 %** in the print dialog.
4. Place the test print on a badge sheet and hold it up to the light. If it deviates, enter the offset under *Printer calibration* and test again.

## Default values

The diameter of the badge is defined in the German regulation **35. BImSchV, Annex 1 (badge design)**; the position and size of the text field were measured on a real badge sheet. The dimensions of the badge and the text field apply to all modes:

| Value | Default | Source |
|---|---|---|
| Badge diameter | 80 mm | 35. BImSchV, Annex 1 |
| Text field (plate field) | 56 × 18 mm | measured on the badge sheet (white field); the 35. BImSchV states 60 × 20 mm |
| Field centre below the badge centre | 15.25 mm | measured on the badge sheet; the regulation only shows the position as a drawing |
| Sheet size | 206 × 304.5 mm (not A4) | measured on the badge sheet: 2 × 3 fields without a margin |
| Fields on the sheet | 2 columns × 3 rows, 103 × 101.5 mm each | measured on the badge sheet |
| Position of the badges | centred in the field: first centre 51.5 / 50.75 mm, grid 103 × 101.5 mm | calculated from this |
| Label on the roll | 90 × 90 mm, badge centred | estimate, adjust to the roll |
| Single badge on the carrier sheet | centre 105 / 70 mm | freely chosen, matches the printed template |

How the badges are arranged on the sheet or roll is determined by the respective manufacturer. The sheet values come from one measured sheet. If your sheets have a different format or a margin, enter the values under “Layout & calibration”.

The sheet is not A4: it is 206 mm wide, i.e. narrower than A4, but 304.5 mm long. Everything printed is nevertheless within the first 297 mm. For direct printing the program therefore reports **A4** to the driver, because every driver understands that. It is best to put the sheet in the manual feed or multi-purpose tray and select this tray in the program under “Paper source”.

Under “Layout & calibration” you can change the **“Paper size for the printer”**:

| Setting | Meaning |
|---|---|
| A4 (recommended) | A4 is reported to the driver. |
| Sheet size (custom) | 206 × 304.5 mm is reported to the driver. Only useful if the driver supports custom sizes. |
| Printer setting | The program does not specify a format; the setting in the driver applies. |

The button **“Defaults”** under “Layout & calibration” resets all dimensions to these values at any time. A saved mode and the next free position are kept.

## Files

| File | Contents |
|---|---|
| `plakettendruck.json` | mode, printer, layout (sheet, single badge, roll), calibration per mode, next free position |
| `druckprotokoll.csv` | print log |

Where the files are:

| System | Folder |
|---|---|
| Windows | next to the `.exe` (portable) |
| Linux | `~/.config/umweltplakettendrucker/` |
| macOS | `~/Library/Application Support/Umweltplakettendrucker/` |

PDFs are stored in the system's temp folder.

## Note on the log

An entry is written as soon as the print job has been handed to the printer or the PDF has been created. The program cannot determine whether the print was actually successful. If a print went wrong, simply set the start position back.

## Versions

- **0.0.7**: Bug fixed: since 0.0.4, direct printing of the badge sheet produced an empty sheet with some drivers (e.g. Brother) because the special format was passed to the driver incorrectly. Now A4 is reported, adjustable under “Paper size for the printer”. The program also checks before printing whether the content fits on the driver's page.
- **0.0.6**: Selectable paper source (Windows): list of the printer's trays, saved per mode.
- **0.0.5**: Text field re-measured on a real badge sheet: 56 × 18 mm, centre 15.25 mm below the badge centre (previously 60 × 20 mm, 11.5 mm). Unchanged estimates from earlier versions (A4 grid 95 × 90 mm, old text field) are automatically replaced by the new default values at start; values you entered yourself and the printer offset are kept.
- **0.0.4**: Default values for the badge sheet: 2 × 3 fields of 103 × 101.5 mm, sheet 206 × 304.5 mm. The carrier sheet for single badges is now always A4, and in the German interface the mode is called “Plakettenbogen” instead of “A4-Bogen”.
- **0.0.3**: Default values for badge and text field according to 35. BImSchV (Ø 80 mm, text field 60 × 20 mm)
- **0.0.2**: “Info” menu with help and “about”, German and English, updates via system certificates and proxy
- **0.0.1**: first version with sheet, single badge, label roll, direct printing, log and update function

## Support

If the program helps you, I'd appreciate a coffee: [ko-fi.com/areadox](https://ko-fi.com/areadox) – voluntary, no strings attached.

## Licence

[MIT](LICENSE), © 2026 areadox.

The embedded font DejaVu Sans Bold is under its own free licence, see `assets/DejaVu-LICENSE.txt`.
