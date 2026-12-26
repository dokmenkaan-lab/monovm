(function () {
  const i18n = {
    tr: {
      nav_download: "İndir",
      nav_matrix: "Matris",
      nav_builder: "Komut",
      nav_install: "Kurulum",
      hero_kicker: "RUST ÇEKİRDEK · QEMU / HVF / WHPX / KVM / TCG · MIT LİSANSI",
      hero_title: "Her cihazda, her işletim sistemi.",
      hero_lead:
        "MonoVM; macOS, Windows, Linux, iPadOS/iOS ve Android üzerinde Linux, Windows, macOS, Android ve ARM64 sistemlerini çalıştırmak için tasarlanmış yalın, tek çekirdekli bir sanal makine altyapısıdır.",
      hero_dl: "Sürümü İndir",
      hero_all: "Tüm Platformlar (.dmg / .exe / .tar.gz / .ipa / .apk)",
      hero_src: "Kaynak Kodu",
      dl_title: "İNDİRMELER",
      dl_desc:
        "Her sürüm GitHub Actions üzerinden doğrudan derlenir ve ücretsiz olarak yayınlanır. Hesap, abonelik veya telemetri yoktur.",
      th_platform: "PLATFORM",
      th_format: "PAKET",
      th_accel: "HIZLANDIRMA",
      th_file: "DOSYA",
      mx_title: "ÇAPRAZ PLATFORM MATRİSİ",
      mx_desc:
        "Aynı mimaride donanım sanallaştırması (KVM, HVF, WHPX), farklı mimaride QEMU TCG emülasyonu otomatik seçilir.",
      cmd_title: "KOMUT ÖNİZLEME",
      cmd_desc:
        "MonoVM çekirdeğinin seçtiğiniz ana cihaz ve misafir sistem için ürettiği gerçek QEMU parametresi.",
      lbl_host: "ANA CİHAZ",
      lbl_guest: "MİSAFİR SİSTEM",
      inst_title: "KURULUM & SIDELOAD",
      inst_desc: "Her işletim sistemi için standart paket formatı kullanılır.",
      inst_ios:
        "AltStore, SideStore veya TrollStore ile imzasız .ipa dosyasını cihaza yükleyin. JIT olmadan da TCG yorumlayıcı modu ile çalışır.",
      inst_mac:
        "DMG dosyasını açıp MonoVM.app uygulamasını Applications klasörüne sürükleyin. QEMU kuruluysa HVF otomatik devreye girer.",
      inst_win:
        "Kurulum dosyasını çalıştırın. Donanım hızlandırma için Windows Hypervisor Platform (WHPX) özelliğini açmanız önerilir.",
      inst_lin:
        "Arşivi açın ve install.sh betiğini çalıştırın. /dev/kvm erişimi varsa otomatik KVM hızlandırma kullanılır.",
      inst_and:
        "APK dosyasını doğrudan cihaza kurun. Rust çekirdeği libmonovm_core.so olarak paketlenir.",
      inst_core:
        "Tüm platformlar aynı sıfır-bağımlılıklı Rust motorunu (monovm-core) C-FFI (monovm.h) veya yerel arayüz sunucusu üzerinden kullanır.",
    },
    en: {
      nav_download: "Download",
      nav_matrix: "Matrix",
      nav_builder: "Command",
      nav_install: "Install",
      hero_kicker: "RUST CORE · QEMU / HVF / WHPX / KVM / TCG · MIT LICENSE",
      hero_title: "Every OS, on every device.",
      hero_lead:
        "MonoVM is a stark, single-core virtual machine engine built to run Linux, Windows, macOS, Android, and ARM64 targets across macOS, Windows, Linux, iPadOS/iOS, and Android.",
      hero_dl: "Download Release",
      hero_all: "All Platforms (.dmg / .exe / .tar.gz / .ipa / .apk)",
      hero_src: "Source Code",
      dl_title: "DOWNLOADS",
      dl_desc:
        "Every release is built directly by GitHub Actions and distributed for free. No accounts, subscriptions, or telemetry.",
      th_platform: "PLATFORM",
      th_format: "PACKAGE",
      th_accel: "ACCELERATION",
      th_file: "ARTIFACT",
      mx_title: "CROSS-PLATFORM MATRIX",
      mx_desc:
        "Native hardware virtualization (KVM, HVF, WHPX) is selected automatically when host and guest architectures match; QEMU TCG handles cross-architecture emulation.",
      cmd_title: "COMMAND PREVIEW",
      cmd_desc:
        "Exact QEMU invocation produced by monovm-core for the selected host and guest profile.",
      lbl_host: "HOST",
      lbl_guest: "GUEST PROFILE",
      inst_title: "INSTALL & SIDELOAD",
      inst_desc: "Native packaging format for every operating system.",
      inst_ios:
        "Sideload the unsigned .ipa using AltStore, SideStore, or TrollStore. Falls back to TCG interpreter mode when JIT is unavailable.",
      inst_mac:
        "Mount the DMG and drag MonoVM.app into Applications. Uses Apple HVF automatically when QEMU is installed.",
      inst_win:
        "Run the installer executable. Enable Windows Hypervisor Platform (WHPX) for native x86_64 acceleration.",
      inst_lin:
        "Extract the tarball and run install.sh. Automatically accelerates with /dev/kvm when available.",
      inst_and:
        "Install the APK directly. Bundles the Rust engine as libmonovm_core.so.",
      inst_core:
        "All targets share the same zero-dependency Rust core (monovm-core) via C-FFI (monovm.h) or the embedded local UI server.",
    },
  };

  let lang = "tr";
  const themeBtn = document.getElementById("theme-btn");
  const langBtn = document.getElementById("lang-btn");

  function setTheme(theme) {
    document.documentElement.setAttribute("data-theme", theme);
    localStorage.setItem("monovm-site-theme", theme);
    updateThemeLabel();
  }

  function updateThemeLabel() {
    const isDark = document.documentElement.getAttribute("data-theme") === "dark";
    if (lang === "tr") {
      themeBtn.textContent = isDark ? "BEYAZ" : "KARA";
    } else {
      themeBtn.textContent = isDark ? "WHITE" : "BLACK";
    }
  }

  function setLang(next) {
    lang = next;
    document.documentElement.lang = next;
    langBtn.textContent = next === "tr" ? "EN" : "TR";
    const dict = i18n[next];
    document.querySelectorAll("[data-i18n]").forEach((el) => {
      const key = el.getAttribute("data-i18n");
      if (dict[key]) el.textContent = dict[key];
    });
    updateThemeLabel();
  }

  themeBtn.addEventListener("click", () => {
    const cur = document.documentElement.getAttribute("data-theme");
    setTheme(cur === "dark" ? "light" : "dark");
  });

  langBtn.addEventListener("click", () => {
    setLang(lang === "tr" ? "en" : "tr");
  });

  const savedTheme = localStorage.getItem("monovm-site-theme");
  if (savedTheme === "dark") setTheme("dark");

  // Detect user OS for primary download link
  const ua = navigator.userAgent || "";
  const dl = document.getElementById("auto-dl");
  const base = "https://github.com/dokmenkaan-lab/monovm/releases/latest/download/";
  if (/iPad|iPhone|iPod/.test(ua)) {
    dl.href = base + "monovm-ios-sideload.ipa";
    dl.textContent = "iOS / iPadOS (.ipa)";
  } else if (/Android/.test(ua)) {
    dl.href = base + "monovm-android.apk";
    dl.textContent = "Android (.apk)";
  } else if (/Mac/.test(ua)) {
    dl.href = base + "monovm-macos.dmg";
    dl.textContent = "macOS (.dmg)";
  } else if (/Win/.test(ua)) {
    dl.href = base + "monovm-windows-x86_64.exe";
    dl.textContent = "Windows (.exe)";
  } else if (/Linux/.test(ua)) {
    dl.href = base + "monovm-linux-x86_64.tar.gz";
    dl.textContent = "Linux (.tar.gz)";
  }

  // Live QEMU command preview matching monovm-core
  function buildPreview() {
    const host = document.getElementById("c-host").value;
    const guest = document.getElementById("c-guest").value;
    const cpu = Math.max(1, Number(document.getElementById("c-cpu").value) || 2);
    const ram = Math.max(256, Number(document.getElementById("c-ram").value) || 2048);

    const isArmGuest = guest.includes("aarch64") || guest.includes("arm64");
    const bin = isArmGuest ? "qemu-system-aarch64" : "qemu-system-x86_64";
    const machineBase = isArmGuest ? "virt" : "q35";

    let accel = "tcg,thread=multi";
    if (host === "macos-arm64" && isArmGuest) accel = "hvf";
    else if (host === "windows-x64" && !isArmGuest) accel = "whpx";
    else if (host === "linux-x64" && !isArmGuest) accel = "kvm";
    else if (host === "ios-nojit") accel = "tcg,thread=single,tb-size=64";

    let cpuModel = accel === "hvf" || accel === "whpx" || accel === "kvm" ? "host" : "max";
    if (guest === "windows-x86_64" && (accel === "kvm" || accel === "whpx")) {
      cpuModel = "host,hv_relaxed,hv_spinlocks=0x1fff,hv_vapic,hv_time";
    }
    if (guest === "macos-x86_64") {
      cpuModel = "Penryn,vendor=GenuineIntel,+ssse3,+sse4.2,+popcnt,+avx,+aes";
    }

    const gpu = isArmGuest ? "virtio-gpu-pci" : "virtio-vga";
    const extra =
      guest === "macos-x86_64"
        ? " -device isa-applesmc,osk='ourhardworkbythesewordsguardedpleasedontsteal(c)AppleComputerInc'"
        : "";

    const line =
      `${bin} -machine ${machineBase},accel=${accel} -cpu ${cpuModel} ` +
      `-smp cpus=${cpu} -m ${ram}M${extra} ` +
      `-drive file=~/.monovm/disks/${guest}.qcow2,format=qcow2,if=virtio ` +
      `-netdev user,id=net0,hostfwd=tcp::2222-:22 -device virtio-net-pci,netdev=net0 ` +
      `-device ${gpu} -device qemu-xhci -device usb-kbd -device usb-tablet -device virtio-rng-pci`;

    document.getElementById("cmd-out").textContent = line;
  }

  ["c-host", "c-guest", "c-cpu", "c-ram"].forEach((id) => {
    document.getElementById(id).addEventListener("input", buildPreview);
    document.getElementById(id).addEventListener("change", buildPreview);
  });
  buildPreview();
})();
