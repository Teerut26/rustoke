//! Keeps the computer and its screens awake while the app is open. Nobody
//! touches the mouse or keyboard during karaoke, so the system thinks it is idle.

use std::sync::Arc;
use std::thread;

use keepawake::{Builder, KeepAwake};
use tokio::runtime::Handle;

use crate::state::Shared;

/// Hold the system awake until the program closes. On its own thread: Windows
/// ties the request to the thread that made it, and D-Bus on Linux may be slow.
pub fn start(shared: Arc<Shared>, runtime: Handle) {
    let spawned = thread::Builder::new()
        .name("rustoke-awake".to_string())
        .spawn(move || {
            // Without a window there is nothing to look at, so the screen may turn off.
            let screen = !shared.config.headless;
            // Asked for apart, as a Linux desktop may support only one of them.
            let _system = request("เครื่อง", Builder::default().idle(true));
            let _screen = screen
                .then(|| request("หน้าจอ", Builder::default().display(true).idle(true)))
                .flatten();
            runtime.block_on(shared.shutdown.cancelled());
        });
    if let Err(e) = spawned {
        eprintln!("[awake] เริ่มเธรดกันเครื่อง sleep ไม่สำเร็จ: {e}");
    }
}

fn request(what: &str, options: &mut Builder) -> Option<KeepAwake> {
    options
        // In English, as macOS lists other scripts as blank.
        .reason("Karaoke is open")
        .app_name("Rustoke")
        .app_reverse_domain("io.github.teerut26.rustoke")
        .create()
        .inspect_err(|e| eprintln!("[awake] กัน{what} sleep ไม่ได้: {e}"))
        .ok()
}
