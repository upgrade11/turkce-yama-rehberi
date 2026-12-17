//! Tek tıkla yama kurma/kaldırma. Sözleşme: KURMA_PLANI.md.
//! Zip yamalarında hiçbir dosya çalıştırılmaz; makine (.makine) yamalarında
//! adım listesi (run, installFont, setSteamLanguage, ...) çalıştırılabilir.
#![allow(dead_code)]
pub mod akis;
pub mod indir;
pub mod zip_plan;
pub mod kayit;
pub mod yedek;
pub mod kontrol;
pub mod makine;