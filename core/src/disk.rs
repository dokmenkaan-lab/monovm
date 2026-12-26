use std::fs::{self, OpenOptions};
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiskFormat {
    Qcow2,
    Raw,
}

impl DiskFormat {
    pub fn as_str(&self) -> &'static str {
        match self {
            DiskFormat::Qcow2 => "qcow2",
            DiskFormat::Raw => "raw",
        }
    }
}

/// Creates a virtual disk image. Uses `qemu-img` when available for qcow2,
/// and falls back to native sparse raw file creation so it works even without qemu-img.
pub fn create_disk<P: AsRef<Path>>(
    path: P,
    size_gb: u32,
    format: DiskFormat,
) -> Result<String, String> {
    let path_ref = path.as_ref();
    if let Some(parent) = path_ref.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("failed to create parent directory: {}", e))?;
    }

    let size_arg = format!("{}G", size_gb.max(1));
    if format == DiskFormat::Qcow2 {
        if let Ok(output) = Command::new("qemu-img")
            .args(["create", "-f", "qcow2"])
            .arg(path_ref)
            .arg(&size_arg)
            .output()
        {
            if output.status.success() {
                return Ok(format!(
                    "created qcow2 disk {} ({})",
                    path_ref.display(),
                    size_arg
                ));
            }
        }
    }

    // Native sparse raw image fallback (works on Linux, macOS, Windows, iOS, Android)
    let bytes = (size_gb.max(1) as u64) * 1024 * 1024 * 1024;
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(path_ref)
        .map_err(|e| format!("failed to create disk file: {}", e))?;
    file.set_len(bytes)
        .map_err(|e| format!("failed to allocate sparse disk: {}", e))?;

    Ok(format!(
        "created sparse raw disk {} ({})",
        path_ref.display(),
        size_arg
    ))
}
