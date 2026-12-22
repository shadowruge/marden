#[derive(Debug, Clone)]
pub struct Tab {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub loading: bool,
    /// Aba em segundo plano pode ser descarregada da memória
    /// (guardar só url/título) para cumprir a meta de leveza.
    pub suspended: bool,
}
impl Tab {
    pub fn new(id: u64) -> Self {
        Self { id, title: "Nova aba".into(), url: "about:blank".into(), loading: false, suspended: false }
    }
}
