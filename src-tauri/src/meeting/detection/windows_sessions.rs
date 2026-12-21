//! Second source of the Windows probe: the audio sessions capturing from a
//! microphone, as the Windows audio engine (WASAPI) lists them. The capture
//! also uses the playback sessions to find the output device of a call
//! (`capture::endpoint`).
//!
//! The consent store alone is not enough: on some PCs Windows records no
//! usage times there at all, so nobody ever looks "in use". The sessions are
//! documented and tell what is capturing right now.
//!
//! A session names the process holding the stream. Apps built on WebView2
//! may capture from a `msedgewebview2.exe` child, which says nothing about the
//! app: [`Processes::mic_user`] walks up to the program hosting it.

// Off Windows, only the tests use the process logic.
#![cfg_attr(not(windows), allow(dead_code))]

use super::MicUser;
use std::collections::{HashMap, HashSet};

/// Runtime processes that capture on behalf of the app hosting them.
const WEBVIEW_EXE: &str = "msedgewebview2.exe";

/// Bound on the walk up the process tree: parent PIDs can be reused, so they
/// may form a cycle.
const MAX_ANCESTORS: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Process {
    /// Lowercase executable name.
    pub exe: String,
    pub parent: u32,
}

/// The running processes, by PID.
#[derive(Debug, Default)]
pub struct Processes(pub HashMap<u32, Process>);

impl Processes {
    /// A process running the executable `exe` (lowercase).
    pub fn pid_of(&self, exe: &str) -> Option<u32> {
        self.0
            .iter()
            .find(|(_, process)| process.exe == exe)
            .map(|(pid, _)| *pid)
    }

    /// The app process `pid` captures for: itself, or the program hosting it
    /// when it is a WebView2 process. `None` when it is no longer running.
    pub fn mic_user(&self, pid: u32) -> Option<MicUser> {
        let capturing = self.0.get(&pid)?;
        let (mut app_pid, mut app) = (pid, capturing);
        for _ in 0..MAX_ANCESTORS {
            if app.exe != WEBVIEW_EXE {
                break;
            }
            match self.0.get(&app.parent) {
                Some(parent) => (app_pid, app) = (app.parent, parent),
                None => break,
            }
        }
        // No host found: report the process itself, as an unknown app.
        if app.exe == WEBVIEW_EXE {
            (app_pid, app) = (pid, capturing);
        }
        let mut user = MicUser::new(app.exe.clone());
        user.pid = Some(app_pid);
        Some(user)
    }

    /// The apps capturing through the processes `pids`, each listed once.
    pub fn mic_users(&self, pids: &[u32]) -> Vec<MicUser> {
        let mut seen = HashSet::new();
        pids.iter()
            .filter_map(|&pid| self.mic_user(pid))
            .filter(|user| seen.insert(user.app_id.clone()))
            .collect()
    }
}

#[cfg(windows)]
pub use wasapi::{capturing_pids, rendering_sessions, running_processes};

#[cfg(windows)]
mod wasapi {
    use super::*;
    use anyhow::{Context, Result};
    use windows::core::Interface;
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::Media::Audio::{
        eCapture, eRender, AudioSessionStateActive, EDataFlow, IAudioSessionControl2,
        IAudioSessionManager2, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator,
        DEVICE_STATE_ACTIVE,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
        COINIT_MULTITHREADED,
    };
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };

    /// COM for the calling thread. Fails harmlessly on a thread already in
    /// another apartment, where COM is usable as it is.
    struct ComGuard(bool);

    impl ComGuard {
        fn init() -> Self {
            // SAFETY: balanced by the CoUninitialize of `drop` when it succeeds.
            Self(unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok())
        }
    }

    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.0 {
                // SAFETY: matches the successful CoInitializeEx of `init`.
                unsafe { CoUninitialize() };
            }
        }
    }

    /// An audio device and the processes with a running stream on it.
    #[derive(Debug)]
    pub struct EndpointSessions {
        /// WASAPI endpoint ID.
        pub endpoint_id: String,
        pub pids: Vec<u32>,
    }

    /// PIDs of the processes with a running stream on a microphone (any
    /// active input device, not only the default one).
    pub fn capturing_pids() -> Result<Vec<u32>> {
        let sessions = active_sessions(eCapture).context("cannot list the capture sessions")?;
        Ok(sessions.into_iter().flat_map(|s| s.pids).collect())
    }

    /// The active output devices, with the processes playing on each.
    pub fn rendering_sessions() -> Result<Vec<EndpointSessions>> {
        active_sessions(eRender).context("cannot list the playback sessions")
    }

    /// The active devices of one direction with their running sessions.
    fn active_sessions(flow: EDataFlow) -> Result<Vec<EndpointSessions>> {
        // Declared first, so dropped after every COM object below.
        let _com = ComGuard::init();
        // SAFETY: plain COM calls on interfaces owned by this function.
        unsafe {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                    .context("cannot create the audio device enumerator")?;
            let devices = enumerator
                .EnumAudioEndpoints(flow, DEVICE_STATE_ACTIVE)
                .context("cannot list the audio devices")?;
            let count = devices
                .GetCount()
                .context("cannot count the audio devices")?;

            let mut endpoints = Vec::new();
            let mut last_error = None;
            for i in 0..count {
                // One device failing (unplugged meanwhile, faulty driver)
                // must not hide the others.
                match devices.Item(i).and_then(|d| device_sessions(&d)) {
                    Ok(sessions) => endpoints.push(sessions),
                    Err(e) => {
                        log::trace!("Cannot list the sessions of audio device {i}: {e}");
                        last_error = Some(e);
                    }
                }
            }
            match last_error {
                Some(e) if endpoints.is_empty() => Err(e.into()),
                _ => Ok(endpoints),
            }
        }
    }

    /// The running sessions of `device`.
    ///
    /// # Safety
    /// COM must be usable on the calling thread.
    unsafe fn device_sessions(device: &IMMDevice) -> windows::core::Result<EndpointSessions> {
        let raw_id = device.GetId()?;
        let endpoint_id = raw_id.to_string();
        CoTaskMemFree(Some(raw_id.as_ptr() as *const _));
        let endpoint_id = endpoint_id?;

        let mut pids = Vec::new();
        let manager: IAudioSessionManager2 = device.Activate(CLSCTX_ALL, None)?;
        let sessions = manager.GetSessionEnumerator()?;
        for i in 0..sessions.GetCount()? {
            let session = sessions.GetSession(i)?;
            // Inactive sessions linger after a call: only a running stream
            // counts.
            if session.GetState()? != AudioSessionStateActive {
                continue;
            }
            let pid = session.cast::<IAudioSessionControl2>()?.GetProcessId()?;
            if pid != 0 {
                pids.push(pid);
            }
        }
        Ok(EndpointSessions { endpoint_id, pids })
    }

    pub fn running_processes() -> Result<Processes> {
        struct Snapshot(HANDLE);
        impl Drop for Snapshot {
            fn drop(&mut self) {
                // SAFETY: the handle came from CreateToolhelp32Snapshot and is
                // closed only here.
                unsafe {
                    let _ = CloseHandle(self.0);
                }
            }
        }

        // SAFETY: plain Win32 calls on a snapshot handle we own, with a
        // properly sized PROCESSENTRY32W.
        unsafe {
            let snapshot = Snapshot(
                CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)
                    .context("CreateToolhelp32Snapshot failed")?,
            );
            let mut entry = PROCESSENTRY32W {
                dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
                ..Default::default()
            };
            let mut processes = HashMap::new();
            let mut more = Process32FirstW(snapshot.0, &mut entry).is_ok();
            while more {
                let len = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                processes.insert(
                    entry.th32ProcessID,
                    Process {
                        exe: String::from_utf16_lossy(&entry.szExeFile[..len]).to_lowercase(),
                        parent: entry.th32ParentProcessID,
                    },
                );
                more = Process32NextW(snapshot.0, &mut entry).is_ok();
            }
            Ok(Processes(processes))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meeting::detection::catalog::{match_app, Platform};

    fn processes(list: &[(u32, &str, u32)]) -> Processes {
        Processes(
            list.iter()
                .map(|&(pid, exe, parent)| {
                    let exe = exe.to_string();
                    (pid, Process { exe, parent })
                })
                .collect(),
        )
    }

    #[test]
    fn a_session_is_attributed_to_its_process() {
        let running = processes(&[(10, "explorer.exe", 1), (20, "ms-teams.exe", 10)]);
        let user = running.mic_user(20).unwrap();
        assert_eq!(user.app_id, "ms-teams.exe");
        assert_eq!(user.pid, Some(20));
        assert_eq!(
            match_app(&user, Platform::Windows).map(|e| e.id),
            Some("teams")
        );
        // Gone since the sessions were listed.
        assert_eq!(running.mic_user(99), None);
    }

    #[test]
    fn a_webview_session_is_attributed_to_the_app_hosting_it() {
        // Teams → WebView2 browser process → its audio process.
        let running = processes(&[
            (10, "explorer.exe", 1),
            (20, "ms-teams.exe", 10),
            (30, "msedgewebview2.exe", 20),
            (31, "msedgewebview2.exe", 30),
        ]);
        let user = running.mic_user(31).unwrap();
        assert_eq!(user.app_id, "ms-teams.exe");
        assert_eq!(user.pid, Some(20));
    }

    #[test]
    fn only_webview_processes_are_attributed_to_their_parent() {
        // Started from Teams (a link, a shared file): not a Teams call.
        let running = processes(&[(20, "ms-teams.exe", 1), (40, "recorder.exe", 20)]);
        assert_eq!(running.mic_user(40).unwrap().app_id, "recorder.exe");
    }

    #[test]
    fn a_webview_without_a_known_host_is_reported_as_itself() {
        let orphan = processes(&[(30, "msedgewebview2.exe", 20)]);
        assert_eq!(orphan.mic_user(30).unwrap().app_id, "msedgewebview2.exe");
        // Reused PIDs can form a cycle: the walk still ends.
        let cycle = processes(&[(1, "msedgewebview2.exe", 2), (2, "msedgewebview2.exe", 1)]);
        let user = cycle.mic_user(1).unwrap();
        assert_eq!(user.app_id, "msedgewebview2.exe");
        assert_eq!(user.pid, Some(1));
    }

    #[test]
    fn an_app_with_several_sessions_is_listed_once() {
        let running = processes(&[
            (20, "ms-teams.exe", 1),
            (30, "msedgewebview2.exe", 20),
            (50, "zoom.exe", 1),
        ]);
        let ids: Vec<_> = running
            .mic_users(&[30, 20, 50, 50, 99])
            .into_iter()
            .map(|u| u.app_id)
            .collect();
        assert_eq!(ids, ["ms-teams.exe", "zoom.exe"]);
    }
}
