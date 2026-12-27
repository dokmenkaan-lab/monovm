import Foundation

struct HostDTO: Decodable {
    let os: String
    let arch: String
    let cpu_cores: Int
    let total_memory_mb: UInt64
    let free_disk_gb: UInt64
    let hardware_accel: String?
}

struct OsCatalogDTO: Decodable, Identifiable {
    let id: String
    let profile_id: String
    let name: String
    let version: String
    let guest_os: String
    let arch: String
    let download_url: String
    let direct_iso: Bool
    let approx_size_mb: Int
    let filename: String
    let min_ram_mb: Int
    let min_disk_gb: Int
    let notes: String
}

struct OsRecommendationDTO: Decodable, Identifiable {
    let catalog: OsCatalogDTO
    let tier: String
    let tier_label: String
    let runnable: Bool
    let accel: String
    let recommended_cores: Int
    let recommended_ram_mb: Int
    let recommended_disk_gb: Int
    let reason: String

    var id: String { catalog.id }
}

struct AdvisorResponseDTO: Decodable {
    let host: HostDTO
    let recommendations: [OsRecommendationDTO]
}

enum MonoVMCore {
    static func advisor() -> AdvisorResponseDTO? {
        guard let ptr = monovm_advisor_json() else { return nil }
        defer { monovm_free_string(ptr) }
        let json = String(cString: ptr)
        guard let data = json.data(using: .utf8) else { return nil }
        return try? JSONDecoder().decode(AdvisorResponseDTO.self, from: data)
    }

    static func buildCommand(rec: OsRecommendationDTO, isoPath: String, allowJit: Bool) -> String {
        let payload = """
        {"name":"\(rec.catalog.id)","guest_os":"\(rec.catalog.guest_os)","arch":"\(rec.catalog.arch)","cpu_cores":\(rec.recommended_cores),"memory_mb":\(rec.recommended_ram_mb),"disk_size_gb":\(rec.recommended_disk_gb),"iso_path":"\(isoPath)","uefi":true,"allow_jit":\(allowJit)}
        """
        return payload.withCString { cstr in
            guard let ptr = monovm_build_command_json(cstr) else { return "{}" }
            defer { monovm_free_string(ptr) }
            return String(cString: ptr)
        }
    }
}
