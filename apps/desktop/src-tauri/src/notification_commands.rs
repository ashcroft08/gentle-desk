//! The shared Gentle Shell notification policy commands
//! (notification-sounds T2): the Settings pane reads `notifications.json`,
//! changes its master switch, per-alert sound and bundled tone through the
//! atomic writer, tests one alert's configured sound, and the alerting path
//! asks for the native playback of its alert kind.
//!
//! Every command reads the file fresh (the same file Gentle Shell GPUI reads
//! and writes) so a change made in the terminal or over there is honored on
//! the next alert without a restart.

use std::path::Path;

use gentle_runtime::notifications::{
    Alert, AlertSound, BuiltInTone, Change, FileState, Policy, TestBlock,
};

use crate::contract::{
    NotificationAlert, NotificationBuiltInTone, NotificationPolicyState, NotificationSoundRow,
    NotificationSoundsView, NotificationTestOutcome, NotificationTestView, NotificationToneView,
};
use crate::notification_sound::{self, PlaybackError};
use crate::settings;

fn policy_file() -> Result<std::path::PathBuf, String> {
    settings::notifications_path()
        .ok_or_else(|| "the config home for notifications.json could not be resolved".to_owned())
}

fn alert_of(alert: NotificationAlert) -> Alert {
    match alert {
        NotificationAlert::Reply => Alert::Reply,
        NotificationAlert::NeedsYou => Alert::NeedsYou,
        NotificationAlert::Failure => Alert::Failure,
    }
}

fn built_in_of(tone: NotificationBuiltInTone) -> BuiltInTone {
    match tone {
        NotificationBuiltInTone::Success => BuiltInTone::Success,
        NotificationBuiltInTone::Error => BuiltInTone::Error,
        NotificationBuiltInTone::Attention => BuiltInTone::Attention,
    }
}

fn tone_view(sound: AlertSound) -> NotificationToneView {
    match sound {
        AlertSound::Off => NotificationToneView::Off,
        AlertSound::Custom => NotificationToneView::Custom,
        AlertSound::BuiltIn(BuiltInTone::Success) => NotificationToneView::Success,
        AlertSound::BuiltIn(BuiltInTone::Error) => NotificationToneView::Error,
        AlertSound::BuiltIn(BuiltInTone::Attention) => NotificationToneView::Attention,
    }
}

fn state_view(state: FileState) -> NotificationPolicyState {
    match state {
        FileState::Missing => NotificationPolicyState::Missing,
        FileState::Valid => NotificationPolicyState::Valid,
        FileState::Invalid => NotificationPolicyState::Invalid,
        FileState::Unreadable => NotificationPolicyState::Unreadable,
    }
}

/// What the Settings pane draws for one policy.
fn view_of(policy: &Policy) -> NotificationSoundsView {
    let rows = Alert::ALL
        .into_iter()
        .map(|alert| NotificationSoundRow {
            alert: match alert {
                Alert::Reply => NotificationAlert::Reply,
                Alert::NeedsYou => NotificationAlert::NeedsYou,
                Alert::Failure => NotificationAlert::Failure,
            },
            on: policy.sound(alert).is_some(),
            tone: tone_view(policy.alert_sound(alert)),
            custom: policy
                .sound(alert)
                .and_then(|sound| sound.strip_prefix("file:"))
                .and_then(|path| std::path::Path::new(path).file_name())
                .and_then(|name| name.to_str())
                .map(str::to_owned)
                .filter(|_| policy.alert_sound(alert) == AlertSound::Custom),
        })
        .collect();
    NotificationSoundsView {
        file: policy.file.display().to_string(),
        state: state_view(policy.state),
        enabled: policy.enabled(),
        rows,
    }
}

fn apply_at(path: &Path, change: Change) -> Result<NotificationSoundsView, String> {
    let policy = Policy::load(path.to_path_buf());
    policy
        .apply(change)
        .map_err(|error| format!("could not write {}: {error}", path.display()))?;
    Ok(view_of(&Policy::load(path.to_path_buf())))
}

fn apply(change: Change) -> Result<NotificationSoundsView, String> {
    let file = policy_file()?;
    apply_at(&file, change)
}

fn block_outcome(block: TestBlock) -> NotificationTestOutcome {
    match block {
        TestBlock::FileMissing => NotificationTestOutcome::FileMissing,
        TestBlock::FileInvalid => NotificationTestOutcome::FileInvalid,
        TestBlock::FileUnreadable => NotificationTestOutcome::FileUnreadable,
        TestBlock::SoundsOff => NotificationTestOutcome::SoundsOff,
        TestBlock::AlertOff => NotificationTestOutcome::AlertOff,
    }
}

fn test_at(path: &Path, alert: Alert) -> NotificationTestView {
    let policy = Policy::load(path.to_path_buf());
    if let Some(block) = policy.test_block(alert) {
        return NotificationTestView {
            played: false,
            outcome: block_outcome(block),
            detail: None,
        };
    }
    let sound = policy.sound(alert).unwrap_or_default().to_owned();
    match notification_sound::play(&sound) {
        Ok(()) => NotificationTestView {
            played: true,
            outcome: NotificationTestOutcome::Played,
            detail: None,
        },
        Err(error) => {
            let (outcome, detail) = match error {
                PlaybackError::Busy => (NotificationTestOutcome::Busy, None),
                PlaybackError::CacheUnavailable => {
                    (NotificationTestOutcome::CacheUnavailable, None)
                }
                PlaybackError::CacheWrite { dir, error } => (
                    NotificationTestOutcome::CacheWrite,
                    Some(format!("{}: {error}", dir.display())),
                ),
                PlaybackError::NoPlayer => (NotificationTestOutcome::NoPlayer, None),
                PlaybackError::Start(error) => (NotificationTestOutcome::StartFailed, Some(error)),
                PlaybackError::Exit { code, stderr } => {
                    let line = stderr.lines().map(str::trim).find(|l| !l.is_empty());
                    let detail = match (code, line) {
                        (Some(code), Some(line)) => format!("code {code}: {line}"),
                        (Some(code), None) => format!("code {code}"),
                        (None, Some(line)) => line.to_owned(),
                        (None, None) => "no exit code".to_owned(),
                    };
                    (NotificationTestOutcome::Exited, Some(detail))
                }
                PlaybackError::TimedOut => (NotificationTestOutcome::TimedOut, None),
                PlaybackError::Wait(error) => (NotificationTestOutcome::WaitFailed, Some(error)),
            };
            NotificationTestView {
                played: false,
                outcome,
                detail,
            }
        }
    }
}

/// The shared sound policy, read fresh from notifications.json.
#[tauri::command]
#[specta::specta]
pub fn notification_sounds() -> Result<NotificationSoundsView, String> {
    let file = policy_file()?;
    Ok(view_of(&Policy::load(file)))
}

/// Sets the shared master sounds switch.
#[tauri::command]
#[specta::specta]
pub fn set_notification_sounds_enabled(enabled: bool) -> Result<NotificationSoundsView, String> {
    apply(Change::Enabled(enabled))
}

/// Turns one alert's sound on or off (a custom file survives turning it back on).
#[tauri::command]
#[specta::specta]
pub fn set_notification_sounds_event(
    alert: NotificationAlert,
    on: bool,
) -> Result<NotificationSoundsView, String> {
    apply(Change::Event(alert_of(alert), on))
}

/// Replaces one alert's sound with a bundled tone.
#[tauri::command]
#[specta::specta]
pub fn set_notification_sounds_tone(
    alert: NotificationAlert,
    tone: NotificationBuiltInTone,
) -> Result<NotificationSoundsView, String> {
    apply(Change::Tone(alert_of(alert), built_in_of(tone)))
}

/// Asks the native file dialog for one WAV sound file and assigns it to `alert`
/// as a custom `file:` sound. A cancelled dialog changes nothing.
#[tauri::command]
#[specta::specta]
pub async fn choose_notification_sound(
    alert: NotificationAlert,
    title: String,
    bridge: tauri::State<'_, crate::commands::Bridge>,
) -> Result<NotificationSoundsView, String> {
    let file = policy_file()?;
    let picker = bridge.inner().file_picker();
    let picked = tauri::async_runtime::spawn_blocking(move || picker.pick_sound(&title))
        .await
        .map_err(|error| format!("the file dialog could not run: {error}"))?;
    let Some(path) = picked else {
        return Ok(view_of(&Policy::load(file)));
    };
    let sound = gentle_runtime::notifications::file_sound(&path.to_string_lossy())?;
    apply_at(&file, Change::Sound(alert_of(alert), sound))
}

/// Plays one alert's configured sound under the policy's own gates and reports
/// the outcome (Settings' per-alert Test button).
#[tauri::command]
#[specta::specta]
pub async fn test_notification_sound(alert: NotificationAlert) -> NotificationTestView {
    tauri::async_runtime::spawn_blocking(move || match policy_file() {
        Ok(file) => test_at(&file, alert_of(alert)),
        Err(reason) => NotificationTestView {
            played: false,
            outcome: NotificationTestOutcome::FileUnreadable,
            detail: Some(reason),
        },
    })
    .await
    .unwrap_or(NotificationTestView {
        played: false,
        outcome: NotificationTestOutcome::WaitFailed,
        detail: None,
    })
}

/// Plays the sound configured for one alert of a real gentle-desk alert, if the
/// shared policy allows it; returns at once (playback runs off the thread).
#[tauri::command]
#[specta::specta]
pub fn play_notification_sound(alert: NotificationAlert) {
    let Ok(file) = policy_file() else {
        return;
    };
    let policy = Policy::load(file);
    let alert = alert_of(alert);
    if !policy.plays(alert) {
        return;
    }
    if let Some(sound) = policy.sound(alert) {
        notification_sound::play_async(sound.to_owned());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gentle_runtime::notifications::SCHEMA;

    #[test]
    fn a_valid_policy_maps_rows_and_file_state() {
        let dir = tempfile::tempdir().expect("temp dir");
        let file = dir.path().join("notifications.json");
        let raw = format!(
            r#"{{"schema":"{SCHEMA}","enabled":true,"audio":{{"backend":"auto","minimumIntervalMs":1000,"coalesceWindowMs":300,"events":{{"agent.completed":"builtin:success","agent.attention":"file:C:\\s\\a.wav","agent.failed":null}}}}}}"#
        );
        std::fs::write(&file, raw).unwrap();
        let view = view_of(&Policy::load(file));
        assert_eq!(view.state, NotificationPolicyState::Valid);
        assert!(view.enabled);
        assert_eq!(view.rows.len(), 3);
        assert_eq!(view.rows[0].alert, NotificationAlert::Reply);
        assert!(view.rows[0].on);
        assert_eq!(view.rows[0].tone, NotificationToneView::Success);
        assert_eq!(view.rows[1].tone, NotificationToneView::Custom);
        assert_eq!(view.rows[1].custom.as_deref(), Some("a.wav"));
        assert!(!view.rows[2].on);
        assert_eq!(view.rows[2].tone, NotificationToneView::Off);
    }

    #[test]
    fn applying_a_change_writes_the_shared_file_and_returns_the_new_view() {
        let dir = tempfile::tempdir().expect("temp dir");
        let file = dir.path().join("notifications.json");
        let view = apply_at(&file, Change::Enabled(true)).expect("enabled");
        assert!(view.enabled);
        assert_eq!(view.state, NotificationPolicyState::Valid);
        let view = apply_at(&file, Change::Tone(Alert::Reply, BuiltInTone::Attention)).unwrap();
        assert_eq!(view.rows[0].tone, NotificationToneView::Attention);
        let view = apply_at(&file, Change::Event(Alert::Reply, false)).unwrap();
        assert!(!view.rows[0].on);
        assert_eq!(view.rows[0].tone, NotificationToneView::Off);
        let raw = std::fs::read_to_string(&file).unwrap();
        assert!(raw.ends_with('\n'));
        assert!(raw.contains(SCHEMA));
    }

    #[test]
    fn choosing_a_file_writes_a_custom_sound_and_names_it() {
        let dir = tempfile::tempdir().expect("temp dir");
        let file = dir.path().join("notifications.json");
        let sound_path = dir.path().join("my-song.wav");
        std::fs::write(&sound_path, b"RIFF").unwrap();
        apply_at(&file, Change::Enabled(true)).unwrap();
        let sound = gentle_runtime::notifications::file_sound(sound_path.to_str().unwrap())
            .expect("file sound");
        let view = apply_at(&file, Change::Sound(Alert::Reply, sound)).unwrap();
        assert_eq!(view.rows[0].tone, NotificationToneView::Custom);
        assert_eq!(view.rows[0].custom.as_deref(), Some("my-song.wav"));
        assert!(view.rows[0].on);
        assert!(Policy::load(file)
            .sound(Alert::Reply)
            .unwrap()
            .starts_with("file:"));
        assert!(gentle_runtime::notifications::file_sound("relative.wav").is_err());
        assert!(gentle_runtime::notifications::file_sound(
            dir.path().join("missing.wav").to_str().unwrap()
        )
        .is_err());
    }

    #[test]
    fn test_outcomes_name_the_blocking_reason_without_playing() {
        let dir = tempfile::tempdir().expect("temp dir");
        let file = dir.path().join("notifications.json");
        let view = test_at(&file, Alert::Reply);
        assert!(!view.played);
        assert_eq!(view.outcome, NotificationTestOutcome::FileMissing);

        apply_at(&file, Change::Enabled(false)).unwrap();
        let view = test_at(&file, Alert::Reply);
        assert_eq!(view.outcome, NotificationTestOutcome::SoundsOff);

        apply_at(&file, Change::Enabled(true)).unwrap();
        apply_at(&file, Change::Event(Alert::Reply, false)).unwrap();
        let view = test_at(&file, Alert::Reply);
        assert_eq!(view.outcome, NotificationTestOutcome::AlertOff);
    }
}
