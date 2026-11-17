//! Adım 11: Steam sürüm uyarısı. Yalnızca Steam; diğer mağazalar `Desteklenmiyor`.
use crate::tipler::*;

/// Yamanın beklediği build ile oyunun build'ini karşılaştırır.
pub fn uyari(oyun: &YukluOyun, yama: &Yama) -> SurumUyarisi {
    if oyun.magaza != Magaza::Steam {
        return SurumUyarisi::Desteklenmiyor;
    }
    match (yama.steam_build_id, oyun.build_id) {
        (Some(b), Some(m)) if b == m => SurumUyarisi::Uyumlu,
        (Some(_), Some(_)) => SurumUyarisi::Farkli,
        _ => SurumUyarisi::Bilinmiyor,
    }
}
