use std::fmt;

use laravel::{
    http::client,
    queue::{Queueable, job},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// Serializable delivery data. Wrap this job in your own job to customize retries and timeouts.
#[derive(Clone, Serialize, Deserialize, Queueable)]
pub struct SendToSlackChannelJob {
    /// The webhook URL, which contains a secret and is omitted from Debug output.
    pub webhook_url: String,
    /// Text to send, including empty text. When present, takes precedence over blocks.
    pub text: Option<String>,
    /// Slack Block Kit blocks.
    pub blocks: Option<Vec<Value>>,
    /// Legacy webhook channel override.
    pub channel: Option<String>,
    /// Legacy webhook username override.
    pub username: Option<String>,
    /// Legacy webhook icon URL override.
    pub icon_url: Option<String>,
    /// Legacy webhook icon emoji override.
    pub icon_emoji: Option<String>,
}

#[job(name = "spatie.slack-alerts.send", tries = 3, max_errors = 3)]
impl SendToSlackChannelJob {
    /// Send using Laravel's HTTP client; connection failures and non-2xx statuses are errors.
    pub async fn handle(self) -> laravel::Result<()> {
        client::post(&self.webhook_url)
            .json(self.payload())
            .ensure_successful()
            .await?;
        Ok(())
    }

    /// The JSON payload submitted to Slack, also available to custom delivery jobs.
    pub fn payload(&self) -> Value {
        let mut payload = match &self.text {
            Some(text) => json!({"type": "mrkdwn", "text": text}),
            None => json!({"blocks": self.blocks}),
        };
        for (key, value) in [
            ("channel", &self.channel),
            ("username", &self.username),
            ("icon_url", &self.icon_url),
            ("icon_emoji", &self.icon_emoji),
        ] {
            if let Some(value) = value.as_ref().filter(|value| !value.is_empty()) {
                payload[key] = json!(value);
            }
        }
        payload
    }
}

impl fmt::Debug for SendToSlackChannelJob {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SendToSlackChannelJob")
            .field("webhook_url", &"[redacted]")
            .field("text", &self.text)
            .field("blocks", &self.blocks)
            .field("channel", &self.channel)
            .finish_non_exhaustive()
    }
}
