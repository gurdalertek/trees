# Validation status

Source-level review only. The authoring environment has no Rust compiler or Cargo and cannot resolve GitHub raw-file DNS or fetch crates. The public upstream README, live explorer text, and CSV header/sample records were inspected. The full upstream dataset was not retrieved into the build environment; the installer downloads it and runs the actual data checker. No simulated plant records are presented as real data.

Nine included Rust regression tests:

1. CSV quoted multiline input, identity joins, unmatched and conflicting references.
2. Real-world-style prose in light/water/difficulty filters.
3. Numeric day ranges, hardiness boundaries, missing and nonfinite values.
4. Filter intersection and conservative upper-end day-range filtering.
5. Calendar counts, duplicate rows and ambiguous reversed ranges.
6. Conflicting nutrition values and missing-last sorting.
7. CSV export and protection of original dataset, formula-like text.
8. Required-file error handling.
9. Duplicate primary key rejection.

These tests use synthetic fixtures solely for testing. They are not bundled production data. All nine must pass during installation. The installer also compiles the executable and runs `check-data` and a tree search against the actual downloaded seven-file dataset. Schema mismatches stop installation; missing/conflicting linked rows are reported rather than silently assigned.

Manual acceptance steps after install:

- Launch, wait for the actual data row count; check data path and snapshot under Data & sources.
- Select Trees only, then a category; search a cultivar and inspect the raw fields.
- Scroll the table vertically (header remains visible) and horizontally (header stays aligned).
- Click analytics bars and calendar cells; compare result counts and individual calendar endpoints.
- Change nutrient axes and select a point. Verify no missing values were plotted as zeros.
- Save a plant; restart and check the saved-only filter.
- Compare two plants and export the selection; verify source files remain unchanged.
- Disconnect network after installation and repeat ordinary browsing. Explicit external source hyperlinks naturally need a browser/network.

No claim of successful Rust compilation or live GUI verification is made until those checks are executed on Linux Mint.

Authoring checks completed: both shell scripts passed separate `bash -n` runs; Rust files passed a lexer/delimiter scan (not a compiler check); synthetic CSV fixtures were parsed with an independent CSV reader and have consistent column counts; Cargo.toml parsed as TOML; the icon parsed as SVG XML; the table header is structurally outside the vertical scroll area. These checks do not substitute for executing the Rust test suite.
