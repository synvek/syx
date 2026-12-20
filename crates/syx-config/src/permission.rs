//! E1: map HostFn names to permission domains (runtime + semantic SSOT).

use crate::PermissionGrants;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionDomain {
    Fs,
    Env,
    Net,
    Process,
    Plugin,
}

impl PermissionDomain {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Fs => "fs",
            Self::Env => "env",
            Self::Net => "net",
            Self::Process => "process",
            Self::Plugin => "plugin",
        }
    }

    /// User-facing denial text (semantic S024 and runtime S024 parity).
    pub fn denial_message(self) -> &'static str {
        match self {
            Self::Fs => "fs Host functions require permission grant; pass --allow-fs (or SYX_ALLOW_FS=1), or opt out with --no-permission-sandbox",
            Self::Env => "env Host functions require permission grant; pass --allow-env (or SYX_ALLOW_ENV=1), or opt out with --no-permission-sandbox",
            Self::Net => "net Host functions require permission grant; pass --allow-net (or SYX_ALLOW_NET=1), or opt out with --no-permission-sandbox",
            Self::Process => "process Host functions require permission grant; pass --allow-process (or SYX_ALLOW_PROCESS=1), or opt out with --no-permission-sandbox",
            Self::Plugin => "plugin Host functions require permission grant; pass --allow-plugin (or SYX_ALLOW_PLUGIN=1), or opt out with --no-permission-sandbox",
        }
    }
}

/// Classify a registered HostFn name (`__syx_*` or `__syx_plugin_*`) into a sandbox domain.
/// `None` = no permission gate (fmt, channel sync, math, …).
pub fn permission_domain_for_host_name(name: &str) -> Option<PermissionDomain> {
    if name.starts_with("__syx_plugin_") {
        return Some(PermissionDomain::Plugin);
    }
    let Some(rest) = name.strip_prefix("__syx_") else {
        return None;
    };
    // Pure path string ops (join/normalize/extension) are not fs I/O.
    // `path_exists` (and any future path_* that touch the filesystem) stay gated.
    if rest == "path_exists"
        || rest.starts_with("file_")
        || rest.starts_with("dir_")
        || rest.starts_with("filestream_")
        || rest.starts_with("filewatcher_")
    {
        return Some(PermissionDomain::Fs);
    }
    if rest.starts_with("env_") {
        return Some(PermissionDomain::Env);
    }
    if rest.starts_with("process_") {
        return Some(PermissionDomain::Process);
    }
    if rest.starts_with("http_")
        || rest.starts_with("tcp_")
        || rest.starts_with("dns_")
        || rest.starts_with("ws_")
        || rest.starts_with("url_")
        || rest.starts_with("tls_")
        || rest.starts_with("grpc_")
    {
        return Some(PermissionDomain::Net);
    }
    None
}

/// Fail closed when sandbox is on and the domain grant is missing.
pub fn check_permission_grants(
    grants: &PermissionGrants,
    domain: PermissionDomain,
) -> Result<(), &'static str> {
    if !grants.sandbox {
        return Ok(());
    }
    let allowed = match domain {
        PermissionDomain::Fs => grants.allow_fs,
        PermissionDomain::Env => grants.allow_env,
        PermissionDomain::Net => grants.allow_net,
        PermissionDomain::Process => grants.allow_process,
        PermissionDomain::Plugin => grants.allow_plugin,
    };
    if allowed {
        Ok(())
    } else {
        Err(domain.denial_message())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dns_and_file_hosts_map() {
        assert_eq!(
            permission_domain_for_host_name("__syx_dns_resolve"),
            Some(PermissionDomain::Net)
        );
        assert_eq!(
            permission_domain_for_host_name("__syx_file_write"),
            Some(PermissionDomain::Fs)
        );
        assert_eq!(permission_domain_for_host_name("__syx_fmt_print"), None);
    }
}
