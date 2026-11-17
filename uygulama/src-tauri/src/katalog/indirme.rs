//! Katalog indirme. Ağ, `Indirici` arayüzüyle soyutlanır; testlerde sahtesi kullanılır.
use std::io::Read;
use std::time::Duration;

pub const ZAMAN_ASIMI_SN: u64 = 10;
pub const BOYUT_SINIRI: u64 = 5 * 1024 * 1024;

pub trait Indirici {
    /// Adresin içeriğini metin olarak döndürür; hata = internet yok, zaman aşımı, büyük dosya vb.
    fn indir(&self, url: &str) -> Result<String, String>;
}

pub struct UreqIndirici;

impl Indirici for UreqIndirici {
    fn indir(&self, url: &str) -> Result<String, String> {
        if !url.starts_with("https://") {
            return Err("yalnızca https adresi kabul edilir".into());
        }
        let ajan = ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(ZAMAN_ASIMI_SN))
            // Yönlendirme http'ye düşürmesin.
            .https_only(true)
            .build();
        let yanit = ajan.get(url).call().map_err(|e| e.to_string())?;
        let mut metin = String::new();
        yanit
            .into_reader()
            .take(BOYUT_SINIRI + 1)
            .read_to_string(&mut metin)
            .map_err(|e| e.to_string())?;
        if metin.len() as u64 > BOYUT_SINIRI {
            return Err("katalog 5 MB sınırını aşıyor".into());
        }
        Ok(metin)
    }
}
