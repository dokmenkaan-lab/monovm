import Foundation

struct GuestProfileDTO: Decodable, Identifiable {
    let id: String
    let label: String
    let guest_os: String
    let arch: String
    let default_cores: Int
    let default_memory_mb: Int
    let default_disk_gb: Int
    let uefi: Bool
    let tpm: Bool
    let notes: String
}

enum MonoVMCore {
    static func detectHostJSON() -> String {
        guard let ptr = monovm_detect_host_json() else { return "{}" }
        defer { monovm_free_string(ptr) }
        return String(cString: ptr)
    }

    static func listProfiles() -> [GuestProfileDTO] {
        guard let ptr = monovm_list_profiles_json() else { return [] }
        defer { monovm_free_string(ptr) }
        let json = String(cString: ptr)
        guard let data = json.data(using: .utf8),
              let decoded = try? JSONDecoder().decode([GuestProfileDTO].self, from: data)
        else { return [] }
        return decoded
    }

    static func buildCommand(name: String, profile: GuestProfileDTO, allowJit: Bool) -> String {
        let payload = """
        {"name":"\(name)","guest_os":"\(profile.guest_os)","arch":"\(profile.arch)","cpu_cores":\(profile.default_cores),"memory_mb":\(profile.default_memory_mb),"disk_size_gb":\(profile.default_disk_gb),"uefi":\(profile.uefi),"tpm":\(profile.tpm),"allow_jit":\(allowJit)}
        """
        return payload.withCString { cstr in
            guard let ptr = monovm_build_command_json(cstr) else { return "{}" }
            defer { monovm_free_string(ptr) }
            return String(cString: ptr)
        }
    }
}
