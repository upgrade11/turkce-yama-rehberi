//! Steam: kayıt defteri → libraryfolders.vdf → appmanifest_*.acf (appid, name, installdir, buildid).
use super::kayit_defteri::{KayitDefteri, Kovan};
use super::{vdf, MagazaSonucu};
use crate::tipler::*;
use std::path::{Path, PathBuf};

pub fn konum_bul(kd: &dyn KayitDefteri) -> Option<PathBuf> {
    let adaylar = [
        kd.metin(Kovan::Hkcu, r"Software\Valve\Steam", "SteamPath"),
        kd.metin(Kovan::Hklm, r"SOFTWARE\WOW6432Node\Valve\Steam", "InstallPath"),
    ];
    adaylar
        .into_iter()
        .flatten()
        .map(|s| PathBuf::from(s.replace('/', "\\")))
        .find(|p| p.is_dir())
}

/// `kok`: Steam kurulum klasörü.
pub fn tara(kok: &Path) -> MagazaSonucu {
    if !kok.is_dir() {
        return MagazaSonucu::yuklu_degil(Magaza::Steam);
    }
    let mut uyarilar = vec![];
    let mut atlanan = 0u32;
    let mut kutuphaneler = vec![kok.to_path_buf()];

    let lf = kok.join("steamapps").join("libraryfolders.vdf");
    match std::fs::read_to_string(&lf) {
        Ok(m) => match vdf::oku(&m) {
            Ok(v) => {
                for p in kutuphane_yollari(&v) {
                    if !kutuphaneler.iter().any(|x| ayni_yol(x, &p)) {
                        kutuphaneler.push(p);
                    }
                }
            }
            Err(e) => {
                atlanan += 1;
                uyarilar.push(format!("Steam libraryfolders.vdf okunamadı ({e}); yalnızca ana kütüphane taranıyor."));
            }
        },
        Err(e) if lf.exists() => {
            atlanan += 1;
            uyarilar.push(format!("Steam libraryfolders.vdf açılamadı: {e}"));
        }
        Err(_) => {}
    }

    let mut oyunlar: Vec<YukluOyun> = vec![];
    let mut okunan_kutuphane = 0;
    for kut in &kutuphaneler {
        let apps = kut.join("steamapps");
        let girdiler = match std::fs::read_dir(&apps) {
            Ok(g) => g,
            Err(e) => {
                uyarilar.push(format!("Steam kütüphanesi okunamadı ({}): {e}", apps.display()));
                continue;
            }
        };
        okunan_kutuphane += 1;
        for g in girdiler.flatten() {
            let ad = g.file_name().to_string_lossy().to_string();
            let kucuk = ad.to_ascii_lowercase();
            if !(kucuk.starts_with("appmanifest_") && kucuk.ends_with(".acf")) {
                continue;
            }
            match manifest_oku(&g.path(), &apps) {
                Ok(o) => {
                    if o.steam_appid == Some(228980) {
                        continue; // Steamworks Common Redistributables: oyun degil
                    }
                    if !oyunlar.iter().any(|x| x.steam_appid == o.steam_appid) {
                        oyunlar.push(o);
                    }
                }
                Err(e) => {
                    atlanan += 1;
                    uyarilar.push(format!("Steam manifesti atlandı ({ad}): {e}"));
                }
            }
        }
    }
    if okunan_kutuphane == 0 {
        let mut s = MagazaSonucu::okunamadi(Magaza::Steam, "Steam kütüphane klasörleri okunamadı.".into());
        s.uyarilar.extend(uyarilar);
        return s;
    }
    oyunlar.sort_by(|a, b| a.ad.to_lowercase().cmp(&b.ad.to_lowercase()));
    MagazaSonucu::bulundu(Magaza::Steam, oyunlar, atlanan, uyarilar)
}

fn ayni_yol(a: &Path, b: &Path) -> bool {
    a.to_string_lossy().eq_ignore_ascii_case(&b.to_string_lossy())
}

/// Yeni biçim: "libraryfolders" { "0" { "path" "..." } }; eski biçim: "1" "D:\\Yol".
fn kutuphane_yollari(v: &vdf::Vdf) -> Vec<PathBuf> {
    let Some(kok) = v.al("libraryfolders") else { return vec![] };
    let mut yollar = vec![];
    for (anahtar, deger) in kok.cocuklar() {
        if !anahtar.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        match deger {
            vdf::Vdf::Sozluk(_) => {
                if let Some(p) = deger.metin("path") {
                    yollar.push(PathBuf::from(p));
                }
            }
            vdf::Vdf::Deger(p) => yollar.push(PathBuf::from(p)),
        }
    }
    yollar
}

fn manifest_oku(dosya: &Path, steamapps: &Path) -> Result<YukluOyun, String> {
    let m = std::fs::read_to_string(dosya).map_err(|e| e.to_string())?;
    let v = vdf::oku(&m)?;
    let durum = v.al("AppState").ok_or("AppState yok")?;
    let appid: u32 = durum.metin("appid").and_then(|s| s.trim().parse().ok()).ok_or("appid yok/geçersiz")?;
    let ad = durum.metin("name").filter(|s| !s.trim().is_empty()).ok_or("name yok")?;
    let installdir = durum.metin("installdir").filter(|s| !s.trim().is_empty()).ok_or("installdir yok")?;
    // Gecersiz/bos buildid oyunu dusurmez; surum bilinmiyor sayilir.
    let build_id = durum.metin("buildid").and_then(|s| s.trim().parse::<u64>().ok()).filter(|&b| b > 0);
    Ok(YukluOyun {
        kimlik: format!("steam:{appid}"),
        magaza: Magaza::Steam,
        ad: ad.to_string(),
        klasor: steamapps.join("common").join(installdir).to_string_lossy().to_string(),
        steam_appid: Some(appid),
        build_id,
        epic_id: None,
        gog_id: None,
        exe_adlari: vec![],
    })
}

#[cfg(test)]
mod testler {
    use super::super::kayit_defteri::SahteKayitDefteri;
    use super::super::test_yardim::*;
    use super::*;

    fn acf(appid: u32, ad: &str, dir: &str, build: &str) -> String {
        format!(
            "\"AppState\"\n{{\n\t\"appid\"\t\t\"{appid}\"\n\t\"name\"\t\t\"{ad}\"\n\t\"installdir\"\t\t\"{dir}\"\n\t\"buildid\"\t\t\"{build}\"\n\t\"StateFlags\"\t\t\"4\"\n}}\n"
        )
    }

    #[test]
    fn iki_kutuphane_bozuk_ve_eksik_manifest() {
        let kok = gecici("steam_kok");
        let ikinci = gecici("steam_lib2");
        let lf = format!(
            "\"libraryfolders\"\n{{\n\t\"0\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t}}\n\t\"1\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t}}\n}}\n",
            kok.to_string_lossy().replace('\\', "\\\\"),
            ikinci.to_string_lossy().replace('\\', "\\\\")
        );
        yaz(&kok.join("steamapps/libraryfolders.vdf"), &lf);
        yaz(&kok.join("steamapps/appmanifest_570.acf"), &acf(570, "Dota 2", "dota 2 beta", "12345678"));
        yaz(&kok.join("steamapps/appmanifest_228980.acf"), &acf(228980, "Steamworks Common Redistributables", "Steamworks Shared", "1"));
        yaz(&ikinci.join("steamapps/appmanifest_1245620.acf"), &acf(1245620, "ELDEN RING", "ELDEN RING", "9876543210"));
        yaz(&ikinci.join("steamapps/appmanifest_1.acf"), "\"AppState\" { bozuk");
        yaz(&ikinci.join("steamapps/appmanifest_2.acf"), "\"AppState\"\n{\n\"appid\" \"2\"\n}\n"); // name yok
        yaz(&ikinci.join("steamapps/appmanifest_3.acf"), &acf(3, "Buildsiz", "B", "")); // buildid bos: oyun kalir

        let s = tara(&kok);
        assert!(matches!(s.durum.durum, MagazaDurumuKodu::Bulundu));
        assert_eq!(s.durum.atlanan_dosya, 2);
        assert_eq!(s.oyunlar.len(), 3);
        let dota = s.oyunlar.iter().find(|o| o.steam_appid == Some(570)).unwrap();
        assert_eq!(dota.kimlik, "steam:570");
        assert_eq!(dota.build_id, Some(12345678));
        assert!(dota.klasor.ends_with("dota 2 beta"));
        let er = s.oyunlar.iter().find(|o| o.steam_appid == Some(1245620)).unwrap();
        assert_eq!(er.build_id, Some(9876543210));
        assert_eq!(s.oyunlar.iter().find(|o| o.steam_appid == Some(3)).unwrap().build_id, None);
        assert!(s.uyarilar.len() >= 2);
    }

    #[test]
    fn eski_biciml_libraryfolders() {
        let v = vdf::oku("\"LibraryFolders\"\n{\n\"TimeNextStatsReport\" \"1\"\n\"1\" \"D:\\\\SteamLibrary\"\n}").unwrap();
        // eski dosyada kok adi buyuk harfle baslar; al() duyarsiz
        assert_eq!(kutuphane_yollari(&v), vec![PathBuf::from("D:\\SteamLibrary")]);
    }

    #[test]
    fn bozuk_libraryfolders_ana_kutuphane_taranir() {
        let kok = gecici("steam_bozuk_lf");
        yaz(&kok.join("steamapps/libraryfolders.vdf"), "\"libraryfolders\" {{{");
        yaz(&kok.join("steamapps/appmanifest_10.acf"), &acf(10, "Counter-Strike", "Half-Life", "5"));
        let s = tara(&kok);
        assert_eq!(s.oyunlar.len(), 1);
        assert_eq!(s.durum.atlanan_dosya, 1);
    }

    #[test]
    fn steam_yok_ve_kayit_defteri() {
        assert!(matches!(tara(Path::new("Z:\\yok_steam")).durum.durum, MagazaDurumuKodu::YukluDegil));
        assert!(konum_bul(&SahteKayitDefteri::default()).is_none());
        let kok = gecici("steam_kd");
        let mut kd = SahteKayitDefteri::default();
        kd.deger_koy(Kovan::Hkcu, r"Software\Valve\Steam", "SteamPath", &kok.to_string_lossy().replace('\\', "/"));
        assert!(konum_bul(&kd).is_some());
        // HKCU yoksa HKLM'ye dus
        let mut kd2 = SahteKayitDefteri::default();
        kd2.deger_koy(Kovan::Hklm, r"SOFTWARE\WOW6432Node\Valve\Steam", "InstallPath", &kok.to_string_lossy());
        assert!(konum_bul(&kd2).is_some());
    }

    #[test]
    fn kok_var_steamapps_yok_okunamadi() {
        let kok = gecici("steam_bos");
        assert!(matches!(tara(&kok).durum.durum, MagazaDurumuKodu::Okunamadi));
    }
}
