# WingetStore plan
- [x] Verify winget output (fixed-width table, `winget export` JSON) and catalog IDs via `winget show`
- [x] gpui-kit 1.0.0 builds (needs nightly: gpui-macros uses unstable `trim_prefix`)
- [x] winget.rs: pure parsers (+tests), CREATE_NO_WINDOW command runner
- [x] catalog.rs: curated popular apps by category (card per category)
- [x] main.rs: cards UI (accent bar + checkbox rows), search (debounced), Download button, uncheck installed => confirm + uninstall
- [x] Verify: tests, launch app, real install/uninstall of a small package

## Review
Install/uninstall via real winget not exercised end-to-end (would modify this machine); parsers tested on real fixture.

## Apply flow (confirm + progress)
- [x] Download button -> confirmation dialog listing pending installs (Cancel / Apply)
- [x] Apply -> progress dialog (overall bar, per-app Waiting/Spinner/Installed/Failed), sequential installs, Close enabled when finished
- Verified: compiles, parser tests pass. Dialog UI/real installs not exercised by me (GUI + modifies machine).

## i18n (az-AZ, en-EN, ru-RU, tr-TR)
- [x] `assets/locales/<code>.json` flat key->text files; `src/i18n.rs` scans the folder, so new language / text change = JSON only
- [x] Language buttons in header (generated from the files), choice saved in %APPDATA%\WingetStore\language.txt
- [x] Catalog: `cat.<title>` and optional `desc.<winget id>` keys; missing => English from catalog.json
- Verified: build, tests (incl. every locale has all UI keys), app launches. Visual switch not clicked by me.

## Refactor (modules / reusable components)
- [x] `main.rs` 493 -> 17 lines. New: `model.rs` (Op/Step/Status/Entry/QueueItem), `selection.rs` (tick/untick/busy state + tests), `store.rs` (state + operations), `view.rs` (rendering), `assets.rs` (shared asset lookup, replaces duplicated code in catalog/i18n), `ui/{card,confirm,batch,status_bar}.rs` (reusable, Store-agnostic)
- Verified: no warnings, 8 tests pass, app launches and stays running. Behaviour unchanged; GUI clicks not exercised by me.

## Sidebar, settings, dark theme
- [x] `ui/choice_select.rs` generic dropdown (replaces lang_select); `settings.rs` persisted prefs + `ThemePref` (system/light/dark)
- [x] Icon-only `Sidebar` (Apps, Settings); settings page with language + theme selects; new locale keys in all 4 languages
- Verified: clippy clean, 9 tests, launched with dark theme (screenshot: dark cards + icon sidebar). Select dropdown clicks not exercised by me.

## Settings page redesign (advisor-reviewed, gpui-kit design guides)
- [x] `ui/settings_page.rs`: scrollable, width-limited page; title + subtitle; sections (heading + one card, divided rows); row = label + description left, control right
- [x] Theme: 3-option `Select` -> segmented `ButtonGroup` (small visible set); remove `theme_select` state/subscription/relabel from `store.rs`
- [x] New locale keys (section headings, row descriptions, subtitle) in all 4 locales
- [x] clippy + tests, launch (screenshots NOT taken, see review)

Review: clippy clean, 9 tests pass (incl. locale-key check), app launches and stays running. Not exercised by me: opening the Settings page, theme button clicks, light/dark screenshots (no GUI driver available here). Removed now-unused `choice_select::relabel` and `theme_select` state.
