//! E1: runtime permission sandbox before HostFn dispatch.

use syx_config::{check_permission_grants, permission_domain_for_host_name, runtime_config};
use syx_diagnostics::{SyxDiagnostic, SyxResult};

use crate::vm_diag::vm_error;

/// When sandbox denies a host call, return `S024` (parity with semantic compile-time gate).
pub fn check_runtime_host_permission(name: &str) -> SyxResult<()> {
    let Some(domain) = permission_domain_for_host_name(name) else {
        return Ok(());
    };
    let grants = &runtime_config().permission;
    if let Err(msg) = check_permission_grants(grants, domain) {
        return Err(vm_error(msg, "S024"));
    }
    Ok(())
}

/// Plugin names use the same domain gate outside the `__syx_` table.
pub fn check_runtime_plugin_permission(name: &str) -> SyxResult<()> {
    if !name.starts_with("__syx_plugin_") {
        return Ok(());
    }
    check_runtime_host_permission(name)
}

#[allow(dead_code)]
pub fn runtime_permission_diag(name: &str) -> Option<SyxDiagnostic> {
    check_runtime_host_permission(name).err()
}
