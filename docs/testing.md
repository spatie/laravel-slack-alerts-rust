---
title: Testing
weight: 5
---

Use Laravel's native queue fake to test your code without sending messages to Slack. Register the package provider and a test webhook in your test application's `create` function first:

```rust
# use laravel::Application;
# fn create() -> Application {
#     Application::configure().for_testing(env!("CARGO_MANIFEST_DIR"))
#         .with_providers(|p| { p.add(spatie_slack_alerts::service_provider()); })
#         .with_env("SLACK_ALERT_WEBHOOK", "https://example.com/webhook").create()
# }
use laravel::queue;
use spatie_slack_alerts::{SlackAlert, SendToSlackChannelJob};

#[laravel::test(app = create)]
async fn sends_an_alert(app: Application) {
    let queue = queue::fake();

    app.resolve::<SlackAlert>().await.message("New subscriber!").await.unwrap();

    queue.assert_pushed_times::<SendToSlackChannelJob>(1);
}
```

To check the message and queue, use a predicate:

```rust
# use laravel::queue;
# use spatie_slack_alerts::SendToSlackChannelJob;
# fn check(queue: &laravel::queue::QueueFake) {
queue.assert_pushed_where::<SendToSlackChannelJob>(|job| {
    job.text.as_deref().is_some_and(|text| text.contains("subscriber"))
        && job.queue() == "default"
});
# }
```

Other available assertions include `assert_nothing_pushed()`, `assert_not_pushed::<SendToSlackChannelJob>()`, and `queue.pushed::<SendToSlackChannelJob>()` to inspect all recorded alerts. Blocks are available as `job.blocks`, and optional properties are public fields. The queue fake also captures synchronous jobs; use `except::<SendToSlackChannelJob>()` or drop the queue fake when you want the job to execute.

To test actual delivery, fake Laravel's HTTP client and invoke a job directly or send synchronously:

```rust
# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
# let app = laravel::Application::configure().for_testing(env!("CARGO_MANIFEST_DIR"))
#     .with_providers(|p| { p.add(spatie_slack_alerts::service_provider()); })
#     .with_env("SLACK_ALERT_WEBHOOK", "https://example.com/webhook").create();
# app.scope(async || -> Result<(), Box<dyn std::error::Error>> {
use laravel::http::client;
use spatie_slack_alerts::SlackAlert;

let http = client::fake();
let alert = app.resolve::<SlackAlert>().await;

alert.sync(true).message("Some message.").await?;

http.assert_sent_count(1);
http.assert_sent(|request| {
    request.url() == "https://example.com/webhook"
        && request.data()["text"] == "Some message."
});
# Ok(()) }).await?;
# Ok(()) }
```

Install fakes inside a Laravel test application context. If a test constructs its own application instead of using the test macro's `app` argument, use `app.scope(async || { /* test */ }).await`. Fakes are isolated per application; no real webhook credentials or network calls are needed.
