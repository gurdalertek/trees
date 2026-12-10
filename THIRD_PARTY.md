# Attribution and licensing

**Plant variety data from Wind River Greens Plant Database (CC BY 4.0).**

- Data: https://github.com/bripatch/plant-variety-database
- Original interactive site: https://plants.windrivergreens.com
- License: https://creativecommons.org/licenses/by/4.0/
- The installer copies the upstream LICENSE, records the commit (or local archive provenance) and hashes all seven files. The application indexes and normalizes values for filtering and creates descriptive analytics; original CSV files are not rewritten. Filtered spreadsheet-safe exports may prefix formula-like text with an apostrophe.

Functional design inspired by TahriT/PLANTalytics (https://github.com/TahriT/PLANTalytics, upstream MIT software). This is a separate native implementation; no upstream application code, images, scraped PFAF or Permapeople data are redistributed. It is not an official release of either project.

Visual direction adapted from the Hallmark Cobalt style used in Data Imputer: https://www.usehallmark.com/themes/cobalt/. No Hallmark assets are bundled.

Poppins: SIL Open Font License 1.1, upstream https://github.com/google/fonts/tree/main/ofl/poppins. Font files and OFL text are fetched locally by the installer and embedded in the executable. The source ZIP contains no font binaries.

Rust dependencies retain their respective licenses. Use `cargo metadata --locked --format-version 1` to inspect the resolved dependency list. Review those licenses if redistributing a binary.
