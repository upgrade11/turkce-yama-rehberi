# Türkçe Yama Kataloğu

Programın her açılışta indirdiği tek dosya: `katalog.json` (oyunlar, ekipler, yamalar). Kurallar: `katalog.schema.json`, notlar: `SEMA_NOTLARI.md`.

## Kayıt ekleme
1. `katalog.json` dosyasını düzenle (oyun → ekip → yama sırasıyla; yama kimliği `oyun_id--ekip_id`).
2. Yerelde dene: `pip install jsonschema`, sonra `python denetle.py katalog.json`
3. Kaydedince GitHub denetimi otomatik çalışır; hata varsa kırmızı olur.

## Dosyalar
- `denetle.py` — şema + kayıtlar arası kurallar (tekrar, olmayan id, ekip-oyun tek yama, tarih...).
- `linkkontrol.py` — tüm linkleri dener (ayda bir otomatik; kırık varsa Issue açılır).
- `katalog.ornek.json` — uydurma deneme verisi (`python denetle.py katalog.ornek.json --ornek-izin`). Gerçek katalogda `"ornek": true` olamaz.
- `tests/test_denetle.py` — bilerek bozulmuş örneklerle denetim testi.
- Depo kökü bu klasörün içeriği olmalı; `.github/` klasörü de kökte durur.

Yayında `.github/workflows/` klasörüne geri taşınacak (taslaklar: `ci-taslak/`).

- `steam_dil.py` — Steam'de resmî Türkçe var mı bakar: `python steam_dil.py katalog.json` (varsa çıkış kodu 1), tek oyun: `--appid ID`. Önbellek: `.steam_dil_onbellek.json`.
- `python denetle.py katalog.json --steam-dil` — normal denetime Steam kontrolünü de ekler (internet ister; varsayılan denetim internetsizdir).
