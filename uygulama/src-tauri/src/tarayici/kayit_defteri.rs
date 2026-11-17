//! Salt okunur kayıt defteri erişimi. Testler `SahteKayitDefteri` kullanır.
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kovan {
    Hkcu,
    Hklm,
}

pub trait KayitDefteri {
    /// Metin değerini okur; anahtar/değer yoksa `None`.
    fn metin(&self, kovan: Kovan, yol: &str, ad: &str) -> Option<String>;
    /// Alt anahtar adları; anahtar yoksa `None`.
    fn alt_anahtarlar(&self, kovan: Kovan, yol: &str) -> Option<Vec<String>>;
}

/// Gerçek Windows kayıt defteri (yalnızca okuma izniyle açılır).
pub struct GercekKayitDefteri;

#[cfg(windows)]
fn anahtar(kovan: Kovan, yol: &str) -> Option<winreg::RegKey> {
    use winreg::{enums::*, RegKey};
    let kok = match kovan {
        Kovan::Hkcu => RegKey::predef(HKEY_CURRENT_USER),
        Kovan::Hklm => RegKey::predef(HKEY_LOCAL_MACHINE),
    };
    kok.open_subkey_with_flags(yol, KEY_READ).ok()
}

#[cfg(windows)]
impl KayitDefteri for GercekKayitDefteri {
    fn metin(&self, kovan: Kovan, yol: &str, ad: &str) -> Option<String> {
        anahtar(kovan, yol)?.get_value::<String, _>(ad).ok()
    }
    fn alt_anahtarlar(&self, kovan: Kovan, yol: &str) -> Option<Vec<String>> {
        Some(anahtar(kovan, yol)?.enum_keys().filter_map(|x| x.ok()).collect())
    }
}

#[cfg(not(windows))]
impl KayitDefteri for GercekKayitDefteri {
    fn metin(&self, _: Kovan, _: &str, _: &str) -> Option<String> {
        None
    }
    fn alt_anahtarlar(&self, _: Kovan, _: &str) -> Option<Vec<String>> {
        None
    }
}

/// Test için bellekte kayıt defteri.
#[derive(Default)]
pub struct SahteKayitDefteri {
    degerler: HashMap<(Kovan, String, String), String>,
    anahtarlar: HashMap<(Kovan, String), Vec<String>>,
}

#[allow(dead_code)]
impl SahteKayitDefteri {
    pub fn deger_koy(&mut self, k: Kovan, yol: &str, ad: &str, v: &str) {
        self.degerler.insert((k, yol.into(), ad.into()), v.into());
    }
    pub fn alt_koy(&mut self, k: Kovan, yol: &str, alt: &[&str]) {
        self.anahtarlar.insert((k, yol.into()), alt.iter().map(|s| s.to_string()).collect());
    }
}

impl KayitDefteri for SahteKayitDefteri {
    fn metin(&self, k: Kovan, yol: &str, ad: &str) -> Option<String> {
        self.degerler.get(&(k, yol.into(), ad.into())).cloned()
    }
    fn alt_anahtarlar(&self, k: Kovan, yol: &str) -> Option<Vec<String>> {
        self.anahtarlar.get(&(k, yol.into())).cloned()
    }
}
