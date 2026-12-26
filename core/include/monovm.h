#ifndef MONOVM_H
#define MONOVM_H

#ifdef __cplusplus
extern "C" {
#endif

/**
 * Returns host capabilities (OS, CPU arch, cores, KVM/HVF/WHPX/TCG) as a JSON string.
 * Caller must free the returned pointer with monovm_free_string().
 */
char* monovm_detect_host_json(void);

/**
 * Returns built-in guest OS profiles (Linux, Windows, macOS, Android, iOS ARM64) as a JSON array.
 * Caller must free the returned pointer with monovm_free_string().
 */
char* monovm_list_profiles_json(void);

/**
 * Builds the QEMU launch command JSON from a VmConfig JSON payload.
 * Caller must free the returned pointer with monovm_free_string().
 */
char* monovm_build_command_json(const char* vm_config_json);

/**
 * Frees a string allocated by monovm_* functions.
 */
void monovm_free_string(char* ptr);

#ifdef __cplusplus
}
#endif

#endif /* MONOVM_H */
