use crate::accel::{Acceleration, HostCapabilities};
use crate::catalog::{builtin_catalog, OsCatalogEntry};
use crate::json::escape_json;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompatibilityTier {
    Optimal,
    Good,
    SlowEmulation,
    NotRecommended,
}

impl CompatibilityTier {
    pub fn code(&self) -> &'static str {
        match self {
            CompatibilityTier::Optimal => "optimal",
            CompatibilityTier::Good => "good",
            CompatibilityTier::SlowEmulation => "slow",
            CompatibilityTier::NotRecommended => "not_recommended",
        }
    }

    pub fn label_tr(&self) -> &'static str {
        match self {
            CompatibilityTier::Optimal => "MÜKEMMEL",
            CompatibilityTier::Good => "İYİ",
            CompatibilityTier::SlowEmulation => "EMÜLASYON",
            CompatibilityTier::NotRecommended => "YETERSİZ DONANIM",
        }
    }

    pub fn runnable(&self) -> bool {
        !matches!(self, CompatibilityTier::NotRecommended)
    }
}

#[derive(Debug, Clone)]
pub struct OsRecommendation {
    pub catalog: OsCatalogEntry,
    pub tier: CompatibilityTier,
    pub accel: Acceleration,
    pub recommended_cores: u32,
    pub recommended_ram_mb: u32,
    pub recommended_disk_gb: u32,
    pub reason: String,
}

impl OsRecommendation {
    pub fn to_json(&self) -> String {
        format!(
            "{{\"catalog\":{},\"tier\":{},\"tier_label\":{},\"runnable\":{},\"accel\":{},\"recommended_cores\":{},\"recommended_ram_mb\":{},\"recommended_disk_gb\":{},\"reason\":{}}}",
            self.catalog.to_json(),
            escape_json(self.tier.code()),
            escape_json(self.tier.label_tr()),
            self.tier.runnable(),
            escape_json(self.accel.as_str()),
            self.recommended_cores,
            self.recommended_ram_mb,
            self.recommended_disk_gb,
            escape_json(&self.reason)
        )
    }
}

/// Evaluates every OS in the catalog against the current host's real CPU, RAM, disk, and hypervisor,
/// returning tailored CPU/RAM/Disk specs and a clear compatibility verdict.
pub fn recommend_for_host(host: &HostCapabilities) -> Vec<OsRecommendation> {
    let allow_jit = host.os != "ios";
    let safe_host_ram = ((host.total_memory_mb as f64) * 0.60) as u32;
    let safe_host_cores = ((host.cpu_cores as u32) / 2).max(1);
    let safe_host_disk = (host.free_disk_gb as u32).saturating_sub(4).max(4);

    let mut out = Vec::new();

    for entry in builtin_catalog() {
        let accel = host.best_accel_for(entry.arch, allow_jit);
        let is_hw = matches!(
            accel,
            Acceleration::Kvm | Acceleration::Hvf | Acceleration::Whpx
        );
        let same_arch = host.arch == entry.arch;

        // Calculate tailored CPU cores
        let rec_cores = if entry.min_ram_mb <= 1024 {
            safe_host_cores.clamp(1, 4)
        } else {
            safe_host_cores.clamp(2, 8).min(host.cpu_cores as u32)
        };

        // Calculate tailored RAM (rounded to 256 MB steps)
        let target_ram = match entry.min_ram_mb {
            0..=512 => 1024,
            513..=1024 => 2048,
            1025..=2048 => 4096,
            2049..=4096 => 6144,
            _ => 8192,
        };
        let raw_ram = target_ram.min(safe_host_ram).max(entry.min_ram_mb.min(safe_host_ram.max(512)));
        let rec_ram_mb = ((raw_ram / 256).max(2)) * 256;

        // Calculate tailored Disk GB
        let rec_disk_gb = entry.min_disk_gb.min(safe_host_disk).max(8);

        // Determine compatibility tier & clear explanation
        let ram_ok = safe_host_ram >= entry.min_ram_mb;
        let disk_ok = host.free_disk_gb as u32 >= entry.min_disk_gb;

        let (tier, reason) = if !ram_ok {
            (
                CompatibilityTier::NotRecommended,
                format!(
                    "En az {} MB RAM gerekir; cihazda güvenli ayrılabilir RAM {} MB.",
                    entry.min_ram_mb, safe_host_ram
                ),
            )
        } else if !disk_ok {
            (
                CompatibilityTier::NotRecommended,
                format!(
                    "En az {} GB boş alan gerekir; mevcut boş alan {} GB.",
                    entry.min_disk_gb, host.free_disk_gb
                ),
            )
        } else if is_hw && same_arch {
            (
                CompatibilityTier::Optimal,
                format!(
                    "Yerel mimari + donanım sanallaştırma ({}) ile tam performans.",
                    accel.as_str().to_uppercase()
                ),
            )
        } else if same_arch {
            (
                CompatibilityTier::Good,
                format!(
                    "Aynı CPU mimarisi ({}); {} hızlandırma ile akıcı çalışır.",
                    entry.arch.as_str(),
                    accel.as_str().to_uppercase()
                ),
            )
        } else {
            (
                CompatibilityTier::SlowEmulation,
                format!(
                    "Farklı mimari ({} → {}); QEMU {} emülasyonu ile çalışır.",
                    host.arch.as_str(),
                    entry.arch.as_str(),
                    accel.as_str().to_uppercase()
                ),
            )
        };

        out.push(OsRecommendation {
            catalog: entry,
            tier,
            accel,
            recommended_cores: rec_cores,
            recommended_ram_mb: rec_ram_mb,
            recommended_disk_gb: rec_disk_gb,
            reason,
        });
    }

    // Sort best-matching / optimal OSes first
    out.sort_by_key(|r| match r.tier {
        CompatibilityTier::Optimal => 0,
        CompatibilityTier::Good => 1,
        CompatibilityTier::SlowEmulation => 2,
        CompatibilityTier::NotRecommended => 3,
    });

    out
}

pub fn advisor_to_json(host: &HostCapabilities) -> String {
    let recs = recommend_for_host(host);
    let items: Vec<String> = recs.iter().map(|r| r.to_json()).collect();
    format!(
        "{{\"host\":{},\"recommendations\":[{}]}}",
        host.to_json(),
        items.join(",")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Arch;

    #[test]
    fn recommends_optimal_for_matching_arch_with_kvm() {
        let host = HostCapabilities {
            os: "linux".to_string(),
            arch: Arch::X86_64,
            cpu_cores: 8,
            total_memory_mb: 16384,
            free_disk_gb: 200,
            hardware_accel: Some(Acceleration::Kvm),
            qemu_x86_64: true,
            qemu_aarch64: true,
            qemu_img: true,
        };
        let recs = recommend_for_host(&host);
        assert!(!recs.is_empty());
        assert_eq!(recs[0].tier, CompatibilityTier::Optimal);
        assert!(recs[0].recommended_cores >= 2);
        assert!(recs[0].recommended_ram_mb >= 1024);
    }

    #[test]
    fn flags_heavy_os_on_low_ram_device() {
        let host = HostCapabilities {
            os: "ios".to_string(),
            arch: Arch::Aarch64,
            cpu_cores: 4,
            total_memory_mb: 4096,
            free_disk_gb: 40,
            hardware_accel: None,
            qemu_x86_64: false,
            qemu_aarch64: true,
            qemu_img: false,
        };
        let recs = recommend_for_host(&host);
        let mac = recs.iter().find(|r| r.catalog.id == "macos-x86_64").unwrap();
        assert_eq!(mac.tier, CompatibilityTier::NotRecommended);
        let alpine = recs.iter().find(|r| r.catalog.id == "alpine-aarch64").unwrap();
        assert_eq!(alpine.tier, CompatibilityTier::Good);
    }
}
