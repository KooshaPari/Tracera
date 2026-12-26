//! SG-D: NATS event bus for claim/evidence publish/subscribe.
//!
//! Connects to a NATS server, subscribes to claim/evidence events, and
//! publishes mirror events when local claims/evidence are created.
//! Fires when ≥2 consumers exist (the second consumer being this bus itself
//! plus a downstream like a webhook listener or dashboard).

use async_nats::{Client, Message, Subject};
use futures::StreamExt;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrapheonEvent {
    pub kind: String,            // "intent.created" | "claim.created" | "evidence.created" | "claim.linked"
    pub id: String,
    pub text: Option<String>,
    pub url: Option<String>,
    pub metadata: serde_json::Value,
    pub ts_ms: i64,
}

#[derive(Debug, Clone)]
pub struct NatsBus {
    client: Client,
    subject_prefix: String,
}

impl NatsBus {
    pub async fn connect(url: &str, subject_prefix: &str) -> anyhow::Result<Self> {
        let client = async_nats::connect(url).await?;
        Ok(Self { client, subject_prefix: subject_prefix.to_string() })
    }

    pub fn subject(&self, kind: &str) -> Subject {
        format!("{}.{}", self.subject_prefix, kind).into()
    }

    pub async fn publish(&self, ev: &GrapheonEvent) -> anyhow::Result<()> {
        let bytes = serde_json::to_vec(ev)?;
        self.client.publish(self.subject(&ev.kind), bytes.into()).await?;
        self.client.flush().await?;
        Ok(())
    }

    /// Subscribe to all claim/evidence events. Returns a stream of decoded events.
    pub async fn subscribe_all(&self) -> anyhow::Result<tokio::sync::mpsc::Receiver<GrapheonEvent>> {
        let sub = self.client.subscribe(format!("{}.>", self.subject_prefix)).await?;
        let (tx, rx) = tokio::sync::mpsc::channel(1024);
        tokio::spawn(async move {
            let mut sub = sub;
            while let Some(msg) = sub.next().await {
                if let Ok(ev) = serde_json::from_slice::<GrapheonEvent>(&msg.data) {
                    let _ = tx.send(ev).await;
                }
            }
        });
        Ok(rx)
    }
}

pub async fn run(bus: NatsBus) -> anyhow::Result<()> {
    let mut rx = bus.subscribe_all().await?;
    while let Some(ev) = rx.recv().await {
        tracing::info!(?ev, "received Grapheon event");
    }
    Ok(())
}
