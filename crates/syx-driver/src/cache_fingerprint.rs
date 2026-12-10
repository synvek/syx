//! Driver-side cache fingerprint adapters (P1-3c).
//!
//! Bulk digests live in `syx-cache-fingerprint`; this module keeps
//! `ModuleGraph` / `DriverOptions` seams so that crate stays free of `syx-driver`.
//! Re-export only symbols the driver crate actually wires (P1-3d).

pub use syx_cache_fingerprint::{
    cache_version_tag, dependency_hashes_still_valid, dependency_tree_digest, hash_source,
    module_hash,
};

use crate::{load_resolved_packages, DriverOptions, ModuleGraph};
use std::path::Path;
use syx_diagnostics::SyxResult;
use syx_pkg::SyxManifest;

/// Ladder 80 (+ folded v3/v4/v48–v51): generational-gc + inkwell-llvm-v6 + earlier invalidation bytes.
pub(crate) fn driver_options_with_deps(
    root: &Path,
    manifest: &SyxManifest,
    options: &DriverOptions,
) -> SyxResult<DriverOptions> {
    let mut opts = options.clone();
    if !manifest.dependencies.is_empty() {
        opts.resolved_packages = Some(load_resolved_packages(root)?);
    }
    Ok(opts)
}

pub(crate) fn dependency_hashes_from_graph(
    graph: &ModuleGraph,
    self_key: &Path,
) -> Vec<(String, String)> {
    let mut deps: Vec<(String, String)> = graph
        .modules
        .iter()
        .filter(|(k, _)| *k != self_key)
        .map(|(k, u)| (k.display().to_string(), hash_source(&u.source.contents)))
        .collect();
    deps.sort_by(|a, b| a.0.cmp(&b.0));
    deps
}
