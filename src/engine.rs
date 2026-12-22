// Interface única do motor — permite trocar Gecko ESR (trilha A)
// por Servo (trilha B) sem reescrever a casca.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EngineCommand {
    Navigate { tab_id: u64, url: String },
    Back { tab_id: u64 },
    Forward { tab_id: u64 },
    Reload { tab_id: u64 },
    CloseTab { tab_id: u64 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EngineEvent {
    TitleChanged { tab_id: u64, title: String },
    UrlChanged { tab_id: u64, url: String },
    LoadingChanged { tab_id: u64, loading: bool },
    // Pedido Web3 vindo da página: NUNCA assina direto.
    // A casca mostra confirmação visual; o cofre assina.
    Web3Request { tab_id: u64, origin: String, method: String },
}

pub trait Engine {
    fn send(&mut self, cmd: EngineCommand) -> anyhow::Result<()>;
    fn poll_events(&mut self) -> Vec<EngineEvent>;
}

/// Motor temporário da Fase 1 (substituir pela integração real).
pub struct StubEngine;
impl Engine for StubEngine {
    fn send(&mut self, _cmd: EngineCommand) -> anyhow::Result<()> { Ok(()) }
    fn poll_events(&mut self) -> Vec<EngineEvent> { Vec::new() }
}
