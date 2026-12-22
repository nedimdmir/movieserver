# Güvenlik ve İzolasyon Rehberi

Bu belge, **dürüst ve gerçekçi** bir güvenlik modeli sunar: MovieServer'ın uygulama içinde neleri garanti ettiğini ve **medya bilgisayarına virüs bulaşırsa** hiçbir tekil uygulamanın tek başına engelleyemeyeceği durumları net biçimde ayırır.

## 1. MovieServer Uygulama İçinde Neleri Engeller?

1. **Yalnızca Yerel Ağ (LAN) Kabulü:** Varsayılan olarak yalnızca özel ağ IP'lerinden (`127.0.0.0/8`, `10.0.0.0/8`, `172.16.0.0/12`, `192.168.0.0/16`, IPv6 ULA/link-local) gelen istekleri kabul eder. Modemde port yönlendirme yapılsa bile dış internet IP'lerini `403` ile reddeder.
2. **Salt-Okunur (Read-Only) Sunum:** Dosya yükleme, silme, değiştirme veya komut çalıştırma uç noktası yoktur.
3. **Uzantı + Sihirli Bayt (Magic Byte) Doğrulaması:** Hem tarama sırasında hem de **yayın anında** dosyaların başlık baytları kontrol edilir. `.mp4` veya `.jpg` olarak yeniden adlandırılmış EXE (`MZ`), ELF (`\x7fELF`), Mach-O, ZIP/RAR/7z veya HTML/SVG/Script dosyaları kütüphaneye alınmaz ve sunulmaz.
4. **Dizin Dışı Erişim ve Symlink Engeli:** Tüm yollar `canonicalize` edilip medya klasörünün içinde olduğu doğrulanır (`../` ve dışarı çıkan symlink'ler reddedilir).
5. **Sıkı CSP ve XSS Koruması:** Her yanıtta `Content-Security-Policy`, `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, `Referrer-Policy: no-referrer`, `Cross-Origin-Resource-Policy: same-origin` başlıkları gönderilir. Arayüzde `innerHTML` ve satır içi `<script>`/`style` kullanılmaz.
6. **Altyazı Temizleme:** `.srt` / `.vtt` dosyaları boyut sınırından geçirilir, ikili içerik reddedilir, `<script>` ve `<style>` blokları tamamen silinir, yalnızca `<i>`, `<b>`, `<u>` etiketlerine izin verilir.
7. **Güvenli FFmpeg Kullanımı:** Shell (`cmd`/`sh`) asla kullanılmaz; `-nostdin -protocol_whitelist file,pipe` parametreleri ile ağ protokolleri kapatılır ve eş zamanlı işlem sayısı sınırlandırılır.
8. **Sıfır Dış Bağlantı:** Uygulama telemetri, analiz, güncelleme kontrolü veya harici CDN çağrısı yapmaz.
9. **Bütünlük Kontrolü:** `movieserver --version` komutu çalışan ikili dosyanın SHA-256 özetini gösterir; Release çıktılarındaki `SHA256SUMS.txt` ile karşılaştırabilirsiniz.

## 2. Dürüst Uyarı: İşletim Sistemi Ele Geçirilirse Ne Olur?

> **Önemli:** Eğer medya bilgisayarınızın **kendisine** (Windows/Linux/macOS) bir virüs/fidye yazılımı bulaşır ve yönetici haklarıyla çalışırsa, **hiçbir kullanıcı-seviyesi uygulama (MovieServer dahil)** o virüsün ağa tarama yapmasını, modem arayüzüne saldırmasını veya `movieserver.exe` dosyasını değiştirmesini tek başına durduramaz.

Bu yüzden "temiz cihazdan IP ile izlerken şüphe etmeyeyim, modemime ve diğer cihazlarıma bulaşmasın" hedefi **katmanlı savunma** ile sağlanır:

### Katman A — Tarayıcı / İzleyen Cihaz Koruması (MovieServer + Modern Tarayıcı)
- İzlediğiniz temiz cihazda MovieServer'a yalnızca tarayıcıdan erişirsiniz; medya dosyalarını **indirip çalıştırmazsınız**.
- Sıkı CSP + `nosniff` + magic byte kontrolü sayesinde zararlı betik veya çalıştırılabilir dosya tarayıcıya sızmaz.
- Yine de temiz cihazınızda tarayıcıyı güncel tutun.

### Katman B — Ağ ve Modem İzolasyonu (En Etkili Yöntem)
1. **Misafir Wi-Fi / VLAN Kullanın:** Medya bilgisayarını modem/router üzerinde ayrı bir **VLAN** veya **Misafir Ağı**na alın ve **AP / Client Isolation** (istemci izolasyonu) ayarını açın.
2. **Tek Yönlü Firewall Kuralı:** Temiz cihazlar → Medya PC (`TCP 8080`) izni verin; Medya PC → diğer LAN cihazları ve modem arayüzü (`192.168.0.0/16`, `10.0.0.0/8`, `172.16.0.0/12`) çıkışını engelleyin. Hazır komutları görmek için:
   ```bash
   movieserver --print-firewall-rules
   ```
3. **Dosya Paylaşımını Kapatın:** Medya bilgisayarında SMB/CIFS (Windows Dosya Paylaşımı, port 445), RDP/VNC ve gereksiz servisleri kapalı tutun.
4. **Modem Güvenliği:** Modem arayüz şifresini güçlü yapın, UPnP ve dış ağdan yönetim (WAN access) özelliklerini kapatın, port 8080'i asla internete açmayın.

### Katman C — Medya Bilgisayarında İzolasyon
- Mümkünse MovieServer'ı **Docker** içinde `--read-only`, `--cap-drop ALL`, `--security-opt no-new-privileges` ve medya klasörü `:ro` (salt-okunur) olacak şekilde çalıştırın.
- Medya bilgisayarında MovieServer'ı yönetici (`Administrator`/`root`) değil, yetkisiz bir kullanıcı hesabıyla çalıştırın.
- Şüpheli kaynaktan indirilen video klasörlerinde `.exe`, `.bat`, `.scr`, `.lnk`, `.ps1`, `.js` dosyalarını asla açmayın. MovieServer bunları zaten taramaya almaz.
- İsteğe bağlı olarak `--pin` kullanarak ev içindeki yetkisiz erişimi de kısıtlayın.
