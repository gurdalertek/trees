# Plant Explorer v0.1.0

A native Rust desktop reimplementation inspired by the PLANTalytics Explorer, with the independent Wind River Greens Plant Variety Database (CC BY 4.0) as its **only** plant dataset. No GCC data. Not an official PLANTalytics product.

## Linux Mint installation

Extract `PlantExplorer-v0.1.zip` into Downloads, then:

```bash
cd ~/Downloads/PlantExplorer-v0.1
bash install.sh
```

Run `plantexplorer` from the application menu or terminal. If the terminal cannot find it:

```bash
~/PlantExplorer/bin/plantexplorer
```

The installer checks apt packages, installs/reuses rustup stable, downloads and embeds Poppins, downloads the requested dataset as one Git snapshot, generates/reuses Cargo.lock, runs all tests, builds the release and checks the real data before activating the binary. It does not need SQLite, Ollama, Python, JavaScript, Node.js, a web server or a browser runtime. Initial installation needs Internet access (unless you supply local sources and already have all dependencies). The application itself has no network client; only explicit source hyperlinks open your external browser.

The source ZIP does **not** contain the 1,972-row dataset or the font files; the authoring environment could not retrieve the full files. The installer fetches them from the original repositories. No synthetic data is substituted. If the canonical dataset changes, the UI uses actual loaded counts and reports schema errors.

Optional controls:

```bash
# Reuse a local clone/archive root containing LICENSE and data/:
PLANTEXPLORER_SOURCE_DATA=/path/to/plant-variety-database bash install.sh
# Choose a published branch/tag instead of main:
PLANTEXPLORER_DATA_REF=your-tag bash install.sh
# Reduce compilation RAM use:
PLANTEXPLORER_JOBS=1 bash install.sh
# Update rustup's stable toolchain if required:
PLANTEXPLORER_UPDATE_RUST=1 bash install.sh
```

For local Git clones the installer copies the chosen committed revision (not uncommitted edits). For local ZIP archives it records local provenance and checksums, not an invented Git commit. All seven CSVs are copied and never changed by the app. To update data without losing the saved snapshot, rerun the installer. Existing snapshots remain in `~/PlantExplorer/snapshots/`. If a previously imported custom folder is active, select the new `~/PlantExplorer/data` folder manually. The app accepts an upstream repo root or its `data` folder.

## Use

- Explorer: search common/Latin names, cultivar/category and descriptions; intersect USDA hardiness, water, sun, difficulty, container suitability, soil/season keywords, harvest time, source availability and nutrition filters. Trees only = fruit-tree, nut-tree, ornamental-tree, shade-tree categories (does not automatically classify palms or tropical plants). Table has frozen headers and virtualized rows, horizontal scrolling, click-to-sort, and a text-card mode.
- Inspector: overview, growing details, original calendar windows, companion plants, nutrition, outbound source links, and every raw variety field. Select a plant, then Save plant or Compare +. Saved plants persist locally; comparisons are session-local.
- Analytics: linked clickable category, light, water, difficulty and zone bars; nutrition scatter with selectable axes. Click a scatter point to inspect the variety. The convenience score (0–3) counts easy difficulty, low water and container friendliness; it is descriptive, not agronomic suitability.
- Planting calendar: choose a USDA zone and click an activity/month cell to filter varieties. Aggregates count distinct varieties, not rows. Reversed/incomplete ranges are preserved in the raw data but omitted from the chart because they are ambiguous. Calendar zone is separate from the hardiness filter; selecting a hardiness zone also sets the calendar zone.
- Compare: up to four varieties, with source growing attributes and nutrition side by side.
- Data & sources: actual imported counts, source attribution, snapshot commit, and join integrity report. Rows with conflicting IDs/slugs/categories are not attached to the wrong plant.
- Export CSV: filtered and sorted original variety columns, with spreadsheet-formula protection; `--raw` CLI export preserves exact text. Choose a destination outside the source directory. Saved favorites and comparison choices do not rewrite source files.

## Terminal usage (optional)

```bash
plantexplorer --version
plantexplorer --help
plantexplorer check-data
plantexplorer search apple --trees
plantexplorer export ~/trees.csv --trees
plantexplorer --data ~/some-dataset/data check-data
```

## Data and limitations

The upstream README reports 1,972 cultivars, 30 categories, 13 zones, 20,728 calendar rows, 21,880 companion pairs, 1,036 nutrition rows and 2,327 source links. These are upstream-reported counts, not counts verified by running this build. The installer reports actual counts. The dataset is a mixed plant/cultivar catalogue, not an exhaustive tree encyclopedia. The calendar is US-oriented. USDA hardiness is a winter-minimum temperature concept; it does not measure extreme heat, drought, or Gulf climate suitability. Data may contain inaccuracies, ambiguous ranges, incorrect links or generalized food-level nutrition matches. No independent botanical validation is performed. A missing value is unknown, not zero, safe or unsuitable.

PLANTalytics features not replicated because the chosen data lacks the necessary variables: plant photos, geographic ZIP/map lookups, family/pollinator/toxicity charts, flowering month, edible/medicinal/other-use scores. The native explorer replaces those with cultivation and nutrition analytics, a planting calendar and a cultivar comparison. It does not invent a biological field, scrape the PLANTalytics datasets or provide edible-part safety certification. No automated web enrichment or AI is included in this version.

## Files

```text
~/PlantExplorer/
  bin/plantexplorer
  source/v0.1/
  data -> snapshots/<commit>/
  snapshots/<commit>/ (seven original CSVs, license, provenance, SHA256SUMS)
  licenses/
  cache/target/
  logs/install-v0.1.log
  logs/dataset-validation.json
  logs/Cargo.lock.v0.1
~/.config/plant-explorer/preferences.json
~/.local/bin/plantexplorer -> ~/PlantExplorer/bin/plantexplorer
```

`uninstall.sh` removes the launcher and executable only. It preserves datasets, favorites, source and cache. Logs and source are separate from Data Imputer.

## Build status

Source distribution. Rust/Cargo and registry access were not available in the authoring environment, and the full upstream archive could not be downloaded. Compilation, nine Rust tests, and live data smoke test have not been executed here. `install.sh` enforces all three before activating the executable. A GUI smoke test remains manual. See `docs/VALIDATION.md` and `docs/ARCHITECTURE.md`.

Plant variety data from Wind River Greens Plant Database (CC BY 4.0): https://plants.windrivergreens.com. See `THIRD_PARTY.md` for further attribution.

## Licensing and Attribution

### Software

Plant Explorer is released under the MIT License.
See [LICENSE](LICENSE) for details.

Copyright (c) 2026 Gurdal Ertek.

### Botanical Dataset

Plant variety data from
[Wind River Greens Plant Database](https://plants.windrivergreens.com/)
(CC BY 4.0).

- Original repository: https://github.com/bripatch/plant-variety-database
- License: https://creativecommons.org/licenses/by/4.0/

The botanical dataset is licensed separately from the software.
The MIT software license does not replace the dataset license.

### Project Inspiration

This application is inspired by PLANTalytics:
https://github.com/TahriT/PLANTalytics

PLANTalytics is licensed under the MIT License.

Plant Explorer is an independent native Rust desktop implementation.

### Third-Party Components

See [THIRD_PARTY.md](THIRD_PARTY.md) for additional
licensing information and acknowledgments.

