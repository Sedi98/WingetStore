# Changelog

All notable changes are documented here. Format based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), versioning follows [SemVer](https://semver.org/).

## [Unreleased]

### Added
- Donation link (GitHub Sponsor button and README)
- Application icon (Fluent UI System Icons, MIT) embedded in the executable
- Icon-only sidebar with Apps and Settings pages
- Settings page: language dropdown and theme (System / Light / Dark), both remembered

### Changed
- Redesigned settings page: scrollable, grouped sections with descriptions, theme as a segmented control

## [0.1.0] - 2026-12-15

### Added
- Curated app catalog grouped by category, plus winget search
- Batch install with confirmation and progress dialogs
- Uninstall by unticking an installed app (with confirmation)
- Languages: az-AZ, en-EN, ru-RU, tr-TR (editable JSON files in `assets/locales`)
- CI and release automation via GitHub Actions
