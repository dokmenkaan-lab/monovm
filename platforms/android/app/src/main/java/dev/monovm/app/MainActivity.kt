package dev.monovm.app

import android.app.Activity
import android.app.ActivityManager
import android.app.DownloadManager
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.graphics.Paint
import android.graphics.Typeface
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Environment
import android.view.View
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView

/**
 * Stark monochrome Android UI (pure white or pure black, zero cards/boxes).
 * Includes real device RAM/CPU advisor and 1-click OS ISO download & setup.
 */
class MainActivity : Activity() {
    private var darkMode = false
    private var statusMessage = "Bir işletim sistemi seçip 'İNDİR VE KUR' ile başlatın."

    data class OsOption(
        val id: String,
        val name: String,
        val arch: String,
        val minRamMb: Int,
        val minDiskGb: Int,
        val approxMb: Int,
        val directIso: Boolean,
        val url: String,
        val filename: String
    )

    private val catalog = listOf(
        OsOption("alpine-aarch64", "Alpine Linux Virt (ARM64)", "aarch64", 512, 8, 62, true,
            "https://dl-cdn.alpinelinux.org/alpine/v3.21/releases/aarch64/alpine-virt-3.21.3-aarch64.iso", "alpine-virt-arm64.iso"),
        OsOption("debian-aarch64", "Debian 12 Netinst (ARM64)", "aarch64", 1024, 16, 610, true,
            "https://cdimage.debian.org/debian-cd/current/arm64/iso-cd/debian-12.9.0-arm64-netinst.iso", "debian-12-arm64.iso"),
        OsOption("ubuntu-aarch64", "Ubuntu 24.04 LTS (ARM64)", "aarch64", 2048, 25, 2500, true,
            "https://cdimage.ubuntu.com/releases/24.04.2/release/ubuntu-24.04.2-live-server-arm64.iso", "ubuntu-24-arm64.iso"),
        OsOption("alpine-x86_64", "Alpine Linux Virt (x86_64)", "x86_64", 512, 8, 65, true,
            "https://dl-cdn.alpinelinux.org/alpine/v3.21/releases/x86_64/alpine-virt-3.21.3-x86_64.iso", "alpine-virt-x86_64.iso"),
        OsOption("windows11-aarch64", "Windows 11 (ARM64)", "aarch64", 4096, 64, 5200, false,
            "https://www.microsoft.com/software-download/windows11arm64", "windows11-arm64.iso"),
        OsOption("macos-x86_64", "macOS (x86_64 OpenCore)", "x86_64", 6144, 80, 12000, false,
            "https://github.com/acidanthera/OpenCorePkg/releases", "macos-recovery.img"),
        OsOption("android-aarch64", "Android AOSP (ARM64 GSI)", "aarch64", 2048, 24, 1600, false,
            "https://developer.android.com/topic/generic-system-image/releases", "aosp-arm64.img")
    )

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        render()
    }

    private fun hostSpecs(): Triple<Int, Int, String> {
        val cores = Runtime.getRuntime().availableProcessors().coerceAtLeast(2)
        val am = getSystemService(Context.ACTIVITY_SERVICE) as ActivityManager
        val mi = ActivityManager.MemoryInfo()
        am.getMemoryInfo(mi)
        val totalMb = (mi.totalMem / (1024L * 1024L)).toInt().coerceAtLeast(1024)
        val abi = Build.SUPPORTED_ABIS.firstOrNull() ?: "arm64-v8a"
        val arch = if (abi.contains("64") && abi.contains("arm")) "aarch64" else "x86_64"
        return Triple(cores, totalMb, arch)
    }

    private fun render() {
        val bg = if (darkMode) Color.BLACK else Color.WHITE
        val ink = if (darkMode) Color.WHITE else Color.BLACK
        val (cores, totalMb, hostArch) = hostSpecs()
        val safeRam = (totalMb * 0.6).toInt()
        val recCores = (cores / 2).coerceIn(1, 4)

        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(bg)
            setPadding(52, 68, 52, 72)
        }

        val header = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            setPadding(0, 0, 0, 24)
        }
        header.addView(TextView(this).apply {
            text = "MONOVM"
            textSize = 20f
            typeface = Typeface.DEFAULT_BOLD
            letterSpacing = 0.16f
            setTextColor(ink)
            layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f)
        })
        header.addView(TextView(this).apply {
            text = if (darkMode) "BEYAZ" else "KARA"
            textSize = 12f
            typeface = Typeface.MONOSPACE
            paintFlags = paintFlags or Paint.UNDERLINE_TEXT_FLAG
            setTextColor(ink)
            setOnClickListener {
                darkMode = !darkMode
                render()
            }
        })
        root.addView(header)
        root.addView(hairline(ink, 4))

        root.addView(TextView(this).apply {
            text = "ANDROID · $hostArch · ${cores}C · ${totalMb}MB RAM"
            textSize = 11f
            typeface = Typeface.MONOSPACE
            setTextColor(ink)
            setPadding(0, 22, 0, 14)
        })

        val statusView = TextView(this).apply {
            text = statusMessage
            textSize = 12f
            typeface = Typeface.MONOSPACE
            setTextColor(ink)
            alpha = 0.8f
            setPadding(0, 0, 0, 24)
        }
        root.addView(statusView)
        root.addView(hairline(ink, 2))

        root.addView(TextView(this).apply {
            text = "CİHAZIN ÇALIŞTIRABİLECEĞİ SİSTEMLER VE ÖNERİLEN SPEC"
            textSize = 11f
            typeface = Typeface.MONOSPACE
            setTextColor(ink)
            setPadding(0, 28, 0, 14)
        })
        root.addView(hairline(ink, 2))

        for (os in catalog) {
            val runnable = safeRam >= os.minRamMb
            val sameArch = os.arch == hostArch
            val tier = when {
                !runnable -> "YETERSİZ RAM"
                sameArch -> "İYİ (YEREL MİMARİ)"
                else -> "EMÜLASYON (TCG)"
            }
            val recRam = ((os.minRamMb.coerceAtMost(safeRam).coerceAtLeast(512) / 256) * 256)

            val row = LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(0, 26, 0, 26)
                alpha = if (runnable) 1.0f else 0.45f
            }
            row.addView(TextView(this).apply {
                text = "${os.name}  [$tier]"
                textSize = 15f
                typeface = Typeface.DEFAULT_BOLD
                setTextColor(ink)
            })
            row.addView(TextView(this).apply {
                text = "ÖNERİLEN SPEC: ${recCores}C · ${recRam}MB RAM · ${os.minDiskGb}GB DİSK"
                textSize = 12f
                typeface = Typeface.MONOSPACE
                setTextColor(ink)
                alpha = 0.75f
                setPadding(0, 6, 0, 10)
            })
            row.addView(TextView(this).apply {
                text = if (os.directIso) "İNDİR VE KUR (~${os.approxMb}MB)" else "RESMİ İMAJI AÇ VE KUR"
                textSize = 12f
                typeface = Typeface.MONOSPACE
                paintFlags = paintFlags or Paint.UNDERLINE_TEXT_FLAG
                setTextColor(ink)
                setOnClickListener {
                    startOsDownload(os, recCores, recRam)
                    statusView.text = statusMessage
                }
            })
            root.addView(row)
            root.addView(hairline(ink, 1))
        }

        val scroll = ScrollView(this).apply {
            setBackgroundColor(bg)
            addView(root)
        }
        setContentView(scroll)
    }

    private fun startOsDownload(os: OsOption, cores: Int, ramMb: Int) {
        if (os.directIso) {
            try {
                val dm = getSystemService(Context.DOWNLOAD_SERVICE) as DownloadManager
                val req = DownloadManager.Request(Uri.parse(os.url))
                    .setTitle("MonoVM: ${os.name}")
                    .setDescription("${cores}C / ${ramMb}MB önerilen spec ile kurulum imajı")
                    .setNotificationVisibility(DownloadManager.Request.VISIBILITY_VISIBLE_NOTIFY_COMPLETED)
                    .setDestinationInExternalFilesDir(this, Environment.DIRECTORY_DOWNLOADS, os.filename)
                dm.enqueue(req)
                statusMessage = "İNDİRME BAŞLATILDI: ${os.name} (${cores}C / ${ramMb}MB)"
            } catch (e: Exception) {
                statusMessage = "İNDİRME HATASI: ${e.message}"
            }
        } else {
            statusMessage = "RESMİ İNDİRME AÇILIYOR: ${os.name} (${cores}C / ${ramMb}MB)"
            startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(os.url)))
        }
    }

    private fun hairline(color: Int, heightPx: Int): View = View(this).apply {
        setBackgroundColor(color)
        layoutParams = LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, heightPx)
    }
}
