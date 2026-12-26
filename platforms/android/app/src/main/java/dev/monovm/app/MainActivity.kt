package dev.monovm.app

import android.app.Activity
import android.graphics.Color
import android.graphics.Typeface
import android.os.Bundle
import android.view.View
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView

/**
 * Stark monochrome Android UI (pure white or pure black, zero cards/boxes).
 * Links with libmonovm_core.so when packaged via platforms/android/build-apk.sh.
 */
class MainActivity : Activity() {
    private var darkMode = false

    private val profiles = listOf(
        Triple("Linux (ARM64)", "aarch64 · 4C · 4096MB", "qemu-system-aarch64 -machine virt,accel=tcg,thread=multi -cpu max -smp cpus=4 -m 4096M"),
        Triple("Linux (x86_64)", "x86_64 · 2C · 2048MB", "qemu-system-x86_64 -machine q35,accel=tcg,thread=multi -cpu max -smp cpus=2 -m 2048M"),
        Triple("Windows 11 (ARM64)", "aarch64 · 4C · 4096MB", "qemu-system-aarch64 -machine virt,accel=tcg,thread=multi -cpu max -smp cpus=4 -m 4096M -device virtio-gpu-pci"),
        Triple("macOS (x86_64 / OpenCore)", "x86_64 · 4C · 8192MB", "qemu-system-x86_64 -machine q35,accel=tcg -cpu Penryn -smp cpus=4 -m 8192M"),
        Triple("Android (AOSP ARM64)", "aarch64 · 4C · 4096MB", "qemu-system-aarch64 -machine virt,accel=tcg,thread=multi -cpu max -smp cpus=4 -m 4096M -device virtio-gpu-pci"),
        Triple("iOS / iPadOS (ARM64 Dev)", "aarch64 · 4C · 4096MB", "qemu-system-aarch64 -machine virt,accel=tcg,thread=multi -cpu max -smp cpus=4 -m 4096M")
    )

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        render()
    }

    private fun render() {
        val bg = if (darkMode) Color.BLACK else Color.WHITE
        val ink = if (darkMode) Color.WHITE else Color.BLACK

        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(bg)
            setPadding(56, 72, 56, 72)
        }

        val header = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            setPadding(0, 0, 0, 28)
        }
        val title = TextView(this).apply {
            text = "MONOVM"
            textSize = 20f
            typeface = Typeface.DEFAULT_BOLD
            letterSpacing = 0.16f
            setTextColor(ink)
            layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f)
        }
        val toggle = TextView(this).apply {
            text = if (darkMode) "BEYAZ" else "KARA"
            textSize = 12f
            typeface = Typeface.MONOSPACE
            setTextColor(ink)
            setOnClickListener {
                darkMode = !darkMode
                render()
            }
        }
        header.addView(title)
        header.addView(toggle)
        root.addView(header)
        root.addView(hairline(ink, 4))

        val cmdPreview = TextView(this).apply {
            text = "Profil seçerek QEMU çalıştırma komutunu oluşturun."
            textSize = 12f
            typeface = Typeface.MONOSPACE
            setTextColor(ink)
            setPadding(0, 32, 0, 32)
        }

        val sub = TextView(this).apply {
            text = "ANDROID / KVM & TCG PROFİLLERİ"
            textSize = 11f
            typeface = Typeface.MONOSPACE
            setTextColor(ink)
            setPadding(0, 36, 0, 16)
        }
        root.addView(sub)
        root.addView(hairline(ink, 2))

        for ((label, meta, cmd) in profiles) {
            val row = LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(0, 28, 0, 28)
                setOnClickListener { cmdPreview.text = cmd }
            }
            row.addView(TextView(this).apply {
                text = label
                textSize = 15f
                typeface = Typeface.DEFAULT_BOLD
                setTextColor(ink)
            })
            row.addView(TextView(this).apply {
                text = meta
                textSize = 12f
                typeface = Typeface.MONOSPACE
                setTextColor(ink)
                alpha = 0.65f
            })
            root.addView(row)
            root.addView(hairline(ink, 1))
        }

        root.addView(cmdPreview)

        val scroll = ScrollView(this).apply {
            setBackgroundColor(bg)
            addView(root)
        }
        setContentView(scroll)
    }

    private fun hairline(color: Int, heightPx: Int): View = View(this).apply {
        setBackgroundColor(color)
        layoutParams = LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, heightPx)
    }
}
