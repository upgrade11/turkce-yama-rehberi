use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct UygulamaHatasi {
    pub kod: String,
    /// Türkçe, kullanıcıya gösterilebilir.
    pub mesaj: String,
}

impl UygulamaHatasi {
    pub fn yeni(kod: &str, mesaj: &str) -> Self {
        Self { kod: kod.into(), mesaj: mesaj.into() }
    }
}
