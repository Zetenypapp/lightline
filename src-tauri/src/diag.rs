//! Memory log: once a minute, the process memory and what the window last reported, to
//! %APPDATA%\\com.lightline.app\\diag.log (rolled over at 256 KB). Runs on its own thread, so it keeps
//! logging even when the window stops drawing (minimised, behind a game).

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Memory the process has committed (private bytes), in MB.
pub fn mem_mb() -> u64 {
    use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows::Win32::System::Threading::GetCurrentProcess;
    let mut c = PROCESS_MEMORY_COUNTERS { cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32, ..Default::default() };
    unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) }.map_or(0, |_| c.PagefileUsage as u64 / (1 << 20))
}

/// What the window writes each frame: (its state as text, when it last ran).
pub type State = Arc<Mutex<(String, Instant)>>;

pub fn start() -> State {
    let st: State = Arc::new(Mutex::new((String::new(), Instant::now())));
    let s = st.clone();
    std::thread::spawn(move || {
        let Ok(dir) = std::env::var("APPDATA") else { return };
        let path = std::path::Path::new(&dir).join("com.lightline.app").join("diag.log");
        loop {
            std::thread::sleep(Duration::from_secs(60));
            let (text, at) = s.lock().unwrap().clone();
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
            let line = format!("{now} mem {} MB, window last drew {} s ago: {text}\n", mem_mb(), at.elapsed().as_secs());
            if std::fs::metadata(&path).is_ok_and(|m| m.len() > 256 * 1024) {
                let _ = std::fs::rename(&path, path.with_extension("old.log"));
            }
            use std::io::Write;
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
                let _ = f.write_all(line.as_bytes());
            }
        }
    });
    st
}

#[test]
fn mem_is_read() {
    assert!(mem_mb() > 0);
}
