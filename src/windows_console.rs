use std::ptr::null_mut;

use windows_sys::Win32::System::Console::{
    FreeConsole, GetConsoleMode, GetConsoleProcessList, GetStdHandle, STD_ERROR_HANDLE,
    STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, SetStdHandle,
};

/// Closes the console window that Windows before 11 24H2 opens when the picker is
/// launched outside a terminal, e.g. from Explorer. Newer versions don't open it
/// because of `consoleAllocationPolicy` in `windows.manifest`.
pub fn free_own_console() {
    // SAFETY: Called during startup, before any application threads are started.
    unsafe {
        // A console shared with a shell has at least two processes attached.
        let mut pids = [0u32; 2];
        if GetConsoleProcessList(pids.as_mut_ptr(), pids.len() as u32) != 1 {
            return;
        }

        // Inherited pipes and files stay usable, so callers can still capture output.
        let console_handles = [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE].map(|kind| {
            let mut mode = 0;
            (kind, GetConsoleMode(GetStdHandle(kind), &mut mode) != 0)
        });

        FreeConsole();

        for (kind, is_console) in console_handles {
            if is_console {
                SetStdHandle(kind, null_mut());
            }
        }
    }
}
