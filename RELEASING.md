# Releasing

## Repository protections

The `release` environment must have administrator bypass disabled, no required reviewers, and exactly one custom deployment policy allowing tags matching `v*`. An active tag ruleset must restrict creation, updates and deletion of `v*` tags to maintainers and admins. Review these settings at https://github.com/spatie/laravel-slack-alerts-rust/settings/environments and https://github.com/spatie/laravel-slack-alerts-rust/settings/rules.

The crates.io trusted publisher for `spatie-laravel-slack-alerts` uses repository `spatie/laravel-slack-alerts-rust`, workflow `release.yml`, and environment `release`. Only the publish job has `id-token: write`; `rust-lang/crates-io-auth-action@v1` exchanges OIDC credentials for a short-lived crates.io token after validation, tests and an archive-verifying dry run succeed. No long-lived registry token is needed in GitHub Actions.

The workflow verifies the environment protections before authentication. Missing protections, extra deployment rules and API access failures stop the release. It does not change repository settings.

## Release a patch

After release authorization, update Cargo.toml, Cargo.lock and CHANGELOG.md, run the checks in [CONTRIBUTING](CONTRIBUTING.md), and merge to `main` once all platform and Laravel compatibility checks pass. A maintainer or admin tags that reviewed commit with `v` followed by its exact manifest version and pushes the tag. Publishing then runs automatically without deployment approval.

The publication dry run compiles and verifies the packaged archive before authentication. This package does not need a database driver for archive verification. If a future framework version requires one, pass `--features laravel/database-sqlite` to both publication commands rather than skipping verification.

The workflow permits only the next stable patch of the highest stable version returned by crates.io, including yanked versions. For example, after `1.4.8`, only `v1.4.9` is allowed. It rejects major or minor bumps, skipped or repeated patches, prereleases, build metadata, tag/manifest mismatches and commits outside `main` before authentication or publication. Registry lookup failures, missing crates and crates without stable versions also stop the workflow. There is no manual dispatch trigger.

The initial release is 0.1.0. After that, only patch releases are allowed. Do not publish minor or major releases.
