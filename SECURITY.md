# Security Policy

## Supported versions

Only the latest release receives security fixes.

## Reporting a vulnerability

Please **do not** open a public issue. Use GitHub's private reporting instead:
[Report a vulnerability](../../security/advisories/new).

Include steps to reproduce and the affected version. You can expect an initial response within a few days.

## Scope notes

WingetStore runs `winget` with the package ids you select and reads `assets/catalog.json` next to the executable. Only run builds from the official [Releases](../../releases) page, and only edit the catalog with ids you trust.
