---
title: Usage
weight: 4
---

To send a message to Slack, simply call `message()` on the injected `SlackAlert` service and pass it any message you want.

```rust
# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
# let app = laravel::Application::configure().for_testing(env!("CARGO_MANIFEST_DIR"))
#     .with_providers(|p| { p.add(spatie_slack_alerts::service_provider()); })
#     .with_env("SLACK_ALERT_WEBHOOK", "https://example.com/default").create();
# app.scope(async || -> Result<(), Box<dyn std::error::Error>> {
# let http = laravel::http::client::fake();
let alert = app.resolve::<spatie_slack_alerts::SlackAlert>().await;
alert.message("You have a new subscriber to the newsletter!").await?;
# http.assert_sent_count(1);
# Ok(()) }).await?;
# Ok(()) }
```

Handlers and jobs can request `Inject<SlackAlert>` directly. The service contains final application configuration. Builder methods consume and return `Self`; `(*alert).clone()` gives you an independent builder without changing the injected service.

## Sending blocks

Slack supports rich formatting using its [Block Kit](https://api.slack.com/block-kit) API. Send a set of blocks using `blocks()`:

```rust
# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
# let app = laravel::Application::configure().for_testing(env!("CARGO_MANIFEST_DIR"))
#     .with_providers(|p| { p.add(spatie_slack_alerts::service_provider()); })
#     .with_env("SLACK_ALERT_WEBHOOK", "https://example.com/default").create();
# app.scope(async || -> Result<(), Box<dyn std::error::Error>> {
# let http = laravel::http::client::fake();
# let alert = app.resolve::<spatie_slack_alerts::SlackAlert>().await;
use serde_json::json;

alert.blocks(vec![json!({
    "type": "section",
    "text": {
        "type": "mrkdwn",
        "text": "You have a new subscriber to the newsletter!"
    }
})]).await?;
# http.assert_sent(|r| r.data()["blocks"][0]["text"]["text"] == "You have a new subscriber to the newsletter!");
# Ok(()) }).await?;
# Ok(()) }
```

## Using multiple webhooks

You can also use alternative webhooks by adding extra ones to the configuration:

```rust
# use laravel::Application;
# use spatie_slack_alerts::{Config, service_provider};
Application::configure()
    .with_providers(|providers| { providers.add(service_provider()); })
    .with_config(|config, _| {
        let slack = config.section_mut::<Config>();
        slack.webhook_urls.insert("default".into(), "https://example.com/default".into());
        slack.webhook_urls.insert("marketing".into(), "https://example.com/marketing".into());
    });
```

The webhook to use can be chosen using `to()`:

```rust
# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
# let app = laravel::Application::configure().for_testing(env!("CARGO_MANIFEST_DIR"))
#     .with_providers(|p| { p.add(spatie_slack_alerts::service_provider()); })
#     .with_config(|c, _| { c.section_mut::<spatie_slack_alerts::Config>().webhook_urls.insert("marketing".into(), "https://example.com/marketing".into()); }).create();
# app.scope(async || -> Result<(), Box<dyn std::error::Error>> {
# let http = laravel::http::client::fake();
# let alert = app.resolve::<spatie_slack_alerts::SlackAlert>().await;
(*alert).clone().to("marketing")
    .message("You have a new subscriber to the newsletter!").await?;
# http.assert_sent(|r| r.url() == "https://example.com/marketing");
# Ok(()) }).await?;
# Ok(()) }
```

### Using a custom webhook

The `to()` function also supports custom webhook URLs:

```rust
# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
# let app = laravel::Application::configure().for_testing(env!("CARGO_MANIFEST_DIR"))
#     .with_providers(|p| { p.add(spatie_slack_alerts::service_provider()); }).create();
# app.scope(async || -> Result<(), Box<dyn std::error::Error>> {
# let http = laravel::http::client::fake();
# let alert = app.resolve::<spatie_slack_alerts::SlackAlert>().await;
(*alert).clone().to("https://custom-url.com/webhook")
    .message("Some message.").await?;
# http.assert_sent(|r| r.url() == "https://custom-url.com/webhook");
# Ok(()) }).await?;
# Ok(()) }
```

### Sending a message to an alternative channel

For legacy incoming webhooks, you can send a message to another channel using `to_channel()`:

```rust
# use spatie_slack_alerts::SlackAlert;
# async fn example(alert: SlackAlert) -> Result<(), spatie_slack_alerts::Error> {
alert.to_channel("subscription_alerts").message("Some message.").await?;
# Ok(()) }
```

Modern Slack app webhooks ignore channel, username and icon overrides. They always use the channel and identity configured on the app. Use separate named webhooks for per-channel routing. See [Slack's documentation](https://docs.slack.dev/messaging/sending-messages-using-incoming-webhooks/).

## Queuing

By default, messages are sent by dispatching a job to the `default` queue. Configure Laravel's queue connection and run its worker as usual. The package does not create the application's queue tables.

### Configuring the queue

In your `.env` file, add:

```dotenv
SLACK_ALERT_QUEUE=queue_name
```

### Changing the queue at runtime

You can queue the job to a different queue than the one defined in config using `on_queue()`:

```rust
# use spatie_slack_alerts::SlackAlert;
# async fn example(alert: SlackAlert) -> Result<(), spatie_slack_alerts::Error> {
alert.on_queue("some-queue").message("Some message.").await?;
# Ok(()) }
```

### Customizing the job

The default job makes up to three attempts and stops after three errors. To set different retries, timeouts, middleware, or delivery behavior, create your own Laravel job and replace `Config::job`. The callback receives the complete delivery data and the selected queue/synchronous options:

```rust
use laravel::{Application, queue::{Queueable, job}};
use spatie_slack_alerts::{Config, SendToSlackChannelJob, service_provider};

#[derive(Debug, Queueable)]
struct CustomSlackJob {
    alert: SendToSlackChannelJob,
}

#[job(tries = 5, timeout = std::time::Duration::from_secs(10))]
impl CustomSlackJob {
    async fn handle(self) -> laravel::Result<()> {
        self.alert.handle().await
    }
}

let app = Application::configure()
#   .for_testing(env!("CARGO_MANIFEST_DIR"))
    .with_providers(|providers| { providers.add(service_provider()); })
    .with_config(|config, _| {
        config.section_mut::<Config>().job = |alert, options| {
            Box::pin(options.dispatch(CustomSlackJob { alert }))
        };
    })
    .create();
```

Your job can call `alert.handle().await`, inspect `alert.payload()`, modify its public fields, or replace delivery entirely. `DispatchOptions::dispatch()` works with any Laravel job and respects the queue and sync selection. Normal Laravel job injection is available for application services. Applications can also replace the `SlackAlert` binding in `with_services` or use `app.swap` in tests.

## Formatting

### Markdown

You can format messages with [Slack's markup](https://slack.com/help/articles/202288908-Format-your-messages). Text is sent unchanged, including empty strings and `"0"`.

```rust
# use spatie_slack_alerts::SlackAlert;
# async fn example(alert: SlackAlert) -> Result<(), spatie_slack_alerts::Error> {
alert.message("A message *with some bold statements* and _some italicized text_.").await?;
alert.message("<https://spatie.be|This is a link to our homepage>").await?;
# Ok(()) }
```

### Emoji

You can use the same emoji codes as in Slack. Custom emoji are also supported:

```rust
# use spatie_slack_alerts::SlackAlert;
# async fn example(alert: SlackAlert) -> Result<(), spatie_slack_alerts::Error> {
alert.message(":smile: :custom-code:").await?;
# Ok(()) }
```

### Mentioning

Use [mentions](https://api.slack.com/reference/surfaces/formatting#mentioning-users) to notify users and groups:

```rust
# use spatie_slack_alerts::SlackAlert;
# async fn example(alert: SlackAlert) -> Result<(), spatie_slack_alerts::Error> {
alert.message("A message that notifies <@U123456> and everyone who is <!here>").await?;
# Ok(()) }
```

### Icon change

For legacy incoming webhooks, change the icon next to the display name:

```rust
# use spatie_slack_alerts::SlackAlert;
# async fn example(alert: SlackAlert) -> Result<(), spatie_slack_alerts::Error> {
alert.clone().with_icon_url("https://example.com/tiny-icon.jpg").message("Some message.").await?;
alert.with_icon_emoji(":heart:").message("Some message.").await?;
# Ok(()) }
```

### Display name change

For legacy incoming webhooks, change the display name:

```rust
# use spatie_slack_alerts::SlackAlert;
# async fn example(alert: SlackAlert) -> Result<(), spatie_slack_alerts::Error> {
alert.with_username("More Descriptive Name").message("Some message.").await?;
# Ok(()) }
```

### Synchronous dispatch

By default, alerts are sent using jobs. Use `sync(true)` to send an alert immediately before continuing execution. `sync(false)` restores normal queued dispatch:

```rust
# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
# let app = laravel::Application::configure().for_testing(env!("CARGO_MANIFEST_DIR"))
#     .with_providers(|p| { p.add(spatie_slack_alerts::service_provider()); })
#     .with_env("SLACK_ALERT_WEBHOOK", "https://example.com/default").create();
# app.scope(async || -> Result<(), Box<dyn std::error::Error>> {
# let http = laravel::http::client::fake();
# let alert = app.resolve::<spatie_slack_alerts::SlackAlert>().await;
(*alert).clone().sync(true).message("Some message.").await?;
# http.assert_sent_count(1);
# Ok(()) }).await?;
# Ok(()) }
```

Disabled alerts and missing webhooks are a no-op. Invalid configured URLs and queue failures return `Error`. During synchronous dispatch, transport failures and non-2xx Slack responses also return errors. With an asynchronous queue connection, the worker handles delivery failures and retries them. Treat webhook URLs in stored job payloads as secrets and restrict access to queue storage and failed jobs.

### Usage in tests

Use Laravel's native queue fake to inspect messages, blocks, routing and counts, or the HTTP fake to check delivery without contacting Slack. See [testing](testing.md).
