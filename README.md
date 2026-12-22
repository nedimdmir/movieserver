# MovieServer

Ev ağında çalışan, **tek dosyalı (single binary)**, **Rust** ile yazılmış, **Netflix tarzı** ve **güvenlik odaklı** ev medya sunucusu. Windows, Linux ve macOS'ta ek kurulum olmadan çalışır; TV, telefon, tablet ve diğer bilgisayarlardan yalnızca tarayıcı ile yerel IP üzerinden erişilir.

## Öne Çıkan Özellikler

- **Tek Tıkla Gerçek Masaüstü Uygulaması:** `movieserver.exe` (veya Linux/macOS binary) dosyasına çift tıklayın; **CMD penceresi ve harici tarayıcı açılmaz**, özel logolu kendi uygulama penceresi doğrudan açılır. Sunucu/NAS için `--headless` modu da desteklenir.
- **Yönetim Stüdyosu (Yalnızca Ana Bilgisayarda):**
  - **Bağlantı & Klasör:** TV/telefon için yerel IP adresini tek tıkla kopyalayın, görsel klasör seçici ile film klasörünüzü seçin.
  - **Medya, Kapak & Etiket Düzenleyici:** Her film/dizi/video için başlık, yıl, kategori, etiket, açıklama ve özel kapak görseli (JPG/PNG/WebP) yükleyin.
  - **Splash & Görünüm Özelleştirme:** Uygulama adı, alt başlık, vurgu/arka plan rengi, açılış (splash) ekranı süresi, özel splash görseli ve logo yükleyin.
- **Netflix Tarzı & Smart TV Uyumlu Arayüz:** Ana sayfa vitrini, etiket filtreleri, kategoriler, anlık arama ve TV kumandası (ok tuşları) odak navigasyonu.
- **Aynı Anda Birden Fazla Cihaz:** HTTP Range (`206 Partial Content`) desteğiyle hızlı ileri/geri sarma ve paralel yayın.
- **Opsiyonel FFmpeg Desteği:** Sistemde `ffmpeg` kuruluysa MKV/AVI/MOV/TS dosyalarını otomatik transmux/transcode eder ve eksik kapak resimlerini üretir.
- **Türkçe Altyazı Desteği:** `.srt` ve `.vtt` dosyalarını otomatik algılar, Windows-1254 (Türkçe ANSI) ve UTF-8 kodlamalarını destekler, `<script>` gibi zararlı etiketleri temizler.
- **Çoklu Profil & İzlemeye Devam Et:** Evdeki her cihaz/kişi için ayrı profil ve kaldığı yerden devam etme.
- **Derinlemesine Savunma (Güvenlik):** Yalnızca LAN IP kabulü, ağ cihazları için salt-okunur sunum, `/api/admin/*` uç noktalarının yalnızca `localhost` üzerinden çalışması, uzantı + sihirli bayt doğrulaması (sahte EXE/HTML/SVG reddedilir), sıkı CSP, symlink/path traversal engeli, opsiyonel ev içi PIN ve SHA-256 doğrulama.

Ağ/bilgisayar izolasyonu ve virüs korumasının sınırları hakkında **mutlaka** [SECURITY.md](SECURITY.md) dosyasını okuyun.

## Hızlı Başlangıç (Tek Tıkla)

1. Release sayfasından işletim sisteminize uygun tek dosyayı indirin (veya kaynak koddan derleyin).
2. Dosyaya **çift tıklayın** (`movieserver.exe` / `./movieserver`). CMD veya harici tarayıcı açılmadan **MovieServer uygulama penceresi** doğrudan açılır.
3. Üstteki **Stüdyo** düğmesinden:
   - **Bağlantı & Klasör:** Bilgisayarınızdaki film klasörünü seçin (**Kaydet ve Yeniden Tara**).
   - **Medya, Kapak & Etiket:** Her içeriğin kapak resmini, başlığını, etiketlerini ve açıklamasını doldurun.
   - **Splash & Görünüm:** Açılış ekranı görselini, logosunu, başlığını ve renklerini özelleştirin.
4. Ekranda gösterilen `http://<YEREL_IP>:8080` adresini Smart TV, telefon veya diğer bilgisayarın tarayıcısına yazarak izlemeye başlayın.

İsterseniz klasörünüzü şu klasik yapıda da düzenleyebilirsiniz:
```text
media/
  Filmler/
    Inception.2010.mp4
    Inception.2010.tr.srt
    Inception.2010.jpg
  Diziler/
    Dark/
      Dark.S01E01.mp4
      Dark.S01E01.tr.srt
      poster.jpg
  Videolar/
    Tatil.2025.mp4
```

## Komut Satırı Seçenekleri

| Seçenek | Varsayılan | Açıklama |
|---|---|---|
| `--host <IP>` | `0.0.0.0` | Dinlenecek ağ adresi |
| `--port <PORT>` | `8080` | Sunucu portu |
| `--media-dir <YOL>` | `./media` | Film/dizi/video klasörü |
| `--data-dir <YOL>` | `./.movieserver-data` | Profil/izleme durumu ve küçük resim klasörü |
| `--pin <PIN>` | Kapalı | İsteğe bağlı ev içi giriş PIN'i (4-32 karakter) |
| `--max-transcodes <N>` | `2` | Eş zamanlı FFmpeg dönüşüm limiti |
| `--max-connections <N>` | `64` | Eş zamanlı maksimum bağlantı |
| `--rescan-secs <SN>` | `300` | Otomatik klasör tarama aralığı |
| `--allow-non-lan` | Kapalı | Yerel ağ dışı IP'lere izin ver (önerilmez) |
| `--headless` | Kapalı | Pencere açmadan arka plan / sunucu modunda çalıştır |
| `--no-open` | Kapalı | `--headless` için takma ad |
| `--print-firewall-rules` | — | Windows/Linux/macOS güvenlik duvarı kurallarını yazdır |
| `-V, --version` | — | Sürüm ve çalışan binary SHA-256 özetini yazdır |

## Kaynak Koddan Derleme

```bash
cargo build --release
```

Çıktı tek dosya olarak `target/release/movieserver` (`movieserver.exe`) konumunda oluşur.

## Hazır İkili Dosyalar (Windows / Linux / macOS)

GitHub deposuna `v*` etiketi (`git tag v0.1.0 && git push --tags`) gönderildiğinde GitHub Actions otomatik olarak şu dosyaları üretir:

- `movieserver-windows-x86_64.exe`
- `movieserver-linux-x86_64`
- `movieserver-macos-arm64`
- `movieserver-macos-x86_64`
- `SHA256SUMS.txt`

## Docker (İzole Çalıştırma)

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
