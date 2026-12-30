<div align="center">
  <img src="assets/logo.png" width="110" alt="MovieServer Logo">
  <h1>MovieServer</h1>
  <p><strong>Tek dosyalı, güvenli, Netflix tarzı ev medya sunucusu ve masaüstü uygulaması (Rust).</strong></p>
  <p><a href="README.md">🇬🇧 English README</a> &bull; <a href="SECURITY.md">🛡️ Güvenlik Rehberi</a> &bull; <a href="https://github.com/nedimdmir/movieserver/releases/latest">⬇️ İndir</a></p>
</div>

---

MovieServer; film, dizi ve videolarınızı ev ağınızda (Wi-Fi/LAN) **Smart TV, telefon, tablet ve diğer bilgisayarlardan yalnızca tarayıcı ile** izlemenizi sağlayan, **Rust** ile yazılmış hafif ve güvenlik odaklı bir **Plex / Jellyfin alternatifi**dir.

## Tek Dosya İndirme (Kurulum Yok)

| Platform | Dosya |
|---|---|
| Windows (x64, statik CRT, CMD açmaz) | [`movieserver-windows-x86_64.exe`](https://github.com/nedimdmir/movieserver/releases/latest) |
| macOS Apple Silicon (M1–M4) | [`movieserver-macos-arm64`](https://github.com/nedimdmir/movieserver/releases/latest) / `.app.zip` |
| macOS Intel (x64) | [`movieserver-macos-x86_64`](https://github.com/nedimdmir/movieserver/releases/latest) / `.app.zip` |
| Linux (x64, GTK/WebKitGTK) | [`movieserver-linux-x86_64`](https://github.com/nedimdmir/movieserver/releases/latest) / `-desktop.tar.gz` |

## Öne Çıkan Özellikler

- **Tek Tıkla Gerçek Masaüstü Uygulaması:** Çift tıkladığınızda **CMD penceresi ve harici tarayıcı açılmaz**; gömülü logolu kendi uygulama penceresi açılır. Pencere başlığı markanızla canlı güncellenir ve pencereyi kapattığınızda sunucu ile tüm `ffmpeg` alt süreçleri tamamen kapanır.
- **İlk Açılışta Dil Seçici (TR / EN / DE / FR / ES):** Hem masaüstü uygulamada hem de bağlanan her cihazın tarayıcısında ilk açılışta dil seçimi çıkar ve tercih cihaz bazında kaydedilir.
- **Yönetim Stüdyosu (Yalnızca Ana Bilgisayarda):**
  - **Bağlantı, QR Kod & Çoklu Klasör:** Yerel IP adresini tek tıkla kopyalayın, **çevrimdışı QR kod** ile telefondan okutun ve USB dahil birden fazla medya klasörü ekleyin (5 saniyede bir otomatik değişiklik algılama).
  - **Medya, Kapak & Etiket:** Başlık, yıl, kategori, dizi adı/sezon/bölüm, etiketler, açıklama ve özel kapak görseli (JPG/PNG/WebP) yükleyin.
  - **Splash & Görünüm:** Uygulama adı, alt başlık, renkler, özel logo (tarayıcı sekme ikonu dahil), splash görseli, süre ve **Splash Animasyonu** (`Sinema Yükselişi`, `Netflix Yakınlaştırma`, `Nabız`, `Yandan Kayma`, `Animasyonsuz`).
  - **Güvenlik, PIN, Ebeveyn Kontrolü & USB Kalkanı:** Arayüzden PIN kodu belirleyip kapatın, profiller için etiket bazlı ebeveyn filtresi uygulayın; `autorun.inf`, `.exe`, `.bat`, `.ps1`, `.lnk` vb. şüpheli USB dosyalarını açmadan engelleyin.
- **Sadece Görüntüleme (İndirme Engelli):** Diğer ev cihazları salt-okunur izler. Doğrudan tarayıcı indirme denemeleri (`Sec-Fetch-Dest: document`), `Cache-Control` önbellekleme, sağ tıkla kaydetme ve WebView indirmeleri engellenir.
- **Yüksek Performans, MKV Ses/Altyazı & Smart TV Uyumu:** `256 KiB` HTTP Range (`206 Partial Content`) akışı, sıfır kopyalamalı `Arc<Library>` API yanıtları, ok tuşları (D-Pad) odak navigasyonu, opsiyonel FFmpeg/FFprobe ile **gömülü ses/altyazı seçimi** + **dönüştürmede sarma çubuğu** ve Türkçe (UTF-8 / UTF-16 / Windows-1254) temizlenmiş altyazı desteği.

## Hızlı Başlangıç

1. [Son sürümden](https://github.com/nedimdmir/movieserver/releases/latest) işletim sisteminize uygun dosyayı indirin.
2. Çift tıklayın (`movieserver.exe` / `./movieserver`). İlk açılışta dilinizi seçin.
3. Üstteki **Stüdyo** düğmesinden film klasörünüzü seçin, isterseniz kapak, etiket ve splash ayarlarınızı özelleştirin.
4. Ekranda gösterilen `http://<YEREL_IP>:8080` adresini Smart TV, telefon veya diğer bilgisayarın tarayıcısına yazın.

## Komut Satırı Seçenekleri

| Seçenek | Varsayılan | Açıklama |
|---|---|---|
| `--host <IP>` | `0.0.0.0` | Dinlenecek ağ adresi |
| `--port <PORT>` | `8080` | Sunucu portu (doluysa `8081..=8099` denenir) |
| `--media-dir <YOL>` | `./media` | Film/dizi/video klasörü |
| `--data-dir <YOL>` | `./.movieserver-data` | Ayarlar, kapaklar, WebView ve durum klasörü |
| `--pin <PIN>` | Kapalı | İsteğe bağlı ev içi giriş PIN'i (4-32 karakter) |
| `--max-transcodes <N>` | `2` | Eş zamanlı FFmpeg dönüşüm limiti |
| `--max-connections <N>` | `64` | Eş zamanlı maksimum bağlantı |
| `--rescan-secs <SN>` | `300` | Otomatik klasör tarama aralığı |
| `--allow-non-lan` | Kapalı | Yerel ağ dışı IP'lere izin ver (önerilmez) |
| `--headless` | Kapalı | Pencere açmadan arka plan / sunucu modunda çalıştır |
| `--print-firewall-rules` | — | Windows/Linux/macOS güvenlik duvarı kurallarını yazdır |
| `-V, --version` | — | Sürüm ve SHA-256 özet bilgisini yazdır |

## Docker (İzole Sunucu Modu)

```bash
docker build -t movieserver .
docker run -d --name movieserver \
  --read-only \
  --cap-drop ALL \
  --security-opt no-new-privileges \
  -p 8080:8080 \
  -v /path/to/media:/media:ro \
  -v /path/to/data:/data \
  movieserver
```

## Lisans

[MIT](LICENSE)
