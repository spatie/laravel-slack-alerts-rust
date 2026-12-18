# Changelog

All notable changes to `spatie-laravel-slack-alerts` will be documented in this file.

## 0.1.3 - Unreleased

- Require Package Tools >=0.1.10, <1.0 to keep nested package providers distinct. `service_provider()` now returns `Package<Config>` instead of `Package`.
- Require Laravel Rust >=0.3.0, <1.0 and test 0.3, 0.4 and the latest release.

## 0.1.2 - 2026-12-07

- Require serde_json 1.0.157 or later to address RUSTSEC-2026-0649 and RUSTSEC-2026-0650.

## 0.1.1 - 2026-12-03

- Select webhooks, queues and message options directly on an injected `SlackAlert`, without cloning it. Selectors now borrow the service and return an independent configured copy.
- Simplify the README and guides, lead with injection, and use Laravel duration helpers. Move release and CI instructions to maintainer documentation.

## 0.1.0 - 2026-12-03

- Initial release with Laravel Rust service provider, typed configuration, queued Slack delivery, Block Kit, named and custom webhooks, synchronous sending, legacy payload overrides, and replaceable jobs.
