# Kurulum dosyasını VirusTotal'da kontrol etme

Amaç: antivirüs programlarının kurulum dosyasını yanlışlıkla zararlı sanıp sanmadığını görmek.

1. https://www.virustotal.com adresini aç.
2. **File** (Dosya) sekmesinde **Choose file** düğmesine bas.
3. Şu dosyayı seç: `uygulama\src-tauri\target\release\bundle\nsis\Türkçe Yama Rehberi_0.1.0_x64-setup.exe`
4. **Confirm upload** de ve sonucun gelmesini bekle (yaklaşık 1 dakika).
5. Sonuç sayfasındaki sayıya bak: örneğin `2 / 70` iki programın şüphelendiği demektir.
   - **0–2** ve şüphelenenler tanınmayan küçük programlarsa genelde yanlış alarmdır; yayınlayabilirsin.
   - **3 veya daha fazla**, ya da Microsoft, Kaspersky, ESET gibi büyük programlar işaretlediyse: sonuç sayfasının bağlantısını `NOTLAR.md`'ye kaydet ve bana bildir.
6. Her yeni sürümde dosyayı yeniden yükle; sonuç sayfasının adresini sürüm notuna ekleyebilirsin.

Not: Yüklediğin dosya VirusTotal'da herkese açık görünür. Bu program gizli bir şey içermiyor, sorun değil.
