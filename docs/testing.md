---
title: Testing
weight: 5
---

Use Laravel's native queue fake to test your code without sending messages to Slack. It round-trips jobs through serialization and supports counts, predicates and negative assertions:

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
    queue.assert_pushed_where::<SendToSlackChannelJob>(|job| {
        job.text.as_deref().is_some_and(|text| text.contains("subscriber"))
            && job.queue() == "default"
    });
}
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

(*alert).clone().sync(true).message("Some message.").await?;

http.assert_sent_count(1);
http.assert_sent(|request| {
    request.url() == "https://example.com/webhook"
        && request.data()["text"] == "Some message."
});
# Ok(()) }).await?;
# Ok(()) }
```

Install fakes inside a Laravel test application context. If a test constructs its own application instead of using the test macro's `app` argument, use `app.scope(async || { /* test */ }).await`. Fakes are isolated per application; no real webhook credentials or network calls are needed.

## Package tests

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
cargo doc --locked --no-deps --all-features
cargo package --locked
cargo publish --locked --dry-run
```

CI runs stable checks on Linux, macOS and Windows, Rust 1.99.0 checks on Linux, a security audit, and tests against the oldest supported Laravel Rust (0.1.0) and the newest available release. README and guide examples are compiled by rustdoc; self-contained delivery examples execute against Laravel HTTP fakes.
