use crate::engine::{Engine, EngineCommand, StubEngine};
use crate::tab::Tab;

pub struct Shell {
    tabs: Vec<Tab>,
    active: usize,
    next_id: u64,
    address_bar: String,
    engine: StubEngine,
    /// Modo Tor (Fase 2): circuito isolado por site, DNS no Tor.
    tor_mode: bool,
}

impl Shell {
    pub fn new() -> Self {
        Self { tabs: vec![Tab::new(1)], active: 0, next_id: 2,
               address_bar: String::new(), engine: StubEngine, tor_mode: false }
    }
    fn new_tab(&mut self) {
        let id = self.next_id; self.next_id += 1;
        self.tabs.push(Tab::new(id));
        self.active = self.tabs.len() - 1;
    }
    fn navigate(&mut self) {
        let url = normalize_url(&self.address_bar);
        let tab = &mut self.tabs[self.active];
        tab.url = url.clone(); tab.loading = true; tab.suspended = false;
        let _ = self.engine.send(EngineCommand::Navigate { tab_id: tab.id, url });
    }
}

/// HTTPS-only por padrão (regra da documentação, seção 4.1).
fn normalize_url(input: &str) -> String {
    let s = input.trim();
    if s.starts_with("https://") || s.starts_with("about:") || s.ends_with(".onion") {
        if s.ends_with(".onion") && !s.contains("://") { return format!("http://{s}"); }
        return s.to_string();
    }
    if s.starts_with("http://") { return s.replacen("http://", "https://", 1); }
    if s.contains('.') && !s.contains(' ') { return format!("https://{s}"); }
    format!("https://duckduckgo.com/?q={}", s.replace(' ', "+"))
}

impl eframe::App for Shell {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("tabs").show(ctx, |ui| {
            ui.horizontal(|ui| {
                for (i, tab) in self.tabs.iter().enumerate() {
                    if ui.selectable_label(i == self.active, &tab.title).clicked() { self.active = i; }
                }
                if ui.button("+").clicked() { self.new_tab(); }
                ui.separator();
                ui.checkbox(&mut self.tor_mode, "Tor");
            });
            ui.horizontal(|ui| {
                if ui.button("←").clicked() { let id = self.tabs[self.active].id; let _ = self.engine.send(EngineCommand::Back { tab_id: id }); }
                if ui.button("→").clicked() { let id = self.tabs[self.active].id; let _ = self.engine.send(EngineCommand::Forward { tab_id: id }); }
                if ui.button("↻").clicked() { let id = self.tabs[self.active].id; let _ = self.engine.send(EngineCommand::Reload { tab_id: id }); }
                let resp = ui.add(egui::TextEdit::singleline(&mut self.address_bar).desired_width(f32::INFINITY));
                if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) { self.navigate(); }
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let tab = &self.tabs[self.active];
            ui.heading("Marden — Fase 1 (casca mínima)");
            ui.label(format!("Aba: {} — {}", tab.title, tab.url));
            ui.label(if self.tor_mode { "Modo Tor: ligado (Fase 2)" } else { "Modo Tor: desligado" });
            ui.label("Motor ainda é stub: próximo passo é embutir Gecko ESR ou Servo atrás da interface Engine.");
        });
    }
}
