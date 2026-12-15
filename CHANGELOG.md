# Changelog

All notable changes to FM-RS (FinancialMarket-RS), called marches-rs up to 0.2. Versions follow [semantic versioning](https://semver.org/).

## 0.3.0 — 2026-12-15

### Changed

- The project is renamed **FM-RS** (FinancialMarket-RS). The repository is now `PIWI10/FM-RS` (the old address redirects), the binary and the crate `fm-rs`, the release archive `fm-rs-x86_64-linux.tar.gz`.
- Settings, cache and webview data move from `marches-rs` to `fm-rs` folders (`~/.config`, `~/.cache`, `~/.local/share`) on the first start, when the new folder does not exist yet.
- Environment variables are `FM_RS_LANG`, `FM_RS_DEBUG` and `FM_RS_URL`; the `MARCHES_*` names still work.
- The launcher entry is `fm-rs.desktop`, named FM-RS; `desktop install` removes the `marches-rs.desktop` entry and its icon. The window title and the brand in the app read FM-RS.
- `install.sh` turns an installed `marches-rs` binary into a link to `fm-rs`.

### Compatibility

- `watchlist.json`, `config.json` and the JSON printed by `fetch` are unchanged.
- The page is now served as `fm://`: the chart range and sort order remembered by the dashboard start over once.

## 0.2.0 — 2026-12-09

### Added

- Command line: `quote` (terminal table with sparklines), `list`, `add`, `rm`, `search`, `news`, `lang`, `info`, with `--json` output.
- `add` checks the symbol against the data source before saving it and proposes a label and a group.
- `waybar`: JSON for a Waybar custom module, with a tooltip of the whole watchlist and an optional rotation.
- Watchlist editor in the dashboard: search by name, add, remove (key `L`).
- Any watchlist group gets its own tab; tabs of empty groups are hidden.
- English interface next to the French one, chosen from the system language, `config.json`, `MARCHES_LANG` or `--lang`.
- News feeds are configurable (`feeds` in `config.json`), RSS 2.0 or Atom.
- `desktop install` / `desktop uninstall` for the launcher entry and the icon; `install.sh` for a one-command install.
- Symbol kinds beyond stocks: currency pairs show four decimals, bond yields a percentage.
- Tests on recorded responses for every parser, CI, and a release workflow.

### Changed

- A symbol that the source wrongly reports as unknown is asked again, then served from the last snapshot instead of disappearing.
- The NVIDIA explicit-sync workaround is only applied under Wayland with the NVIDIA driver loaded.
- Feed dates are parsed for RFC 2822 with numeric time zones and for RFC 3339.
- An unknown command or option is now an error instead of opening the dashboard.
- The launcher entry is `marches-rs.desktop` (it replaces `Marches.desktop` from 0.1).

### Compatibility

- `watchlist.json` keeps its format. The JSON printed by `fetch` keeps its fields and gains `lang`, `sig`, `exchange`, `subKind` and, on news items, `source`.

## 0.1.0 — 2026-11-11

- Dashboard window (overview, tech, crypto and energy, commodities, news), `fetch` and `chart` commands, disk cache, single instance.
