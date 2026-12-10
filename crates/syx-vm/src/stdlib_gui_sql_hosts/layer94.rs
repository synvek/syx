//! Ladder 94: L11 pure protobuf, ORM rusqlite bind execution, winit real routing, GC churn stdout.

use std::sync::{LazyLock, Mutex};

use syx_diagnostics::SyxResult;
use syx_runtime_core::Value;

pub use super::layer93::{
    host_gui_button_create, host_gui_label_create, host_gui_on_click, host_gui_text_field_create,
    host_gui_touch_event, host_gui_touch_inject, host_orm_delete_where, host_orm_find_where,
    host_orm_update_where, host_sql_begin_transaction, host_sql_bind_multi, host_sql_bind_step,
    host_sql_commit_transaction, host_sql_migrate, host_sql_rollback_transaction, host_xml_xpath,
    orm_bound_value_count,
};

use super::layer91::{
    host_gui_run_loop_once as hashmap_run_loop_once,
    host_gui_winit_canvas_draw as hashmap_canvas_draw,
    host_gui_winit_event_pump as hashmap_event_pump,
    host_gui_winit_window_create as hashmap_window_create,
};

#[cfg(not(all(feature = "sql", not(target_arch = "wasm32"))))]
pub use crate::sql_stubs::{
    host_orm_find_where_dict_rusqlite, orm_executed_sql_count, orm_last_executed_sql,
};
#[cfg(all(feature = "sql", not(target_arch = "wasm32")))]
pub use syx_sql_impl::{
    host_orm_find_where_dict_rusqlite, orm_executed_sql_count, orm_last_executed_sql,
};

#[cfg(feature = "gui-winit")]
pub use crate::gui_winit_real::{
    gui_backend_name, gui_visible_requested, real_visible_window_count, reset_gui_winit_real,
};

fn pop_str(stack: &mut Vec<Value>) -> String {
    stack.pop().unwrap_or(Value::Str(String::new())).as_str()
}

static GC_CHURN_STDOUT: LazyLock<Mutex<Vec<String>>> = LazyLock::new(|| Mutex::new(Vec::new()));

/// Reset Ladder 94 state between tests.
pub(crate) fn reset_layer94_state() {
    super::layer93::reset_layer93_state();
    #[cfg(all(feature = "sql", not(target_arch = "wasm32")))]
    syx_sql_impl::reset_orm_executed_sql();
    if let Ok(mut g) = GC_CHURN_STDOUT.lock() {
        g.clear();
    }
    #[cfg(feature = "gui-winit")]
    reset_gui_winit_real();
}

/// Ladder 94: GC churn with stable stdout line `gc:churn:{reason}`.
pub fn host_gc_churn_stdout(stack: &mut Vec<Value>) -> SyxResult<()> {
    let label = pop_str(stack);
    let line = format!("gc:churn:{label}");
    if let Ok(mut g) = GC_CHURN_STDOUT.lock() {
        g.push(line.clone());
    }
    stack.push(Value::Str(line));
    Ok(())
}

pub fn gc_churn_stdout_lines() -> Vec<String> {
    GC_CHURN_STDOUT
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default()
}

/// Ladder 94: route winit window create to real backend when visible requested.
pub fn host_gui_winit_window_create(stack: &mut Vec<Value>) -> SyxResult<()> {
    #[cfg(feature = "gui-winit")]
    if gui_visible_requested() {
        return crate::gui_winit_real::host_gui_winit_window_create(stack);
    }
    hashmap_window_create(stack)
}

/// Ladder 94: route canvas draw.
pub(super) fn host_gui_winit_canvas_draw_layer94(stack: &mut Vec<Value>) -> SyxResult<()> {
    #[cfg(feature = "gui-winit")]
    if gui_visible_requested() {
        return crate::gui_winit_real::host_gui_winit_canvas_draw(stack);
    }
    hashmap_canvas_draw(stack)
}

/// Ladder 94: route event pump.
pub(super) fn host_gui_winit_event_pump_layer94(stack: &mut Vec<Value>) -> SyxResult<()> {
    #[cfg(feature = "gui-winit")]
    if gui_visible_requested() {
        return crate::gui_winit_real::host_gui_winit_event_pump(stack);
    }
    hashmap_event_pump(stack)
}

/// Ladder 94: route run loop once.
pub(super) fn host_gui_winit_run_loop_once_layer94(stack: &mut Vec<Value>) -> SyxResult<()> {
    #[cfg(feature = "gui-winit")]
    if gui_visible_requested() {
        return crate::gui_winit_real::host_gui_winit_run_loop_once(stack);
    }
    hashmap_run_loop_once(stack)
}

pub fn visible_window_count() -> usize {
    #[cfg(feature = "gui-winit")]
    if gui_visible_requested() {
        return real_visible_window_count();
    }
    super::layer93::visible_window_count()
}

#[cfg(not(feature = "gui-winit"))]
pub fn gui_backend_name() -> &'static str {
    "hashmap-headless"
}

#[cfg(not(feature = "gui-winit"))]
pub fn gui_visible_requested() -> bool {
    false
}
