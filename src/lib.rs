#![doc = include_str!("../README.md")]

mod config;
mod job;

pub use config::{Config, DispatchFuture, DispatchOptions, JobDispatcher};
pub use job::SendToSlackChannelJob;

use serde_json::Value;
use spatie_package_tools::Package;

/// An alert's configuration or delivery failed.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A configured webhook is not an HTTP or HTTPS URL. The secret URL is omitted.
    #[error("The webhook URL for `{0}` must be an HTTP or HTTPS URL with a host.")]
    InvalidWebhook(String),
    /// Laravel could not dispatch or execute the job.
    #[error("{0}")]
    Dispatch(laravel::Error),
}

/// A reusable alert builder resolved from the application's final configuration.
///
/// Selecting a webhook or per-message options returns an independent configured copy.
/// Sending does not mutate the builder, so it can send several messages.
#[derive(Clone)]
#[must_use]
pub struct SlackAlert {
    config: Config,
    webhook: String,
    channel: Option<String>,
    username: Option<String>,
    icon_url: Option<String>,
    icon_emoji: Option<String>,
    options: DispatchOptions,
}

impl SlackAlert {
    /// Create alerts using explicit settings, normally supplied by the service provider.
    pub fn new(config: Config) -> Self {
        let options = DispatchOptions {
            queue: config.queue.clone(),
            sync: false,
        };
        Self {
            config,
            webhook: "default".into(),
            channel: None,
            username: None,
            icon_url: None,
            icon_emoji: None,
            options,
        }
    }

    /// Choose a named webhook or a literal HTTP(S) URL.
    pub fn to(&self, webhook: impl Into<String>) -> Self {
        Self {
            webhook: webhook.into(),
            ..self.clone()
        }
    }

    /// Override the channel for a legacy incoming webhook.
    pub fn to_channel(&self, channel: impl Into<String>) -> Self {
        Self {
            channel: Some(channel.into()),
            ..self.clone()
        }
    }

    /// Override the configured queue for this builder.
    pub fn on_queue(&self, queue: impl Into<String>) -> Self {
        let mut alert = self.clone();
        alert.options.queue = queue.into();
        alert
    }

    /// Run jobs immediately instead of pushing them to the configured queue.
    pub fn sync(&self, sync: bool) -> Self {
        let mut alert = self.clone();
        alert.options.sync = sync;
        alert
    }

    /// Override the display name for a legacy incoming webhook.
    pub fn with_username(&self, username: impl Into<String>) -> Self {
        Self {
            username: Some(username.into()),
            ..self.clone()
        }
    }

    /// Override the icon URL for a legacy incoming webhook.
    pub fn with_icon_url(&self, icon_url: impl Into<String>) -> Self {
        Self {
            icon_url: Some(icon_url.into()),
            ..self.clone()
        }
    }

    /// Override the icon emoji for a legacy incoming webhook.
    pub fn with_icon_emoji(&self, icon_emoji: impl Into<String>) -> Self {
        Self {
            icon_emoji: Some(icon_emoji.into()),
            ..self.clone()
        }
    }

    /// Send text with Slack markup. Disabled alerts and missing webhooks are a no-op.
    ///
    /// Returns an error for invalid configured URLs, queue failures or synchronous HTTP failures.
    pub async fn message(&self, text: impl Into<String>) -> Result<(), Error> {
        self.send(Some(text.into()), None).await
    }

    /// Send a set of Slack Block Kit blocks, with the same error policy as [`Self::message`].
    pub async fn blocks(&self, blocks: Vec<Value>) -> Result<(), Error> {
        self.send(None, Some(blocks)).await
    }

    async fn send(&self, text: Option<String>, blocks: Option<Vec<Value>>) -> Result<(), Error> {
        if !self.config.enabled {
            return Ok(());
        }
        let Some(webhook_url) = self.config.webhook_url(&self.webhook)? else {
            return Ok(());
        };

        let job = SendToSlackChannelJob {
            webhook_url: webhook_url.to_owned(),
            text,
            blocks,
            channel: self.channel.clone(),
            username: self.username.clone(),
            icon_url: self.icon_url.clone(),
            icon_emoji: self.icon_emoji.clone(),
        };

        (self.config.job)(job, self.options.clone())
            .await
            .map_err(Error::Dispatch)?;
        Ok(())
    }
}

impl std::fmt::Debug for SlackAlert {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SlackAlert")
            .field("config", &self.config)
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

/// Register Slack settings and the injectable alert builder using Laravel package tools.
pub fn service_provider() -> Package<Config> {
    Package::<Config>::new("slack-alerts")
        .config(|config, env| {
            config.set(Config::from_env(env));
        })
        .register(|app| {
            app.singleton(async |app| {
                Ok(SlackAlert::new(app.config().section::<Config>().clone()))
            });
        })
}

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/documentation.rs"));
}
