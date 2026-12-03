//! Alert delivery through Laravel services, queues and HTTP fakes.

use laravel::testing::prelude::*;
use laravel::{
    container::Inject,
    foundation::ApplicationBuilder,
    http::client,
    queue::{self, Queueable, job},
};
use serde_json::json;
use spatie_slack_alerts::{Config, Error, SendToSlackChannelJob, SlackAlert, service_provider};

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_env(
            "SLACK_ALERT_WEBHOOK",
            "https://hooks.slack.com/services/default",
        )
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get(
                    "/alert",
                    async |alert: Inject<SlackAlert>| -> laravel::Result<&'static str> {
                        alert.message("New subscriber").await?;
                        Ok("sent")
                    },
                );
            });
        })
}

fn create() -> Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn host_routes_receive_the_configured_service(app: Application) {
    let queue = queue::fake();
    app.get("/alert").await.assert_ok().assert_see("sent");
    queue.assert_pushed_where::<SendToSlackChannelJob>(|job| {
        job.webhook_url == "https://hooks.slack.com/services/default"
            && job.text.as_deref() == Some("New subscriber")
            && job.queue() == "default"
    });
}

#[laravel::test]
async fn application_settings_override_environment_defaults() {
    let app = configure()
        .with_env("SLACK_ALERT_QUEUE", "environment")
        .with_config(|config, _| {
            let config = config.section_mut::<Config>();
            config.queue = "application".into();
            config
                .webhook_urls
                .insert("default".into(), "https://example.com/overridden".into());
        })
        .create();
    app.scope(async || {
        let queue = queue::fake();
        app.get("/alert").await.assert_ok();
        queue.assert_pushed_where::<SendToSlackChannelJob>(|job| {
            job.webhook_url == "https://example.com/overridden" && job.queue() == "application"
        });
    })
    .await;
}

#[laravel::test(app = create)]
async fn named_and_literal_webhooks_are_independent_of_the_default(app: Application) {
    let http = client::fake();
    let mut config = app.config().section::<Config>().clone();
    config
        .webhook_urls
        .insert("marketing".into(), "https://example.com/marketing".into());
    let alert = SlackAlert::new(config);
    alert.to("marketing").message("Named").await.unwrap();
    alert
        .to("https://example.com/direct")
        .message("Direct")
        .await
        .unwrap();
    alert.message("Default").await.unwrap();
    http.assert_sent_count(3);
    http.assert_sent(|r| r.url() == "https://example.com/marketing" && r.data()["text"] == "Named");
    http.assert_sent(|r| r.url() == "https://example.com/direct" && r.data()["text"] == "Direct");
    http.assert_sent(|r| {
        r.url() == "https://hooks.slack.com/services/default" && r.data()["text"] == "Default"
    });
}

#[laravel::test(app = create)]
async fn text_and_legacy_overrides_reach_slack(app: Application) {
    let http = client::fake();
    let alert = app.resolve::<SlackAlert>().await;
    alert
        .to_channel("alerts")
        .with_username("Notifier")
        .with_icon_url("https://example.com/icon.jpg")
        .with_icon_emoji(":heart:")
        .message("*bold* <@U123> <!here>")
        .await
        .unwrap();
    http.assert_sent(|request| request.method() == laravel::http::Method::POST && request.data() == json!({
        "type": "mrkdwn", "text": "*bold* <@U123> <!here>", "channel": "alerts",
        "username": "Notifier", "icon_url": "https://example.com/icon.jpg", "icon_emoji": ":heart:"
    }));
}

#[laravel::test(app = create)]
async fn borrowed_selectors_keep_injected_and_derived_alerts_independent(app: Application) {
    let http = client::fake();
    let queue = queue::fake().except::<SendToSlackChannelJob>();
    let alert = app.resolve::<SlackAlert>().await;
    let marketing = alert
        .to("https://example.com/marketing")
        .on_queue("marketing");
    let urgent = marketing
        .to_channel("urgent")
        .with_username("Notifier")
        .with_icon_url("https://example.com/icon.jpg")
        .with_icon_emoji(":heart:")
        .on_queue("priority")
        .sync(true);

    urgent.message("Urgent").await.unwrap();
    http.assert_sent(|request| {
        request.url() == "https://example.com/marketing"
            && request.data()
                == json!({
                    "type": "mrkdwn", "text": "Urgent", "channel": "urgent", "username": "Notifier",
                    "icon_url": "https://example.com/icon.jpg", "icon_emoji": ":heart:"
                })
    });
    queue.assert_nothing_pushed();
    drop(queue);

    let queue = queue::fake();
    urgent.sync(false).message("Queued urgent").await.unwrap();
    marketing.message("Marketing").await.unwrap();
    alert.message("Default").await.unwrap();
    queue.assert_pushed_times::<SendToSlackChannelJob>(3);
    queue.assert_pushed_where::<SendToSlackChannelJob>(|job| {
        job.text.as_deref() == Some("Queued urgent") && job.queue() == "priority"
    });
    queue.assert_pushed_where::<SendToSlackChannelJob>(|job| {
        job.text.as_deref() == Some("Marketing")
            && job.webhook_url == "https://example.com/marketing"
            && job.queue() == "marketing"
            && job.payload() == json!({"type": "mrkdwn", "text": "Marketing"})
    });
    queue.assert_pushed_where::<SendToSlackChannelJob>(|job| {
        job.text.as_deref() == Some("Default")
            && job.webhook_url == "https://hooks.slack.com/services/default"
            && job.queue() == "default"
            && job.payload() == json!({"type": "mrkdwn", "text": "Default"})
    });
}

#[laravel::test(app = create)]
async fn blocks_are_preserved_without_text_fields(app: Application) {
    let http = client::fake();
    let blocks = vec![json!({"type":"section", "text":{"type":"mrkdwn", "text":"News"}})];
    app.resolve::<SlackAlert>()
        .await
        .blocks(blocks.clone())
        .await
        .unwrap();
    http.assert_sent(|r| r.data() == json!({"blocks": blocks}));
}

#[laravel::test(app = create)]
async fn empty_and_zero_text_remain_text(app: Application) {
    let http = client::fake();
    let alert = app.resolve::<SlackAlert>().await;
    alert.message("").await.unwrap();
    alert.message("0").await.unwrap();
    http.assert_sent(|r| r.data() == json!({"type":"mrkdwn", "text":""}));
    http.assert_sent(|r| r.data() == json!({"type":"mrkdwn", "text":"0"}));
}

#[laravel::test]
async fn disabled_alerts_do_not_dispatch() {
    let app = configure()
        .with_env("SLACK_ALERT_ENABLED", "false")
        .create();
    app.scope(async || {
        let queue = queue::fake();
        app.get("/alert").await.assert_ok();
        app.resolve::<SlackAlert>()
            .await
            .blocks(vec![])
            .await
            .unwrap();
        queue.assert_nothing_pushed();
    })
    .await;
}

#[laravel::test(app = create)]
async fn missing_and_empty_webhooks_do_not_dispatch(app: Application) {
    let queue = queue::fake();
    let alert = SlackAlert::new(Config::default());
    alert.message("Missing default").await.unwrap();
    app.resolve::<SlackAlert>()
        .await
        .to("missing")
        .message("Unknown")
        .await
        .unwrap();
    let mut config = Config::default();
    config.webhook_urls.insert("default".into(), String::new());
    SlackAlert::new(config).blocks(vec![]).await.unwrap();
    queue.assert_nothing_pushed();
}

#[laravel::test(app = create)]
async fn invalid_configured_webhooks_fail_without_disclosing_the_url(_app: Application) {
    for url in [
        "not-a-url-secret",
        "ftp://example.com/secret",
        "file:///secret",
    ] {
        let mut config = Config::default();
        config.webhook_urls.insert("default".into(), url.into());
        let error = SlackAlert::new(config).message("Hello").await.unwrap_err();
        assert!(matches!(error, Error::InvalidWebhook(_)));
        assert!(!error.to_string().contains(url));
    }
}

#[laravel::test]
#[should_panic(expected = "SLACK_ALERT_ENABLED")]
fn invalid_environment_boolean_stops_startup() {
    configure()
        .with_env("SLACK_ALERT_ENABLED", "maybe")
        .create();
}

#[laravel::test(app = create)]
async fn runtime_queue_selection_overrides_the_configured_queue(app: Application) {
    let queue = queue::fake();
    app.resolve::<SlackAlert>()
        .await
        .on_queue("priority")
        .message("Urgent")
        .await
        .unwrap();
    queue.assert_pushed_where::<SendToSlackChannelJob>(|job| job.queue() == "priority");
}

#[laravel::test(app = create)]
async fn synchronous_dispatch_executes_instead_of_queueing(app: Application) {
    let http = client::fake();
    let queue = queue::fake().except::<SendToSlackChannelJob>();
    app.resolve::<SlackAlert>()
        .await
        .sync(true)
        .message("Immediate")
        .await
        .unwrap();
    http.assert_sent(|r| r.data()["text"] == "Immediate");
    queue.assert_nothing_pushed();
}

#[laravel::test(app = create)]
async fn sync_false_uses_the_queue_again(app: Application) {
    let queue = queue::fake();
    app.resolve::<SlackAlert>()
        .await
        .sync(true)
        .sync(false)
        .message("Queued")
        .await
        .unwrap();
    queue.assert_pushed::<SendToSlackChannelJob>();
}

#[laravel::test(app = create)]
async fn http_errors_and_connection_failures_reach_the_caller(app: Application) {
    let alert = app.resolve::<SlackAlert>().await.sync(true);
    for status in [400, 429, 500] {
        let http = client::fake().with("*", client::response().status(status));
        assert!(alert.message("Fail").await.is_err());
        http.assert_sent_count(1);
    }
    let http = client::fake().with("*", client::failed_connection());
    assert!(alert.blocks(vec![]).await.is_err());
    http.assert_sent_count(1);
}

#[derive(Clone, Debug, Queueable)]
struct CustomJob {
    alert: SendToSlackChannelJob,
}

#[job(tries = 5, timeout = 10.seconds())]
impl CustomJob {
    async fn handle(mut self) -> laravel::Result<()> {
        self.alert.username = Some("Custom delivery".into());
        self.alert.handle().await
    }
}

#[laravel::test]
async fn custom_jobs_receive_all_payload_and_dispatch_options() {
    let app = configure()
        .with_config(|config, _| {
            config.section_mut::<Config>().job =
                |alert, options| Box::pin(options.dispatch(CustomJob { alert }));
        })
        .create();
    app.scope(async || {
        let queue = queue::fake();
        let alert = app.resolve::<SlackAlert>().await.on_queue("custom");
        alert.message("Replacement").await.unwrap();
        queue.assert_pushed_where::<CustomJob>(|job| {
            job.queue() == "custom" && job.alert.text.as_deref() == Some("Replacement")
        });
        queue.assert_not_pushed::<SendToSlackChannelJob>();
        drop(queue);
        let http = client::fake();
        alert.sync(true).blocks(vec![]).await.unwrap();
        http.assert_sent(|r| {
            r.data()["username"] == "Custom delivery" && r.data()["blocks"] == json!([])
        });
    })
    .await;
}

#[laravel::test]
async fn applications_can_replace_the_service() {
    let app = configure()
        .with_services(|services| {
            services.instance(SlackAlert::new(Config {
                enabled: false,
                ..Config::default()
            }));
        })
        .create();
    app.scope(async || {
        let queue = queue::fake();
        app.get("/alert").await.assert_ok();
        queue.assert_nothing_pushed();
    })
    .await;
}

#[laravel::test(app = create)]
async fn test_time_service_swaps_reach_host_routes(app: Application) {
    let queue = queue::fake();
    app.swap(SlackAlert::new(Config {
        enabled: false,
        ..Config::default()
    }));
    app.get("/alert").await.assert_ok();
    queue.assert_nothing_pushed();
}

#[laravel::test(app = create)]
async fn webhook_secrets_are_redacted_from_debug(app: Application) {
    let queue = queue::fake();
    let alert = app
        .resolve::<SlackAlert>()
        .await
        .to("https://example.com/secret-token");
    assert!(!format!("{alert:?}").contains("secret-token"));
    assert!(!format!("{:?}", app.config().section::<Config>()).contains("/services/default"));
    alert.message("Hello").await.unwrap();
    let jobs = queue.pushed::<SendToSlackChannelJob>();
    assert!(!format!("{:?}", *jobs[0]).contains("secret-token"));
}
