---
title: Introduction
weight: 1
---

This package can quickly send alerts to Slack. You can use this to notify yourself of any noteworthy events happening in your app.

```rust
use laravel::prelude::*;
use spatie_slack_alerts::SlackAlert;

async fn notify(alert: Inject<SlackAlert>) -> laravel::Result<()> {
    alert.message("You have a new subscriber to the newsletter!").await?;
    Ok(())
}
```

Under the hood, a job is used to communicate with Slack. With an asynchronous queue connection, this prevents your app from failing in case Slack is down. Applications can configure multiple webhooks, send Block Kit blocks, and replace the delivery job.

Start with [installation and setup](installation-and-setup.md), then [usage](usage.md).
