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
    @State private var profiles: [GuestProfileDTO] = []
    @State private var selectedProfile: GuestProfileDTO?
    @State private var vmName: String = "ipad-linux"
    @State private var allowJit: Bool = false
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

                Text("İOS / İPADOS SIDELOAD MOTORU")
                    .font(.system(size: 11, weight: .bold, design: .monospaced))
                    .padding(.top, 20)
                    .padding(.bottom, 8)

                Toggle("ALTJIT / TROLLSTORE JIT", isOn: $allowJit)
                    .tint(ink)
                    .font(.system(size: 12, design: .monospaced))
                    .padding(.vertical, 10)
                    .overlay(Rectangle().frame(height: 1).foregroundColor(ink), alignment: .bottom)

                Text("PROFİLLER")
                    .font(.system(size: 11, weight: .bold, design: .monospaced))
                    .padding(.top, 24)
                    .padding(.bottom, 8)
                    .overlay(Rectangle().frame(height: 1).foregroundColor(ink), alignment: .bottom)

                ForEach(profiles) { profile in
                    Button {
                        selectedProfile = profile
                        generatedCmd = MonoVMCore.buildCommand(
                            name: vmName,
                            profile: profile,
                            allowJit: allowJit
                        )
                    } label: {
                        HStack {
                            VStack(alignment: .leading, spacing: 2) {
                                Text(profile.label)
                                    .font(.system(size: 14, weight: .semibold))
                                Text("\(profile.arch) · \(profile.default_cores)C · \(profile.default_memory_mb)MB")
                                    .font(.system(size: 11, design: .monospaced))
                                    .opacity(0.65)
                            }
                            Spacer()
                            Text("SEÇ")
                                .font(.system(size: 11, weight: .bold, design: .monospaced))
                        }
                        .foregroundColor(ink)
                        .padding(.vertical, 12)
                        .overlay(Rectangle().frame(height: 1).foregroundColor(ink.opacity(0.2)), alignment: .bottom)
                    }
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
            profiles = MonoVMCore.listProfiles()
        }
    }
}
