//! Conexión con DeepSeek vía rig: configuración del agente y streaming de
//! respuestas traducido a eventos que la TUI puede aplicar sin conocer rig.

use futures::StreamExt;
use rig::agent::MultiTurnStreamItem;
use rig::providers::deepseek;
use rig::streaming::{Item, StreamEvent};
use rig::{Agent, AgentBuilder};
use tokio::sync::mpsc::UnboundedSender;

/// Eventos del stream de rig que la UI consume en su loop.
#[derive(Debug)]
pub enum AgentEvent {
    /// Fragmento de texto del assistant.
    Text(String),
    /// El stream terminó normalmente.
    Done,
    /// El stream falló; el mensaje es para mostrar en la conversación.
    Error(String),
}

/// Construye el agente usando `DEEPSEEK_API_KEY` del entorno.
pub fn build_agent() -> Result<Agent, String> {
    let client = deepseek::from_env().map_err(|e| format!("DeepSeek: {e}"))?;
    Ok(AgentBuilder::new(client.completion(deepseek::DEEPSEEK_V4_FLASH))
        .preamble("You are Agent27, a code assistant.")
        .build())
}

/// Manda un prompt al agente y reenvía su stream como eventos de UI. Termina
/// siempre con `Done` o `Error` (salvo que la UI ya no escuche).
pub async fn stream_prompt(agent: Agent, prompt: String, tx: UnboundedSender<AgentEvent>) {
    let mut stream = agent.prompt(prompt.as_str()).stream();
    let mut failed = false;

    while let Some(item) = stream.next().await {
        match item {
            Ok(MultiTurnStreamItem::StreamAssistantItem(Item::Event(StreamEvent::Text {
                text,
                ..
            }))) => {
                if tx.send(AgentEvent::Text(text)).is_err() {
                    return;
                }
            }
            Ok(MultiTurnStreamItem::FinalResponse(_)) => {}
            Ok(_) => {}
            Err(err) => {
                let _ = tx.send(AgentEvent::Error(err.to_string()));
                failed = true;
                break;
            }
        }
    }

    if !failed {
        let _ = tx.send(AgentEvent::Done);
    }
}
