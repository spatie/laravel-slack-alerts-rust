---
title: Installation and setup
weight: 3
---

You can install the package via Cargo:

```sh
cargo add spatie-laravel-slack-alerts
```

Requires Rust 1.99+, Laravel Rust `>=0.3.0, <1.0` and Laravel Package Tools `>=0.1.10, <1.0`.

`service_provider()` returns `spatie_package_tools::Package<spatie_slack_alerts::Config>`. The package-owned marker keeps this provider distinct from other nested package providers.

Register the provider in your application's `src/app.rs`:

```rust
use laravel::Application;
use spatie_slack_alerts::service_provider;

Application::configure()
    .with_providers(|providers| {
        providers.add(service_provider());
    });
```

You can set a `SLACK_ALERT_WEBHOOK` env variable containing a valid Slack webhook URL. You can learn how to get a webhook URL [in the Slack API docs](https://api.slack.com/messaging/webhooks).

```dotenv
SLACK_ALERT_WEBHOOK=https://hooks.slack.com/services/your/webhook/url
SLACK_ALERT_ENABLED=true
SLACK_ALERT_QUEUE=default
```

Alternatively, customize the package's configuration in `with_config`:

```rust
# use laravel::Application;
use spatie_slack_alerts::{Config, service_provider};

let app = Application::configure()
#   .for_testing(env!("CARGO_MANIFEST_DIR"))
    .with_providers(|providers| { providers.add(service_provider()); })
    .with_config(|config, _| {
        let slack = config.section_mut::<Config>();
        slack.webhook_urls.insert("default".into(), "https://example.com/default".into());
        slack.webhook_urls.insert("marketing".into(), "https://example.com/marketing".into());
        slack.queue = "notifications".into();
    })
    .create();
# assert_eq!(app.config().section::<Config>().queue, "notifications");
```

`Config` has four public settings: `enabled` (true by default), `webhook_urls` (the default URL comes from the environment), `queue` (`default`), and `job` (the callback that dispatches `SendToSlackChannelJob`). The [usage guide](usage.md#customizing-the-job) shows how to replace the job. Malformed boolean environment settings stop startup instead of silently enabling alerts.

Missing or empty webhook settings skip delivery. Invalid configured URLs return `Error::InvalidWebhook`. Only HTTP and HTTPS URLs with a host are accepted. Webhook URLs contain credentials; do not put real ones in source control. The configuration, alert and job Debug implementations redact webhook values.

For queued production delivery, configure a Laravel [queue connection and worker](https://laravel.com/rust/docs/queues). If you choose the database connection, enable the application's database driver and create Laravel's queue tables there.
