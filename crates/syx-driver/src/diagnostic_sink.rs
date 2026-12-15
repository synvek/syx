//! Optional multi-diagnostic capture for `syx check`.
//!
//! Compile / run / build stay first-error (`SyxResult`). When check arms this sink,
//! the authoritative semantic pass records every diagnostic it already collected
//! before returning the first one. Unarmed calls are a no-op.

use std::cell::RefCell;

use syx_diagnostics::SyxDiagnostic;

thread_local! {
    static SINK: RefCell<Option<Vec<SyxDiagnostic>>> = const { RefCell::new(None) };
}

/// Arms collection on this thread. Drop disarms and discards anything not taken.
pub(crate) struct DiagnosticSinkGuard;

impl Drop for DiagnosticSinkGuard {
    fn drop(&mut self) {
        SINK.with(|slot| {
            slot.borrow_mut().take();
        });
    }
}

pub(crate) fn arm_diagnostic_sink() -> DiagnosticSinkGuard {
    SINK.with(|slot| {
        *slot.borrow_mut() = Some(Vec::new());
    });
    DiagnosticSinkGuard
}

pub(crate) fn take_diagnostics() -> Vec<SyxDiagnostic> {
    SINK.with(|slot| slot.borrow_mut().take().unwrap_or_default())
}

/// Record diagnostics already gathered by semantic analysis. No-op unless armed.
pub(crate) fn note_diagnostics(diags: &[SyxDiagnostic]) {
    if diags.is_empty() {
        return;
    }
    SINK.with(|slot| {
        let mut guard = slot.borrow_mut();
        let Some(buf) = guard.as_mut() else {
            return;
        };
        for diag in diags {
            if buf.len() >= syx_semantic::MAX_COLLECTED_DIAGNOSTICS {
                break;
            }
            buf.push(diag.clone());
        }
    });
}
