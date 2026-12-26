# MONOVM

macOS, Windows, Linux, iOS/iPadOS (sideload) ve Android için tek çekirdekli, sıfır-bağımlılıklı Rust + QEMU/hypervisor sanal makine altyapısı ve yalın monokrom uygulaması.

- **Web Sitesi (Ücretsiz GitHub Pages):** https://dokmenkaan-lab.github.io/monovm/
- **Paketler:** `.dmg` (macOS), `.exe` (Windows), `.tar.gz` (Linux), `.ipa` (iOS/iPadOS Sideload), `.apk` (Android)
- **Arayüz:** Saf beyaz (`#FFFFFF`) / saf kara (`#000000`) monokrom tasarım, kutucuksuz çizgisel yerleşim.

## Mimari

| Katman | Yol | Açıklama |
| --- | --- | --- |
| Çekirdek Motor | `core/` | Sıfır bağımlılıklı Rust kütüphanesi (`monovm-core`), donanım hızlandırma tespiti (`KVM`/`HVF`/`WHPX`/`TCG`), misafir profilleri, disk yönetimi ve C-FFI (`core/include/monovm.h`). |
| CLI & Yerel Arayüz | `cli/` | `monovm` tek ikili dosyası; gömülü yerel HTTP sunucusuyla kutucuksuz beyaz/kara web arayüzü sunar. |
| iOS / iPadOS | `platforms/ios/` | SwiftUI uygulaması + `libmonovm_core.a` C-FFI köprüsü + AltStore/SideStore/TrollStore için `.ipa` paketleyici. |
| macOS | `platforms/macos/` | `MonoVM.app` + Hypervisor/Virtualization izinleri + `.dmg` paketleyici. |
| Windows | `platforms/windows/` | NSIS kurulum betiği + `.exe` paketleyici. |
| Linux | `platforms/linux/` | `.desktop` girişi + `install.sh` + `.tar.gz` paketleyici. |
| Android | `platforms/android/` | Kotlin monokrom arayüz + `libmonovm_core.so` JNI paketi + `.apk` derleyici. |
| Web Sitesi | `docs/` | GitHub Pages ile ücretsiz yayınlanan saf beyaz/kara statik web sitesi. |

## Hızlı Başlangıç

```bash
# Derle ve test et
cargo test --workspace
cargo build --release

# Yerel monokrom arayüzü başlat
./target/release/monovm ui 127.0.0.1:7420

# CLI üzerinden profil listele ve makine oluştur
./target/release/monovm profiles
./target/release/monovm create linux-aarch64 debian-test
./target/release/monovm cmd debian-test
```

## Desteklenen Misafir Profilleri

- `linux-x86_64`, `linux-aarch64`
- `windows-x86_64`, `windows-aarch64`
- `macos-x86_64` (OpenCore/Q35), `macos-aarch64`
- `android-x86_64`, `android-aarch64`
- `ios-arm64` (ARM64 virt geliştirme hedefi)
