import SwiftUI

@main
struct MonoVMApp: App {
    @State private var darkMode = false

    var body: some Scene {
        WindowGroup {
            ContentView(darkMode: $darkMode)
                .preferredColorScheme(darkMode ? .dark : .light)
        }
    }
}

struct ContentView: View {
    @Binding var darkMode: Bool
    @State private var advisor: AdvisorResponseDTO?
    @State private var allowJit: Bool = false
    @State private var statusText: String = ""
    @State private var generatedCmd: String = ""

    private var bg: Color { darkMode ? .black : .white }
    private var ink: Color { darkMode ? .white : .black }

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 0) {
                HStack {
                    Text("MONOVM")
                        .font(.system(size: 18, weight: .bold))
                        .tracking(3)
                    Spacer()
                    Button(darkMode ? "BEYAZ" : "KARA") {
                        darkMode.toggle()
                    }
                    .font(.system(size: 12, weight: .semibold, design: .monospaced))
                    .foregroundColor(ink)
                }
                .padding(.bottom, 16)
                .overlay(Rectangle().frame(height: 2).foregroundColor(ink), alignment: .bottom)

                if let host = advisor?.host {
                    Text("\(host.os.uppercased()) · \(host.arch) · \(host.cpu_cores)C · \(host.total_memory_mb)MB RAM · \(host.free_disk_gb)GB BOŞ")
                        .font(.system(size: 11, design: .monospaced))
                        .padding(.top, 14)
                }

                Toggle("ALTJIT / TROLLSTORE JIT", isOn: $allowJit)
                    .tint(ink)
                    .font(.system(size: 12, design: .monospaced))
                    .padding(.vertical, 10)
                    .overlay(Rectangle().frame(height: 1).foregroundColor(ink), alignment: .bottom)

                if !statusText.isEmpty {
                    Text(statusText)
                        .font(.system(size: 11, design: .monospaced))
                        .padding(.vertical, 10)
                        .overlay(Rectangle().frame(height: 1).foregroundColor(ink.opacity(0.25)), alignment: .bottom)
                }

                Text("CİHAZIN ÇALIŞTIRABİLECEĞİ SİSTEMLER VE ÖNERİLEN SPEC")
                    .font(.system(size: 11, weight: .bold, design: .monospaced))
                    .padding(.top, 22)
                    .padding(.bottom, 8)
                    .overlay(Rectangle().frame(height: 1).foregroundColor(ink), alignment: .bottom)

                ForEach(advisor?.recommendations ?? []) { rec in
                    VStack(alignment: .leading, spacing: 6) {
                        HStack(alignment: .firstTextBaseline) {
                            Text(rec.catalog.name)
                                .font(.system(size: 14, weight: .semibold))
                            Spacer()
                            Text(rec.tier_label)
                                .font(.system(size: 11, weight: .bold, design: .monospaced))
                        }
                        Text("ÖNERİ: \(rec.recommended_cores)C · \(rec.recommended_ram_mb)MB RAM · \(rec.recommended_disk_gb)GB DİSK · \(rec.accel.uppercased())")
                            .font(.system(size: 11, design: .monospaced))
                            .opacity(0.75)
                        Text(rec.reason)
                            .font(.system(size: 12))
                            .opacity(0.65)
                        HStack(spacing: 20) {
                            Button(rec.catalog.direct_iso ? "İNDİR VE KUR (~\(rec.catalog.approx_size_mb)MB)" : "KURULUMU HAZIRLA") {
                                downloadAndInstall(rec)
                            }
                            .font(.system(size: 11, weight: .bold, design: .monospaced))
                            .underline()
                            .foregroundColor(ink)

                            Button("KOMUT") {
                                generatedCmd = MonoVMCore.buildCommand(rec: rec, isoPath: "", allowJit: allowJit)
                            }
                            .font(.system(size: 11, design: .monospaced))
                            .underline()
                            .foregroundColor(ink)
                        }
                        .padding(.top, 4)
                    }
                    .opacity(rec.runnable ? 1.0 : 0.45)
                    .padding(.vertical, 14)
                    .overlay(Rectangle().frame(height: 1).foregroundColor(ink.opacity(0.2)), alignment: .bottom)
                }

                if !generatedCmd.isEmpty {
                    Text("QEMU ÇALIŞTIRMA TANIMI")
                        .font(.system(size: 11, weight: .bold, design: .monospaced))
                        .padding(.top, 24)
                        .padding(.bottom, 8)
                    Text(generatedCmd)
                        .font(.system(size: 11, design: .monospaced))
                        .textSelection(.enabled)
                }
            }
            .padding(24)
        }
        .background(bg.ignoresSafeArea())
        .foregroundColor(ink)
        .onAppear {
            advisor = MonoVMCore.advisor()
        }
    }

    private func downloadAndInstall(_ rec: OsRecommendationDTO) {
        guard rec.catalog.direct_iso, let url = URL(string: rec.catalog.download_url) else {
            statusText = "\(rec.catalog.name): Resmi sayfadan ISO indirin (\(rec.catalog.download_url))."
            generatedCmd = MonoVMCore.buildCommand(rec: rec, isoPath: rec.catalog.filename, allowJit: allowJit)
            return
        }
        statusText = "İNDİRİLİYOR: \(rec.catalog.name) (~\(rec.catalog.approx_size_mb) MB)..."
        let task = URLSession.shared.downloadTask(with: url) { tempUrl, _, error in
            DispatchQueue.main.async {
                if let error = error {
                    statusText = "İNDİRME HATASI: \(error.localizedDescription)"
                    return
                }
                guard let tempUrl = tempUrl else { return }
                let docs = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]
                let dest = docs.appendingPathComponent(rec.catalog.filename)
                try? FileManager.default.removeItem(at: dest)
                do {
                    try FileManager.default.moveItem(at: tempUrl, to: dest)
                    statusText = "KURULUMA HAZIR: \(rec.catalog.name) (\(rec.recommended_cores)C/\(rec.recommended_ram_mb)MB)"
                    generatedCmd = MonoVMCore.buildCommand(rec: rec, isoPath: dest.path, allowJit: allowJit)
                } catch {
                    statusText = "DOSYA KAYIT HATASI: \(error.localizedDescription)"
                }
            }
        }
        task.resume()
    }
}
