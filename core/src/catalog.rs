use crate::config::{Arch, GuestOs, VmStore};
use crate::json::escape_json;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

#[derive(Debug, Clone)]
pub struct OsCatalogEntry {
    pub id: &'static str,
    pub profile_id: &'static str,
    pub name: &'static str,
    pub version: &'static str,
    pub guest_os: GuestOs,
    pub arch: Arch,
    pub download_url: &'static str,
    pub direct_iso: bool,
    pub approx_size_mb: u32,
    pub filename: &'static str,
    pub min_ram_mb: u32,
    pub min_disk_gb: u32,
    pub notes: &'static str,
}

impl OsCatalogEntry {
    pub fn to_json(&self) -> String {
        format!(
            "{{\"id\":{},\"profile_id\":{},\"name\":{},\"version\":{},\"guest_os\":{},\"arch\":{},\"download_url\":{},\"direct_iso\":{},\"approx_size_mb\":{},\"filename\":{},\"min_ram_mb\":{},\"min_disk_gb\":{},\"notes\":{}}}",
            escape_json(self.id),
            escape_json(self.profile_id),
            escape_json(self.name),
            escape_json(self.version),
            escape_json(self.guest_os.as_str()),
            escape_json(self.arch.as_str()),
            escape_json(self.download_url),
            self.direct_iso,
            self.approx_size_mb,
            escape_json(self.filename),
            self.min_ram_mb,
            self.min_disk_gb,
            escape_json(self.notes)
        )
    }
}

/// Official, legal OS images and installer sources for every supported guest platform.
pub fn builtin_catalog() -> Vec<OsCatalogEntry> {
    vec![
        OsCatalogEntry {
            id: "alpine-x86_64",
            profile_id: "linux-x86_64",
            name: "Alpine Linux Virt",
            version: "3.21.3",
            guest_os: GuestOs::Linux,
            arch: Arch::X86_64,
            download_url: "https://dl-cdn.alpinelinux.org/alpine/v3.21/releases/x86_64/alpine-virt-3.21.3-x86_64.iso",
            direct_iso: true,
            approx_size_mb: 65,
            filename: "alpine-virt-3.21.3-x86_64.iso",
            min_ram_mb: 512,
            min_disk_gb: 8,
            notes: "Ultra hafif (~65 MB), düşük RAM'li cihazlar ve hızlı test için ideal.",
        },
        OsCatalogEntry {
            id: "alpine-aarch64",
            profile_id: "linux-aarch64",
            name: "Alpine Linux Virt (ARM64)",
            version: "3.21.3",
            guest_os: GuestOs::Linux,
            arch: Arch::Aarch64,
            download_url: "https://dl-cdn.alpinelinux.org/alpine/v3.21/releases/aarch64/alpine-virt-3.21.3-aarch64.iso",
            direct_iso: true,
            approx_size_mb: 62,
            filename: "alpine-virt-3.21.3-aarch64.iso",
            min_ram_mb: 512,
            min_disk_gb: 8,
            notes: "Apple Silicon, iPad ve Android ARM64 üzerinde saniyeler içinde açılır.",
        },
        OsCatalogEntry {
            id: "debian-x86_64",
            profile_id: "linux-x86_64",
            name: "Debian 12 Netinst",
            version: "12.9",
            guest_os: GuestOs::Linux,
            arch: Arch::X86_64,
            download_url: "https://cdimage.debian.org/debian-cd/current/amd64/iso-cd/debian-12.9.0-amd64-netinst.iso",
            direct_iso: true,
            approx_size_mb: 630,
            filename: "debian-12-amd64-netinst.iso",
            min_ram_mb: 1024,
            min_disk_gb: 16,
            notes: "Kararlı genel amaçlı Linux dağıtımı, masaüstü veya sunucu kurulumu.",
        },
        OsCatalogEntry {
            id: "debian-aarch64",
            profile_id: "linux-aarch64",
            name: "Debian 12 Netinst (ARM64)",
            version: "12.9",
            guest_os: GuestOs::Linux,
            arch: Arch::Aarch64,
            download_url: "https://cdimage.debian.org/debian-cd/current/arm64/iso-cd/debian-12.9.0-arm64-netinst.iso",
            direct_iso: true,
            approx_size_mb: 610,
            filename: "debian-12-arm64-netinst.iso",
            min_ram_mb: 1024,
            min_disk_gb: 16,
            notes: "ARM64 cihazlarda yerel hızda çalışan tam Debian kurulumu.",
        },
        OsCatalogEntry {
            id: "ubuntu-x86_64",
            profile_id: "linux-x86_64",
            name: "Ubuntu 24.04 LTS Server",
            version: "24.04.2",
            guest_os: GuestOs::Linux,
            arch: Arch::X86_64,
            download_url: "https://releases.ubuntu.com/24.04.2/ubuntu-24.04.2-live-server-amd64.iso",
            direct_iso: true,
            approx_size_mb: 2600,
            filename: "ubuntu-24.04.2-live-server-amd64.iso",
            min_ram_mb: 2048,
            min_disk_gb: 25,
            notes: "Uzun süreli destekli Ubuntu 24.04 LTS x86_64 kurulum imajı.",
        },
        OsCatalogEntry {
            id: "ubuntu-aarch64",
            profile_id: "linux-aarch64",
            name: "Ubuntu 24.04 LTS Server (ARM64)",
            version: "24.04.2",
            guest_os: GuestOs::Linux,
            arch: Arch::Aarch64,
            download_url: "https://cdimage.ubuntu.com/releases/24.04.2/release/ubuntu-24.04.2-live-server-arm64.iso",
            direct_iso: true,
            approx_size_mb: 2500,
            filename: "ubuntu-24.04.2-live-server-arm64.iso",
            min_ram_mb: 2048,
            min_disk_gb: 25,
            notes: "Apple Silicon, ARM64 sunucu ve tabletler için resmi Ubuntu imajı.",
        },
        OsCatalogEntry {
            id: "windows11-x86_64",
            profile_id: "windows-x86_64",
            name: "Windows 11 (x86_64)",
            version: "24H2",
            guest_os: GuestOs::Windows,
            arch: Arch::X86_64,
            download_url: "https://www.microsoft.com/software-download/windows11",
            direct_iso: false,
            approx_size_mb: 5400,
            filename: "windows11-x86_64.iso",
            min_ram_mb: 4096,
            min_disk_gb: 64,
            notes: "Microsoft resmi sayfasından ISO indirilir veya doğrudan özel ISO URL'si verilebilir.",
        },
        OsCatalogEntry {
            id: "windows11-aarch64",
            profile_id: "windows-aarch64",
            name: "Windows 11 (ARM64)",
            version: "24H2",
            guest_os: GuestOs::Windows,
            arch: Arch::Aarch64,
            download_url: "https://www.microsoft.com/software-download/windows11arm64",
            direct_iso: false,
            approx_size_mb: 5200,
            filename: "windows11-arm64.iso",
            min_ram_mb: 4096,
            min_disk_gb: 64,
            notes: "Apple Silicon ve ARM64 cihazlar için resmi Windows 11 ARM64 kurulumu.",
        },
        OsCatalogEntry {
            id: "macos-x86_64",
            profile_id: "macos-x86_64",
            name: "macOS (OpenCore / Recovery)",
            version: "15",
            guest_os: GuestOs::MacOs,
            arch: Arch::X86_64,
            download_url: "https://github.com/acidanthera/OpenCorePkg/releases",
            direct_iso: false,
            approx_size_mb: 12000,
            filename: "macos-recovery.img",
            min_ram_mb: 6144,
            min_disk_gb: 80,
            notes: "Q35 + AppleSMC + OpenCore kurulumu. Resmi Apple kurtarma imajı gerektirir.",
        },
        OsCatalogEntry {
            id: "macos-aarch64",
            profile_id: "macos-aarch64",
            name: "macOS (Apple Silicon IPSW)",
            version: "15",
            guest_os: GuestOs::MacOs,
            arch: Arch::Aarch64,
            download_url: "https://ipsw.me/product/Mac",
            direct_iso: false,
            approx_size_mb: 14000,
            filename: "macos-arm64.ipsw",
            min_ram_mb: 6144,
            min_disk_gb: 80,
            notes: "Apple Silicon Mac üzerinde Virtualization.framework ile yerel hızda çalışır.",
        },
        OsCatalogEntry {
            id: "android-x86_64",
            profile_id: "android-x86_64",
            name: "BlissOS / Android-x86",
            version: "15",
            guest_os: GuestOs::Android,
            arch: Arch::X86_64,
            download_url: "https://sourceforge.net/projects/blissos-x86/files/latest/download",
            direct_iso: true,
            approx_size_mb: 1900,
            filename: "blissos-x86_64.iso",
            min_ram_mb: 2048,
            min_disk_gb: 24,
            notes: "x86_64 masaüstü/dizüstü üzerinde tam Android deneyimi.",
        },
        OsCatalogEntry {
            id: "android-aarch64",
            profile_id: "android-aarch64",
            name: "Android AOSP (ARM64 GSI)",
            version: "15",
            guest_os: GuestOs::Android,
            arch: Arch::Aarch64,
            download_url: "https://developer.android.com/topic/generic-system-image/releases",
            direct_iso: false,
            approx_size_mb: 1600,
            filename: "aosp-arm64.img",
            min_ram_mb: 2048,
            min_disk_gb: 24,
            notes: "ARM64 VirtIO-GPU ile AOSP / LineageOS GSI imajları.",
        },
        OsCatalogEntry {
            id: "ios-arm64",
            profile_id: "ios-arm64",
            name: "iOS / Darwin ARM64 Dev",
            version: "ARM64",
            guest_os: GuestOs::IosArm64,
            arch: Arch::Aarch64,
            download_url: "https://github.com/apple-oss-distributions/xnu",
            direct_iso: false,
            approx_size_mb: 2048,
            filename: "darwin-arm64.img",
            min_ram_mb: 3072,
            min_disk_gb: 32,
            notes: "Açık kaynak XNU / Darwin ARM64 araştırma ve geliştirme hedefi.",
        },
    ]
}

pub fn catalog_to_json() -> String {
    let items: Vec<String> = builtin_catalog().iter().map(|c| c.to_json()).collect();
    format!("[{}]", items.join(","))
}

pub fn find_catalog_entry(id: &str) -> Option<OsCatalogEntry> {
    builtin_catalog().into_iter().find(|e| e.id == id)
}

/// Downloads an OS image into `~/.monovm/isos/<filename>` using system `curl` (Unix/macOS/Windows)
/// or PowerShell `Invoke-WebRequest` fallback.
pub fn download_iso(
    store: &VmStore,
    url: &str,
    filename: &str,
) -> Result<PathBuf, String> {
    let iso_dir = store.root().join("isos");
    fs::create_dir_all(&iso_dir)
        .map_err(|e| format!("ISO klasörü oluşturulamadı: {}", e))?;

    let safe_name: String = filename
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let dest = iso_dir.join(if safe_name.is_empty() {
        "os-image.iso"
    } else {
        &safe_name
    });

    // Reuse already-downloaded non-empty file
    if let Ok(meta) = fs::metadata(&dest) {
        if meta.len() > 1024 * 1024 {
            return Ok(dest);
        }
    }

    let status = if cfg!(target_os = "windows") {
        Command::new("curl.exe")
            .args(["-fL", "--retry", "2", "-o"])
            .arg(&dest)
            .arg(url)
            .status()
            .or_else(|_| {
                Command::new("powershell")
                    .args([
                        "-NoProfile",
                        "-Command",
                        &format!(
                            "Invoke-WebRequest -Uri '{}' -OutFile '{}'",
                            url.replace('\'', "''"),
                            dest.display()
                        ),
                    ])
                    .status()
            })
    } else {
        Command::new("curl")
            .args(["-fL", "--retry", "2", "-o"])
            .arg(&dest)
            .arg(url)
            .status()
    };

    match status {
        Ok(s) if s.success() => Ok(dest),
        Ok(s) => Err(format!("indirme başarısız oldu (çıkış kodu: {:?})", s.code())),
        Err(e) => Err(format!("curl çalıştırılamadı: {}", e)),
    }
}
