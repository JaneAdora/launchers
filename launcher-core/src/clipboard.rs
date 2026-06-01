//! OSC 52 clipboard escape + Wayland clipboard helpers, provided by the shared
//! `suite-term` crate. Re-exported here so existing call sites keep working.
pub use suite_term::clipboard::{
    copy, emit_osc52, emit_osc52_to, osc52_sequence, wl_clear, wl_clear_after_secs, wl_copy,
    Osc52, OSC52_CAP,
};
