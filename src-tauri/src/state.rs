use sysinfo::System;
use std::sync::Mutex;

/// Managed Tauri state. All fields are Mutex-based so AppState is Send+Sync.
pub struct AppState {
    /// sysinfo sample pool for CPU/RAM when the engine is not providing telemetry.
    pub sys: Mutex<System>,
    /// PID of the seppia.exe we spawned (None = engine started externally or stopped).
    pub engine_pid: Mutex<Option<u32>>,
    /// PID of the aria2c.exe we spawned for the download manager.
    pub aria_pid: Mutex<Option<u32>>,
}