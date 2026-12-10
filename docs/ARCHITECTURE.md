# Architecture

Independent native Rust application with Cobalt-style eframe/egui widgets. Data loading and export happen on background threads; immutable snapshots are held by `Arc`. Filter results and aggregate counts are cached in GUI state and recalculated when filters or zone change. The table uses one horizontal scroll area with its header outside the vertical body, and `show_rows` for virtualization. No database daemon is required; the source CSV files already are a relational snapshot and the application builds in-memory indexes.

- `data.rs`: strict CSV reader with required-column checks, lossless original fields, unique ID validation, relationship indexes, raw display, conservative normalization, intersecting filters, deterministic sorting, zone/month counts, nutrition lookups, and CSV export.
- `gui.rs`: filters, native workspace, frozen table header, virtualized table/text-card view, inspector, analytics, calendar, comparison, attribution and quality report. No network calls.
- `prefs.rs`: local saved-plant keys and last data directory/calendar zone. Persistent keys combine category, slug and source ID; a change to these upstream identifiers may invalidate favorites. Preference file uses temp-and-rename.
- `main.rs`: GUI-first CLI with data validation, search and export.
- `install.sh`: apt checks, rustup, Poppins, data snapshot, lockfile, tests, compilation, real-data validation, activation. An existing executable is not overwritten until tests and real-data validation succeed.

Join keys: `variety_id` is authoritative when present; provided slug/category must agree. If ID is absent, an unambiguous slug/category pair may be used. Mismatched or missing joins are counted and kept in original CSV, but not displayed for an unrelated cultivar. Nutrition plots exclude contradictory measurements and missing values. Calendar ranges with missing or reversed endpoints are excluded from aggregates. Repeated calendar rows count a cultivar only once in each activity/month. The original data is preserved and accessible in the inspector.

Cobalt design: solid #2455FF accent, white and cool-gray flat surfaces, thin separators, compact Poppins type, conventional rectangular controls. The UI intentionally does not use remote photos, gradients, animated decorations or a webview.
