//! Valve'ın metin biçimi (VDF/ACF) için küçük okuyucu.

#[derive(Debug, Clone, PartialEq)]
pub enum Vdf {
    Deger(String),
    Sozluk(Vec<(String, Vdf)>),
}

impl Vdf {
    /// Anahtar adı büyük/küçük harfe duyarsız aranır.
    pub fn al(&self, anahtar: &str) -> Option<&Vdf> {
        match self {
            Vdf::Sozluk(v) => v.iter().find(|(k, _)| k.eq_ignore_ascii_case(anahtar)).map(|(_, x)| x),
            _ => None,
        }
    }
    pub fn metin(&self, anahtar: &str) -> Option<&str> {
        match self.al(anahtar)? {
            Vdf::Deger(s) => Some(s),
            _ => None,
        }
    }
    pub fn cocuklar(&self) -> &[(String, Vdf)] {
        match self {
            Vdf::Sozluk(v) => v,
            _ => &[],
        }
    }
}

#[derive(Debug, PartialEq)]
enum Jeton {
    Metin(String),
    Ac,
    Kapat,
}

fn jetonla(girdi: &str) -> Result<Vec<Jeton>, String> {
    let c: Vec<char> = girdi.chars().collect();
    let mut i = 0;
    let mut cikti = vec![];
    while i < c.len() {
        match c[i] {
            ' ' | '\t' | '\r' | '\n' | '\u{feff}' => i += 1,
            '/' if c.get(i + 1) == Some(&'/') => {
                while i < c.len() && c[i] != '\n' {
                    i += 1;
                }
            }
            '{' => {
                cikti.push(Jeton::Ac);
                i += 1;
            }
            '}' => {
                cikti.push(Jeton::Kapat);
                i += 1;
            }
            '"' => {
                i += 1;
                let mut s = String::new();
                loop {
                    match c.get(i) {
                        None => return Err("kapanmamış tırnak".into()),
                        Some('"') => {
                            i += 1;
                            break;
                        }
                        Some('\\') => {
                            match c.get(i + 1) {
                                Some('n') => s.push('\n'),
                                Some('t') => s.push('\t'),
                                Some(&x) => s.push(x), // \\ ve \" dahil
                                None => return Err("yarım kaçış".into()),
                            }
                            i += 2;
                        }
                        Some(&x) => {
                            s.push(x);
                            i += 1;
                        }
                    }
                }
                cikti.push(Jeton::Metin(s));
            }
            x => return Err(format!("beklenmeyen karakter: {x}")),
        }
    }
    Ok(cikti)
}

/// Bozuk/kötü niyetli dosyada yığın taşmasın diye iç içe küme sınırı (gerçek dosyalar 3-4 seviye).
const EN_DERIN: u32 = 32;

fn blok(j: &[Jeton], i: &mut usize, derinlik: u32) -> Result<Vdf, String> {
    if derinlik > EN_DERIN {
        return Err("çok derin iç içe küme".into());
    }
    let ic = derinlik > 0;
    let mut liste = vec![];
    loop {
        match j.get(*i) {
            None => {
                return if ic { Err("kapanmamış küme".into()) } else { Ok(Vdf::Sozluk(liste)) };
            }
            Some(Jeton::Kapat) => {
                if !ic {
                    return Err("fazladan }".into());
                }
                *i += 1;
                return Ok(Vdf::Sozluk(liste));
            }
            Some(Jeton::Metin(k)) => {
                let k = k.clone();
                *i += 1;
                match j.get(*i) {
                    Some(Jeton::Metin(v)) => {
                        liste.push((k, Vdf::Deger(v.clone())));
                        *i += 1;
                    }
                    Some(Jeton::Ac) => {
                        *i += 1;
                        let alt = blok(j, i, derinlik + 1)?;
                        liste.push((k, alt));
                    }
                    _ => return Err(format!("'{k}' için değer yok")),
                }
            }
            Some(Jeton::Ac) => return Err("beklenmeyen {".into()),
        }
    }
}

pub fn oku(girdi: &str) -> Result<Vdf, String> {
    let j = jetonla(girdi)?;
    let mut i = 0;
    blok(&j, &mut i, 0)
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn ic_ice_ve_kacis() {
        let v = oku("\"a\"\n{\n // yorum\n \"yol\" \"C:\\\\Oyun\\\\X\"\n \"b\" { \"c\" \"1\" }\n}").unwrap();
        let a = v.al("a").unwrap();
        assert_eq!(a.metin("yol"), Some("C:\\Oyun\\X"));
        assert_eq!(a.al("b").unwrap().metin("c"), Some("1"));
    }

    #[test]
    fn bozuk_girdi_hata_verir() {
        assert!(oku("\"a\" {").is_err());
        assert!(oku("\"a\" \"b").is_err());
        assert!(oku("}").is_err());
        assert!(oku("\"a\"").is_err());
    }

    #[test]
    fn cok_derin_kume_cokertmez() {
        let derin = "\"a\" {".repeat(100_000);
        assert!(oku(&derin).is_err());
        let makul = format!("{}{}", "\"a\" {".repeat(5), "}".repeat(5));
        assert!(oku(&makul).is_ok());
    }
}
