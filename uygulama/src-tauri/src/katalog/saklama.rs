//! Saklanan katalog kopyası (uygulama veri klasöründe `katalog.json`).
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

const DOSYA: &str = "katalog.json";

pub fn yol(veri_klasoru: &Path) -> PathBuf {
    veri_klasoru.join(DOSYA)
}

pub fn oku(veri_klasoru: &Path) -> Option<String> {
    fs::read_to_string(yol(veri_klasoru)).ok()
}

/// Geçici dosyaya yazıp yeniden adlandırır; yarım dosya kalmaz.
pub fn yaz(veri_klasoru: &Path, metin: &str) -> std::io::Result<()> {
    fs::create_dir_all(veri_klasoru)?;
    let gecici = veri_klasoru.join("katalog.json.tmp");
    fs::write(&gecici, metin)?;
    fs::rename(&gecici, yol(veri_klasoru)).inspect_err(|_| {
        let _ = fs::remove_file(&gecici);
    })
}

pub fn sil(veri_klasoru: &Path) {
    let _ = fs::remove_file(yol(veri_klasoru));
}

/// Dosyanın değiştirilme günü, "YYYY-AA-GG".
pub fn indirme_tarihi(veri_klasoru: &Path) -> Option<String> {
    let s = fs::metadata(yol(veri_klasoru)).ok()?.modified().ok()?
        .duration_since(UNIX_EPOCH).ok()?.as_secs();
    let (y, a, g) = gun_hesapla((s / 86400) as i64);
    Some(format!("{y:04}-{a:02}-{g:02}"))
}

/// 1970'ten beri gün sayısı → (yıl, ay, gün). (Howard Hinnant algoritması)
fn gun_hesapla(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let g = doy - (153 * mp + 2) / 5 + 1;
    let a = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + (a <= 2) as i64, a, g)
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn tarih_hesabi() {
        assert_eq!(gun_hesapla(0), (1970, 1, 1));
        assert_eq!(gun_hesapla(20_453), (2025, 12, 31));
    }
}
