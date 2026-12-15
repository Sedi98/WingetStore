# WingetStore

A simple, fast graphical "app store" for Windows built on top of [winget](https://learn.microsoft.com/en-us/windows/package-manager/winget/).
Pick apps from curated categories (or search), tick what you want, press **Download** — WingetStore installs them one after another and shows progress.
Unticking an installed app uninstalls it (after confirmation).

Written in Rust with [gpui-kit](https://crates.io/crates/gpui-kit).

## Features

- Curated catalog of popular apps grouped into category cards (`assets/catalog.json`)
- Search the whole winget repository
- Batch install with a confirmation dialog and a progress dialog
- Uninstall by unticking an installed app
- Icon sidebar with a Settings page: language and theme (system / light / dark)
- Languages: Azerbaijani, English, Russian, Turkish — add a new one by dropping a JSON file into `assets/locales/`

## Requirements

- Windows 10 / 11 with [winget](https://learn.microsoft.com/en-us/windows/package-manager/winget/) available (`App Installer`)

## Install

Download `WingetStore-<version>-x64.exe` from the [Releases](https://github.com/Sedi98/WingetStore/releases) page and run it (a `.zip` with the editable `assets` folder is also provided).
The executable is self-contained (catalog and translations are embedded). To customise, put an `assets` folder next to it — files there override the built-in ones, no recompiling needed.

## Build from source

This project needs the **nightly** Rust toolchain (pinned in `rust-toolchain.toml`, installed automatically by `rustup`).

```sh
git clone https://github.com/Sedi98/WingetStore.git
cd WingetStore
cargo run --release
cargo test
```

## Customising

| What | Where |
| --- | --- |
| Add / remove catalog apps | `assets/catalog.json` |
| Add a language | new `assets/locales/<code>.json` (copy `en-EN.json`) |
| Change a text | the matching key in `assets/locales/*.json` |

## Contributing

Contributions are welcome — see [CONTRIBUTING.md](CONTRIBUTING.md). Please follow the [Code of Conduct](CODE_OF_CONDUCT.md).
Security issues: see [SECURITY.md](SECURITY.md).

## Support

If WingetStore is useful to you, you can support its development: [Donate](https://cayvoy.com/donate/sadi5309). Thank you!

## License

[MIT](LICENSE) © 2026 Sedi98
