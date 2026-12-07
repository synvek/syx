//! Host gc_churn_event counter (≠ user-stdout GC KPI).

use syx_vm::{gc_churn_event_count, host_gc_churn_event, reset_host_fixture_state};

#[test]
fn gc_churn_event_records() {
    reset_host_fixture_state();
    let mut stack = vec![syx_runtime_core::Value::Str("promote".into())];
    host_gc_churn_event(&mut stack).unwrap();
    assert_eq!(gc_churn_event_count(), 1);
}
