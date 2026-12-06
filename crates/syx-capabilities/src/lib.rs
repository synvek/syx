//! SYX capabilities report + thin product page surfaces (P1-3b).
//!
//! Formerly `syx-driver::{capabilities, marketing_capabilities, website_capabilities, hosted_capabilities}`.

pub mod capabilities;
pub mod hosted_capabilities;
pub mod marketing_capabilities;
pub mod website_capabilities;

pub use capabilities::{
    print_capabilities_report, print_ir_capabilities_report, run_capabilities_report,
    run_ir_capabilities_report, CapabilitiesReport, CapabilityRow, IrCapabilitiesReport,
};
