//! Which output device the Windows system track records.
//!
//! Loopback records one output device (endpoint), and a call does not always
//! play on the default one: Teams has its own speaker setting, and Windows a
//! separate default for communications. So the capture goes where the call is,
//! and follows it when it moves.
//!
//! A single "everything but Trigo Whispr" stream exists (WASAPI process
//! loopback, `PROCESS_LOOPBACK_MODE_EXCLUDE_TARGET_PROCESS_TREE`) but must not
//! be used here: Windows leaves the communications streams out of it, which is
//! what the Teams desktop app plays its calls with. Only its ringtones were
//! recorded, without any error. See
//! <https://github.com/microsoft/windows-classic-samples/issues/414>.

// Off Windows, only the tests use the selection logic.
#![cfg_attr(not(windows), allow(dead_code))]

use crate::meeting::detection::catalog::is_own_app;
use crate::meeting::detection::MicUser;

/// What an endpoint is being used for, from least to most interesting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Activity {
    /// Nothing plays on it, except possibly Trigo Whispr.
    Idle,
    /// An app plays on it.
    Playing,
    /// An app that also uses the microphone plays on it: a call, most likely.
    InCall,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoint {
    /// WASAPI endpoint ID.
    pub id: String,
    pub activity: Activity,
}

/// The activity of an endpoint the apps `playing` render to, `on_mic` being
/// the apps using a microphone.
fn activity(playing: &[MicUser], on_mic: &[MicUser]) -> Activity {
    playing
        .iter()
        .filter(|app| !is_own_app(app))
        .map(|app| {
            if on_mic.iter().any(|user| user.app_id == app.app_id) {
                Activity::InCall
            } else {
                Activity::Playing
            }
        })
        .max()
        .unwrap_or(Activity::Idle)
}

/// The endpoint to record: the most active one. Between equals, the one
/// already recorded, then the default. When nothing plays, the default.
pub fn preferred<'a>(
    endpoints: &'a [Endpoint],
    default: Option<&'a str>,
    current: Option<&str>,
) -> Option<&'a str> {
    let most = endpoints.iter().map(|e| e.activity).max();
    let Some(most) = most.filter(|activity| *activity > Activity::Idle) else {
        return default;
    };
    let best = || {
        endpoints
            .iter()
            .filter(move |e| e.activity == most)
            .map(|e| e.id.as_str())
    };
    best()
        .find(|id| Some(*id) == current)
        .or_else(|| best().find(|id| Some(*id) == default))
        .or_else(|| best().next())
}

/// Decides when a running capture moves to another endpoint.
#[derive(Debug, Default)]
pub struct EndpointFollower {
    /// Preferred by the previous poll, but not switched to yet.
    pending: Option<String>,
}

impl EndpointFollower {
    /// The endpoint to switch to, if any. A call is followed at once, as its
    /// first words are at stake; anything else has to last two polls, so that
    /// a notification sound does not move the capture.
    pub fn poll(
        &mut self,
        endpoints: &[Endpoint],
        default: Option<&str>,
        current: &str,
    ) -> Option<String> {
        let target = preferred(endpoints, default, Some(current)).filter(|id| *id != current);
        let Some(target) = target else {
            self.pending = None;
            return None;
        };
        let in_call = endpoints
            .iter()
            .any(|e| e.id == target && e.activity == Activity::InCall);
        if in_call || self.pending.as_deref() == Some(target) {
            self.pending = None;
            Some(target.to_string())
        } else {
            self.pending = Some(target.to_string());
            None
        }
    }
}

/// The active output endpoints and what they are used for.
#[cfg(windows)]
pub fn list() -> anyhow::Result<Vec<Endpoint>> {
    use crate::meeting::detection::windows_sessions::{
        capturing_pids, rendering_sessions, running_processes,
    };

    let sessions = rendering_sessions()?;
    // Nothing plays: spare the process snapshot.
    if sessions.iter().all(|s| s.pids.is_empty()) {
        return Ok(sessions
            .into_iter()
            .map(|s| Endpoint {
                id: s.endpoint_id,
                activity: Activity::Idle,
            })
            .collect());
    }
    let processes = running_processes()?;
    let on_mic = match capturing_pids() {
        Ok(pids) => processes.mic_users(&pids),
        Err(e) => {
            log::debug!("meeting capture: cannot tell which apps are in a call: {e:#}");
            Vec::new()
        }
    };
    Ok(sessions
        .into_iter()
        .map(|s| Endpoint {
            activity: activity(&processes.mic_users(&s.pids), &on_mic),
            id: s.endpoint_id,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn endpoints(list: &[(&str, Activity)]) -> Vec<Endpoint> {
        list.iter()
            .map(|&(id, activity)| Endpoint {
                id: id.to_string(),
                activity,
            })
            .collect()
    }

    fn apps(ids: &[&str]) -> Vec<MicUser> {
        ids.iter().map(|id| MicUser::new(*id)).collect()
    }

    #[test]
    fn an_app_playing_and_using_the_microphone_is_in_a_call() {
        let on_mic = apps(&["ms-teams.exe", "trigo-whispr.exe"]);
        let of = |playing: &[&str]| activity(&apps(playing), &on_mic);
        assert_eq!(of(&["spotify.exe", "ms-teams.exe"]), Activity::InCall);
        assert_eq!(of(&["spotify.exe"]), Activity::Playing);
        assert_eq!(of(&[]), Activity::Idle);
        // We hold the microphone while recording: our own sounds are no call.
        assert_eq!(of(&["trigo-whispr.exe"]), Activity::Idle);
    }

    #[test]
    fn a_call_wins_over_the_default_device() {
        let list = endpoints(&[
            ("speakers", Activity::Playing),
            ("headset", Activity::InCall),
        ]);
        assert_eq!(preferred(&list, Some("speakers"), None), Some("headset"));
    }

    #[test]
    fn idle_endpoints_leave_the_default() {
        let list = endpoints(&[("headset", Activity::Idle), ("speakers", Activity::Idle)]);
        let pick = preferred(&list, Some("speakers"), Some("headset"));
        assert_eq!(pick, Some("speakers"));
        assert_eq!(preferred(&[], Some("speakers"), None), Some("speakers"));
        assert_eq!(preferred(&[], None, None), None);
    }

    #[test]
    fn between_equals_the_current_then_the_default_is_kept() {
        for activity in [Activity::Playing, Activity::InCall] {
            let list = endpoints(&[("a", activity), ("b", activity), ("c", activity)]);
            assert_eq!(preferred(&list, Some("b"), Some("c")), Some("c"));
            assert_eq!(preferred(&list, Some("b"), None), Some("b"));
            assert_eq!(preferred(&list, None, None), Some("a"));
        }
    }

    #[test]
    fn a_call_is_followed_at_once() {
        let mut follower = EndpointFollower::default();
        let list = endpoints(&[
            ("speakers", Activity::Playing),
            ("headset", Activity::InCall),
        ]);
        assert_eq!(
            follower.poll(&list, Some("speakers"), "speakers"),
            Some("headset".to_string())
        );
        assert_eq!(follower.poll(&list, Some("speakers"), "headset"), None);
    }

    #[test]
    fn other_changes_must_last_two_polls() {
        let mut follower = EndpointFollower::default();
        let quiet = endpoints(&[("speakers", Activity::Idle), ("headset", Activity::Idle)]);
        let beep = endpoints(&[("speakers", Activity::Idle), ("headset", Activity::Playing)]);
        let mut poll = |list: &[Endpoint]| follower.poll(list, Some("speakers"), "speakers");
        // A lone notification sound, twice.
        assert_eq!(poll(&beep), None);
        assert_eq!(poll(&quiet), None);
        assert_eq!(poll(&beep), None);
        // It goes on.
        assert_eq!(poll(&beep), Some("headset".to_string()));
    }

    #[test]
    fn a_new_default_device_is_followed_when_nothing_plays() {
        let mut follower = EndpointFollower::default();
        let list = endpoints(&[("speakers", Activity::Idle), ("headset", Activity::Idle)]);
        assert_eq!(follower.poll(&list, Some("headset"), "speakers"), None);
        assert_eq!(
            follower.poll(&list, Some("headset"), "speakers"),
            Some("headset".to_string())
        );
    }
}
