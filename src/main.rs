// Marden — Fase 1: casca mínima
// Princípios: a casca NUNCA executa código de sites; motor em processo
// isolado atrás da interface Engine; rede só pelo processo de rede.
mod engine;
mod shell;
mod tab;

fn main() -> anyhow::Result<()> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Marden",
        options,
        Box::new(|_cc| Ok(Box::new(shell::Shell::new()))),
    )
    .map_err(|e| anyhow::anyhow!(e.to_string()))
}
