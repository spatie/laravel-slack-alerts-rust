use std::{collections::BTreeMap, fmt, future::Future, pin::Pin};

use laravel::{
    config::Env,
    queue::{self, Job},
};
use url::Url;

use crate::{Error, SendToSlackChannelJob};

/// An asynchronous dispatch operation, including any custom job's failure.
pub type DispatchFuture = Pin<Box<dyn Future<Output = laravel::Result<()>> + Send>>;

/// Replace this callback to construct and dispatch an application-owned Laravel job.
pub type JobDispatcher = fn(SendToSlackChannelJob, DispatchOptions) -> DispatchFuture;

/// Dispatch settings passed to the configured job factory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DispatchOptions {
    /// Queue selected by the alert builder or package configuration.
    pub queue: String,
    /// Whether the job must run immediately.
    pub sync: bool,
}

impl DispatchOptions {
    /// Dispatch any Laravel job while respecting the alert's queue and sync selection.
    pub async fn dispatch<J: Job>(self, job: J) -> laravel::Result<()> {
        if self.sync {
            queue::dispatch_sync(job).await
        } else {
            queue::dispatch(job).on_queue(self.queue).await.map(|_| ())
        }
    }
}

/// Settings that applications may override in `with_config`.
#[derive(Clone)]
pub struct Config {
    /// Whether alerts are enabled. Defaults to `SLACK_ALERT_ENABLED` or true.
    pub enabled: bool,
    /// Named webhook URLs. The default comes from `SLACK_ALERT_WEBHOOK`.
    pub webhook_urls: BTreeMap<String, String>,
    /// Default queue, from `SLACK_ALERT_QUEUE` or `default`.
    pub queue: String,
    /// Constructs and dispatches the delivery job. Replace it to customize retries or behavior.
    pub job: JobDispatcher,
}

impl Config {
    /// Read package settings through Laravel's environment, validating typed values at boot.
    pub fn from_env(env: &Env) -> Self {
        Self {
            enabled: env.get("SLACK_ALERT_ENABLED").unwrap_or(true),
            webhook_urls: BTreeMap::from([(
                "default".into(),
                env.get("SLACK_ALERT_WEBHOOK").unwrap_or_default(),
            )]),
            queue: env
                .get("SLACK_ALERT_QUEUE")
                .unwrap_or_else(|| "default".into()),
            ..Self::default()
        }
    }

    /// Resolve a named or literal HTTP(S) webhook. Missing and empty settings disable delivery.
    ///
    /// Invalid configured URLs return an error without including the secret URL.
    pub fn webhook_url<'a>(&'a self, name: &'a str) -> Result<Option<&'a str>, Error> {
        if valid_webhook(name) {
            return Ok(Some(name));
        }
        let Some(url) = self.webhook_urls.get(name).filter(|url| !url.is_empty()) else {
            return Ok(None);
        };
        if !valid_webhook(url) {
            return Err(Error::InvalidWebhook(name.to_owned()));
        }
        Ok(Some(url))
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: true,
            webhook_urls: BTreeMap::new(),
            queue: "default".into(),
            job: |job, options| Box::pin(options.dispatch(job)),
        }
    }
}

impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Config")
            .field("enabled", &self.enabled)
            .field(
                "webhook_urls",
                &self.webhook_urls.keys().collect::<Vec<_>>(),
            )
            .field("queue", &self.queue)
            .finish_non_exhaustive()
    }
}

fn valid_webhook(value: &str) -> bool {
    Url::parse(value)
        .is_ok_and(|url| matches!(url.scheme(), "http" | "https") && url.host_str().is_some())
}
