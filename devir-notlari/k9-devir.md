# K9 hazırlığı - devir notu (2026-11-28)
Commit'ler (yerel, push yok): 0fe63a6 (.asi/.js/.jar açık izin; .sys/.drv/.ocx/.msp/.wsh hep yasak), 0b0a7eb (debug-only yerel zip: `deneme.rs`, `TURKCE_YAMA_DENEME`, `araclar/deneme_hazirla.py`).
cargo test 165 (1 ignored), npm test 26. Release exe'de `TURKCE_YAMA_DENEME`/`yerel-deneme` dizgesi yok. Debug uygulamada RDR2 kartında "Kur · 6 MB" göründü (basılmadı).

Bekleyen: gerçek deneme kullanıcıda (K9'un kendisi).

Bulgular:
- Oyun: E:\SteamLibrary\steamapps\common\Red Dead Redemption 2 (build 13773296). Kurulu eski yama var: .asi (6,3 MB, 7 Ağu), .font, .cache; yeni .asi 9,8 MB.
- Oradaki dinput8.dll (131 KB, 13 Eki, ScriptHook yükleyicisi) yamanınkinden farklı; klasörde çok sayıda .asi modu var. Kurulum onu değiştirir (yedekli).
- Claude masaüstü MSIX paketli: oturumdan %APPDATA%'ya yazılanlar paket klasörüne yönlenebilir. Gerçek kurulum kullanıcının kendi PowerShell penceresinden yapılmalı (yedek gerçek AppData'da dursun).
