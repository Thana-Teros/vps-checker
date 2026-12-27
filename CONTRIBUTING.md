Attempting to perform the InitializeDefaultDrives operation on the 'FileSystem' provider failed.
# Contributing

Contributions are welcome through GitHub pull requests.

Before opening a pull request:

1. Explain the user-visible change and any configuration or migration impact.
2. Keep secrets, real webhook URLs, bot tokens, chat IDs, and personal deployment data out of commits and logs.
3. Run the checks below with the locked dependency versions.
4. Update the README or `.env.example` when behavior or configuration changes.
5. Preserve each dependency's original license and notices when adding or changing dependencies. Update `docs/licences-dependances.md` and `THIRD-PARTY-NOTICES.txt` when needed.

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
```

Changes to notification output should cover both English and French, Discord and Telegram, including available and unavailable states. Use dry-run or local formatting checks; do not send messages to real user channels from CI.

Do not bump the application version for documentation-only or routine changes. Release tags follow the versioning and validation process documented in `VERSIONS.md` and `.github/workflows/release.yml`.

Contributions to VPS Checker are accepted for distribution under the project's `GPL-3.0-or-later` license. Third-party components retain their own licenses.

