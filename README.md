# Quickly send a message to Slack

[![Crates.io](https://img.shields.io/crates/v/spatie-laravel-slack-alerts.svg?style=flat-square)](https://crates.io/crates/spatie-laravel-slack-alerts)
[![Tests](https://github.com/spatie/laravel-slack-alerts-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/spatie/laravel-slack-alerts-rust/actions/workflows/ci.yml)
[![Downloads](https://img.shields.io/crates/d/spatie-laravel-slack-alerts.svg?style=flat-square)](https://crates.io/crates/spatie-laravel-slack-alerts)

This package can quickly send alerts to Slack. You can use this to notify yourself of any noteworthy events happening in your app.

```rust
# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
# let app = laravel::Application::configure().for_testing(env!("CARGO_MANIFEST_DIR"))
#     .with_providers(|p| { p.add(spatie_slack_alerts::service_provider()); })
#     .with_env("SLACK_ALERT_WEBHOOK", "https://example.com/webhook").create();
# app.scope(async || -> Result<(), Box<dyn std::error::Error>> {
# let http = laravel::http::client::fake();
# let alert = app.resolve::<spatie_slack_alerts::SlackAlert>().await;
alert.message("You have a new subscriber to the newsletter!").await?;
# http.assert_sent(|r| r.data()["text"] == "You have a new subscriber to the newsletter!");
# Ok(()) }).await?;
# Ok(()) }
```

Under the hood, a job is used to communicate with Slack. With an asynchronous queue connection, Slack outages do not interrupt the request that dispatched the alert. Queue dispatch failures and synchronous delivery failures return errors.

## Support us

[<img src="https://spatie.be/github-ad-image/laravel-slack-alerts-rust.jpg" width="419px" />](https://spatie.be/github-ad-click/laravel-slack-alerts-rust)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Installation

You can install the package via Cargo:

```sh
cargo add spatie-laravel-slack-alerts
```

Requires Rust 1.99+, Laravel Rust `>=0.1.0, <1.0`, and Laravel Package Tools `>=0.1.5, <1.0`.

Register the provider in your application's `src/app.rs`:

```rust
use laravel::Application;
use spatie_slack_alerts::service_provider;

Application::configure()
    .with_providers(|providers| {
        providers.add(service_provider());
    });
```

Set `SLACK_ALERT_WEBHOOK` to a valid [Slack webhook URL](https://api.slack.com/messaging/webhooks). See [installation and setup](https://spatie.be/docs/laravel-slack-alerts-rust/v1/installation-and-setup) for configuration.

## Usage

Inject `SlackAlert` into your handler or job:

```rust
use laravel::container::Inject;
use spatie_slack_alerts::SlackAlert;

async fn notify(alert: Inject<SlackAlert>) -> laravel::Result<()> {
    alert.message("A message *with some bold statements*.").await?;
    Ok(())
}
```

Send Block Kit blocks with `blocks()`. Choose named or custom webhook URLs with `to()`, and a different queue with `on_queue()`. Use `sync(true)` for immediate delivery. Builder methods consume and return a configured copy; clone the resolved service before changing its options.

The public `Config` exposes the webhook map, enabled flag, queue and job dispatcher. Applications can replace the job to customize retries, timeouts, middleware or delivery. See the [usage guide](https://spatie.be/docs/laravel-slack-alerts-rust/v1/usage).

## Testing

Use Laravel's queue and HTTP fakes to assert queued alerts and outgoing payloads without contacting Slack. The [testing guide](https://spatie.be/docs/laravel-slack-alerts-rust/v1/testing) includes examples.

```sh
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
```

## Changelog

Please see [CHANGELOG](CHANGELOG.md) for more information on what has changed recently.

## Contributing

Please see [CONTRIBUTING](CONTRIBUTING.md) for details.

## Security vulnerabilities

Please review [our security policy](SECURITY.md) on how to report security vulnerabilities.

## Credits

- [Niels Vanpachtenbeke](https://github.com/Nielsvanpach)
- [Freek Van der Herten](https://github.com/freekmurze)
- [All contributors](https://github.com/spatie/laravel-slack-alerts-rust/graphs/contributors)

## License

The MIT License (MIT). Please see [License File](LICENSE.md) for more information.
