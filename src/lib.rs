mod internal;
use crate::internal::agent::Agent;
use tokio::sync::mpsc::{Receiver, channel};

pub struct AgentRuntime {
    agent: Agent,
    rx: Option<Receiver<String>>,
}

impl AgentRuntime {
    pub fn new() -> Self {
        let (tx, rx) = channel::<String>(1);
        Self {
            agent: Agent::new(tx),
            rx: Some(rx),
        }
    }

    pub async fn run(&mut self, mut rx: Receiver<String>) {
        let inner_rx = self.rx.take();
        tokio::spawn(async move {
            if let Some(mut rx) = inner_rx {
                loop {
                    while let Some(reply) = rx.recv().await {
                        println!("{}", reply);
                    }
                }
            }
        });

        loop {
            while let Some(input) = rx.recv().await {
                self.agent.task(input).await;
            }
        }
    }
}
