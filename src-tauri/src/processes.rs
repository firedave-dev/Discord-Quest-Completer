//! Finds and closes the simulations that are running.
//!
//! A simulation has the same file name as the real game: closing every `javaw.exe`
//! would also close the real Minecraft. Programs are therefore recognised by the
//! full path of their file, never by its name alone.

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};

use windows::core::{Owned, PWSTR};
use windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, TerminateProcess, WaitForSingleObject,
    PROCESS_ACCESS_RIGHTS, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
};

/// Time given to Windows to close a program, in milliseconds.
const CLOSE_TIMEOUT_MS: u32 = 3000;

/// Identifiers of all the programs running on the computer.
fn process_ids() -> windows::core::Result<Vec<u32>> {
    let mut entry = PROCESSENTRY32W {
        dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    let mut ids = Vec::new();

    // `Owned` closes the handle when it is no longer used.
    unsafe {
        let snapshot = Owned::new(CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)?);
        Process32FirstW(*snapshot, &mut entry)?;
        loop {
            ids.push(entry.th32ProcessID);
            if Process32NextW(*snapshot, &mut entry).is_err() {
                break;
            }
        }
    }

    Ok(ids)
}

fn open_process(id: u32, rights: PROCESS_ACCESS_RIGHTS) -> windows::core::Result<Owned<HANDLE>> {
    unsafe { OpenProcess(rights, false, id).map(|handle| Owned::new(handle)) }
}

/// Full path of the file a program was started from.
fn executable_path(process: &Owned<HANDLE>) -> Option<PathBuf> {
    let mut buffer = vec![0u16; 32_768]; // Longest path Windows accepts
    let mut length = buffer.len() as u32;
    unsafe {
        QueryFullProcessImageNameW(
            **process,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &mut length,
        )
        .ok()?;
    }
    Some(OsString::from_wide(&buffer[..length as usize]).into())
}

/// Running programs whose file is inside `folder`.
///
/// The same folder can be written in several ways (short names, links, upper or
/// lower case). `canonicalize` gives its only real path, so that two paths can be
/// compared.
///
/// Programs that Windows does not let us inspect are ignored: they belong to the
/// system or to another user, so they are not simulations.
fn running_in(folder: &Path) -> Vec<(u32, Owned<HANDLE>, PathBuf)> {
    let Ok(folder) = folder.canonicalize() else {
        return Vec::new(); // The folder does not exist: nothing was started from it.
    };

    process_ids()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|id| {
            let process = open_process(id, PROCESS_QUERY_LIMITED_INFORMATION).ok()?;
            let file = executable_path(&process)?.canonicalize().ok()?;
            file.starts_with(&folder).then_some((id, process, file))
        })
        .collect()
}

/// Files of the programs running from `folder`, relative to it and written with `/`.
pub fn list_running(folder: &Path) -> Vec<String> {
    let Ok(root) = folder.canonicalize() else {
        return Vec::new();
    };

    running_in(folder)
        .into_iter()
        .filter_map(|(_, _, file)| {
            let relative = file.strip_prefix(&root).ok()?;
            Some(relative.to_string_lossy().replace('\\', "/"))
        })
        .collect()
}

/// Tells whether a program was started from this exact file.
pub fn is_running(file: &Path) -> bool {
    // `running_in` also accepts a file: it is then the only possible match.
    !running_in(file).is_empty()
}

/// Closes the programs started from this exact file, and only those.
///
/// Returns `false` if there were none, for example because the user had already
/// closed the window.
pub fn stop(file: &Path) -> Result<bool, String> {
    let running = running_in(file);

    // `_process` keeps the program identified until the end of the loop. Without
    // it, Windows could give the same identifier to another program in the meantime.
    for (id, _process, _) in &running {
        let process = open_process(*id, PROCESS_TERMINATE | PROCESS_SYNCHRONIZE)
            .map_err(|e| format!("Failed to open process {id}: {e}"))?;
        unsafe {
            TerminateProcess(*process, 0)
                .map_err(|e| format!("Failed to stop process {id}: {e}"))?;
            if WaitForSingleObject(*process, CLOSE_TIMEOUT_MS) != WAIT_OBJECT_0 {
                return Err(format!("Process {id} did not stop in time"));
            }
        }
    }

    Ok(!running.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::{Child, Command, Stdio};

    /// Two copies of the same program, in two folders, with the same file name:
    /// one plays the part of the simulation, the other the real game.
    struct TwoPrograms {
        root: PathBuf,
        simulation: Child,
        real_game: Child,
    }

    impl TwoPrograms {
        fn start(name: &str) -> Self {
            let root = std::env::temp_dir().join(format!("dqc-{name}-{}", std::process::id()));
            let start = |folder: &str| {
                let file = root.join(folder).join("game.exe");
                std::fs::create_dir_all(file.parent().unwrap()).unwrap();
                // `ping` is present on every Windows and runs until it is stopped.
                std::fs::copy(r"C:\Windows\System32\PING.EXE", &file).unwrap();
                Command::new(&file)
                    .args(["-t", "127.0.0.1"])
                    .stdout(Stdio::null())
                    .spawn()
                    .unwrap()
            };
            let (simulation, real_game) = (start("games/1/bin"), start("real"));
            Self { root, simulation, real_game }
        }

        fn simulation_file(&self) -> PathBuf {
            self.root.join("games/1/bin/game.exe")
        }
    }

    impl Drop for TwoPrograms {
        fn drop(&mut self) {
            let _ = self.simulation.kill();
            let _ = self.real_game.kill();
            let _ = self.simulation.wait();
            let _ = self.real_game.wait();
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn stops_the_simulation_and_not_the_real_game() {
        let mut programs = TwoPrograms::start("stop");
        let file = programs.simulation_file();

        assert!(is_running(&file));
        assert_eq!(stop(&file), Ok(true));

        assert!(programs.simulation.try_wait().unwrap().is_some(), "still running");
        assert!(programs.real_game.try_wait().unwrap().is_none(), "real game closed");
        assert!(!is_running(&file));
    }

    #[test]
    fn stopping_a_closed_simulation_is_not_an_error() {
        let mut programs = TwoPrograms::start("closed");
        programs.simulation.kill().unwrap();
        programs.simulation.wait().unwrap();

        assert_eq!(stop(&programs.simulation_file()), Ok(false));
        assert_eq!(stop(Path::new(r"C:\does\not\exist.exe")), Ok(false));
    }

    #[test]
    fn lists_only_the_programs_of_the_folder() {
        let programs = TwoPrograms::start("list");
        assert_eq!(list_running(&programs.root.join("games")), ["1/bin/game.exe"]);
    }
}
