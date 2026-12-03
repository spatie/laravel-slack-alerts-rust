---
title: Introduction
weight: 1
---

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

Under the hood, a job is used to communicate with Slack. With an asynchronous queue connection, this prevents your app from failing in case Slack is down. Applications can configure multiple webhooks, send Block Kit blocks, and replace the delivery job.

Start with [installation and setup](installation-and-setup.md), then [usage](usage.md).
