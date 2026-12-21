// Adapted from fly-on-the-wall (MIT) — https://github.com/swarnavspujari/fly-on-the-wall/blob/5f6f56d3ed86b835ab2f1598c8ff444ed5d1bd93/crates/fly-audio/src/win_volume.rs
//
//! Windows-only: read the master volume + mute of the recorded output device.
//!
//! Loopback records what the system actually plays — if the output is muted
//! or at 0 %, the system track may be silence and the user only finds out
//! after the meeting. The capture thread polls this to raise
//! `CaptureWarning::OutputMuted` while recording.

use windows::core::HSTRING;
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};

/// `(volume_scalar 0..1, muted)` of an output device, or `None` if anything
/// in the COM chain fails (device gone, service down, …). The calling thread
/// must have initialized COM.
fn output_volume(endpoint_id: &str) -> Option<(f32, bool)> {
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let device = enumerator.GetDevice(&HSTRING::from(endpoint_id)).ok()?;
        let volume: IAudioEndpointVolume = device.Activate(CLSCTX_ALL, None).ok()?;
        let scalar = volume.GetMasterVolumeLevelScalar().ok()?;
        let muted = volume.GetMute().ok()?.as_bool();
        Some((scalar, muted))
    }
}

/// Whether an output device is effectively silent (muted or below 1 %).
pub fn output_muted(endpoint_id: &str) -> bool {
    matches!(output_volume(endpoint_id), Some((volume, muted)) if muted || volume < 0.01)
}
