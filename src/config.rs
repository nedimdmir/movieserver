use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub port_explicit: bool,
    pub media_dir: PathBuf,
    pub media_dir_explicit: bool,
    pub data_dir: PathBuf,
    pub data_dir_explicit: bool,
    pub pin: Option<String>,
    pub allow_non_lan: bool,
    pub headless: bool,
    pub no_open: bool,
    pub max_transcodes: usize,
    pub max_connections: usize,
    pub rescan_interval_secs: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            host: "0.0.0.0".to_string(),
            port: 8080,
            port_explicit: false,
            media_dir: PathBuf::from("media"),
            media_dir_explicit: false,
            data_dir: PathBuf::from(".movieserver-data"),
            data_dir_explicit: false,
            pin: None,
            allow_non_lan: false,
            headless: false,
            no_open: false,
            max_transcodes: 2,
            max_connections: 64,
            rescan_interval_secs: 300,
        }
    }
}

#[derive(Debug, Clone)]
pub enum CliAction {
    Run(Config),
    PrintFirewallRules { port: u16 },
    Version,
    Help,
}

pub fn parse_args_from<I>(args: I) -> Result<CliAction, String>
where
    I: IntoIterator<Item = String>,
{
    let mut cfg = Config::default();
    let mut print_fw = false;
    let mut iter = args.into_iter();

    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(CliAction::Help),
            "-V" | "--version" => return Ok(CliAction::Version),
            "--print-firewall-rules" => print_fw = true,
            "--allow-non-lan" => cfg.allow_non_lan = true,
            "--headless" => {
                cfg.headless = true;
                cfg.no_open = true;
            }
            "--no-open" => {
                cfg.no_open = true;
                cfg.headless = true;
            }
            "--host" => {
                cfg.host = iter.next().ok_or("--host requires a value")?;
            }
            "--port" => {
                let val = iter.next().ok_or("--port requires a value")?;
                cfg.port = val
                    .parse::<u16>()
                    .map_err(|_| format!("Invalid port: {val}"))?;
                if cfg.port == 0 {
                    return Err("Port must be between 1 and 65535".to_string());
                }
                cfg.port_explicit = true;
            }
            "--media-dir" => {
                let val = iter.next().ok_or("--media-dir requires a value")?;
                cfg.media_dir = PathBuf::from(val);
                cfg.media_dir_explicit = true;
            }
            "--data-dir" => {
                let val = iter.next().ok_or("--data-dir requires a value")?;
                cfg.data_dir = PathBuf::from(val);
                cfg.data_dir_explicit = true;
            }
            "--pin" => {
                let val = iter.next().ok_or("--pin requires a value")?;
                let trimmed = val.trim().to_string();
                if trimmed.len() < 4 || trimmed.len() > 32 {
                    return Err("--pin must be between 4 and 32 characters".to_string());
                }
                cfg.pin = Some(trimmed);
            }
            "--max-transcodes" => {
                let val = iter.next().ok_or("--max-transcodes requires a value")?;
                let n = val
                    .parse::<usize>()
                    .map_err(|_| format!("Invalid --max-transcodes: {val}"))?;
                if n == 0 || n > 16 {
                    return Err("--max-transcodes must be between 1 and 16".to_string());
                }
                cfg.max_transcodes = n;
            }
            "--max-connections" => {
                let val = iter.next().ok_or("--max-connections requires a value")?;
                let n = val
                    .parse::<usize>()
                    .map_err(|_| format!("Invalid --max-connections: {val}"))?;
                if n < 4 || n > 1024 {
                    return Err("--max-connections must be between 4 and 1024".to_string());
                }
                cfg.max_connections = n;
            }
            "--rescan-secs" => {
                let val = iter.next().ok_or("--rescan-secs requires a value")?;
                let n = val
                    .parse::<u64>()
                    .map_err(|_| format!("Invalid --rescan-secs: {val}"))?;
                if n < 10 {
                    return Err("--rescan-secs must be at least 10".to_string());
                }
                cfg.rescan_interval_secs = n;
            }
            other => return Err(format!("Unknown argument: {other}")),
        }
    }

    if print_fw {
        return Ok(CliAction::PrintFirewallRules { port: cfg.port });
    }
    Ok(CliAction::Run(cfg))
}

pub fn help_text() -> &'static str {
    "\
MovieServer - Guvenli Ev Medya Sunucusu (Tek Dosya)

KULLANIM:
  movieserver [SECENEKLER]

SECENEKLER:
  --host <IP>              Dinlenecek adres (varsayilan: 0.0.0.0)
  --port <PORT>            Port numarasi (varsayilan: 8080)
  --media-dir <YOL>        Film/dizi/video klasoru (varsayilan: ./media)
  --data-dir <YOL>         Durum ve kucuk resim klasoru (varsayilan: ./.movieserver-data)
  --pin <PIN>              Istege bagli ev ici giris PIN'i (4-32 karakter)
  --max-transcodes <N>     Es zamanli FFmpeg donusum siniri (varsayilan: 2)
  --max-connections <N>    Maksimum es zamanli baglanti (varsayilan: 64)
  --rescan-secs <SN>       Otomatik klasor tarama araligi (varsayilan: 300)
  --allow-non-lan          Yerel ag (LAN) disi IP'lere izin ver (onerilmez)
  --headless               Pencere acmadan arka plan/sunucu modunda calis
  --no-open                --headless icin takma ad
  --print-firewall-rules   Windows/Linux/macOS guvenlik duvari kurallarini yazdir
  -V, --version            Surum ve SHA-256 ozet bilgisini yazdir
  -h, --help               Bu yardim metnini goster
"
}

pub fn firewall_rules_text(port: u16) -> String {
    format!(
        "\
=== MovieServer Ag Izolasyon & Guvenlik Duvari Kurallari (Port {port}) ===

ONEMLI: Bu kurallar isletim sistemi seviyesinde calisir. Medya bilgisayarina
virus bulassa bile diger yerel cihazlara (telefon, TV, diger PC, modem arayuzu)
dogrudan cikis (yanal hareket) yapmasini engellemeye yardimci olur.

--- 1) Windows (Yonetici PowerShell) ---
# Yalnizca yerel agdan {port} portuna gelen MovieServer trafigine izin ver:
New-NetFirewallRule -DisplayName \"MovieServer-In-LAN\" -Direction Inbound -Action Allow -Protocol TCP -LocalPort {port} -RemoteAddress LocalSubnet

# Medya PC'nin diger LAN cihazlarina YENI baglanti baslatmasini engelle (modem dahil):
# (Zaten acilmis {port} stream yanitlari etkilenmez.)
New-NetFirewallRule -DisplayName \"MovieServer-Block-Outbound-LAN-192\" -Direction Outbound -Action Block -RemoteAddress 192.168.0.0/16
New-NetFirewallRule -DisplayName \"MovieServer-Block-Outbound-LAN-10\"  -Direction Outbound -Action Block -RemoteAddress 10.0.0.0/8
New-NetFirewallRule -DisplayName \"MovieServer-Block-Outbound-LAN-172\" -Direction Outbound -Action Block -RemoteAddress 172.16.0.0/12

# Bilinmeyen USB belleklerden otomatik calistirmayi (AutoRun) kapat:
reg add \"HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Policies\\Explorer\" /v NoDriveTypeAutoRun /t REG_DWORD /d 255 /f

# Not: Internet gerekiyorsa modem/gateway IP'si icin DHCP/DNS'e izin vermeyi unutmayin.
# Firewall kurallarini geri almak icin: Remove-NetFirewallRule -DisplayName \"MovieServer-*\"

--- 2) Linux (UFW) ---
sudo ufw default deny incoming
sudo ufw allow from 192.168.0.0/16 to any port {port} proto tcp
sudo ufw allow from 10.0.0.0/8 to any port {port} proto tcp
sudo ufw allow from 172.16.0.0/12 to any port {port} proto tcp
# Diger LAN cihazlarina cikisi kapat (yanal hareket onleme):
sudo ufw deny out to 192.168.0.0/16
sudo ufw deny out to 10.0.0.0/8
sudo ufw deny out to 172.16.0.0/12
sudo ufw enable

--- 2b) Linux (nftables - yalnizca MovieServer kullanicisi / minimal izolasyon) ---
# sudo nft add table inet movieserver_iso
# sudo nft add chain inet movieserver_iso input '{{ type filter hook input priority 0; policy accept; }}'
# sudo nft add rule inet movieserver_iso input tcp dport {port} ip saddr {{ 127.0.0.0/8, 10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16 }} accept
# sudo nft add rule inet movieserver_iso input tcp dport {port} drop

--- 3) macOS (pf) ---
# /etc/pf.conf dosyasina ekleyip 'sudo pfctl -ef /etc/pf.conf' ile etkinlestirin:
pass in proto tcp from {{ 127.0.0.0/8, 10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16 }} to any port {port} keep state
block drop in proto tcp from any to any port {port}
# Tam cikis izolasyonu (internet erisimi de kesilir, gerekirse gateway IP'sini ayir):
# block out proto tcp from any to {{ 10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16 }}

--- 4) Modem / Router (En Guclu Izolasyon) ---
Medya bilgisayarini ayri bir Misafir Wi-Fi / VLAN agina alin ve router uzerinde
\"AP / Client Isolation\" veya VLAN-to-LAN engelleme kuralini aktif edin.
"
    )
}
