//! Gentle Shell's notification policy (`<config home>/notifications.json`):
//! exact schema validation, the default preset, and the atomic write behind
//! `apply`. A file Gentle Shell would reject reads as the silent preset.

use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

pub const SCHEMA: &str = "gentle-shell.notifications/v1";
pub const FILE_NAME: &str = "notifications.json";

const EVENTS: [&str; 15] = [
    "session.started",
    "session.shutdown",
    "agent.started",
    "agent.completed",
    "agent.failed",
    "agent.cancelled",
    "agent.attention",
    "subagent.queued",
    "subagent.running",
    "subagent.waiting",
    "subagent.completed",
    "subagent.failed",
    "subagent.cancelled",
    "subagent.timed_out",
    "context.high",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alert {
    Reply,
    NeedsYou,
    Failure,
}

impl Alert {
    pub const ALL: [Alert; 3] = [Alert::Reply, Alert::NeedsYou, Alert::Failure];

    pub fn event(self) -> &'static str {
        match self {
            Alert::Reply => "agent.completed",
            Alert::NeedsYou => "agent.attention",
            Alert::Failure => "agent.failed",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuiltInTone {
    Success,
    Error,
    Attention,
}

impl BuiltInTone {
    pub const ALL: [BuiltInTone; 3] = [
        BuiltInTone::Success,
        BuiltInTone::Error,
        BuiltInTone::Attention,
    ];

    pub fn sound(self) -> &'static str {
        match self {
            BuiltInTone::Success => "builtin:success",
            BuiltInTone::Error => "builtin:error",
            BuiltInTone::Attention => "builtin:attention",
        }
    }

    pub fn from_sound(sound: &str) -> Option<Self> {
        match sound {
            "builtin:success" => Some(BuiltInTone::Success),
            "builtin:error" => Some(BuiltInTone::Error),
            "builtin:attention" => Some(BuiltInTone::Attention),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlertSound {
    Off,
    BuiltIn(BuiltInTone),
    Custom,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    Enabled(bool),
    Event(Alert, bool),
    Tone(Alert, BuiltInTone),
    /// A `file:<absolute path>` sound chosen by the user (already validated
    /// through [`file_sound`]).
    Sound(Alert, String),
}

/// Builds and validates a `file:` sound from a picked absolute path: the
/// schema's path rules plus the file must exist on disk.
pub fn file_sound(path: &str) -> Result<String, String> {
    let sound = format!("file:{path}");
    if !valid_sound(&Value::String(sound.clone()), cfg!(windows)) {
        return Err("the sound must be an absolute file path".to_owned());
    }
    if !std::path::Path::new(path).is_file() {
        return Err("the selected sound file does not exist".to_owned());
    }
    Ok(sound)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileState {
    Missing,
    Valid,
    Invalid,
    Unreadable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TestBlock {
    FileMissing,
    FileInvalid,
    FileUnreadable,
    SoundsOff,
    AlertOff,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Policy {
    pub file: PathBuf,
    pub state: FileState,
    pub value: Value,
}

fn priority(event: &str) -> u8 {
    if event.ends_with(".failed") || event.ends_with(".timed_out") {
        3
    } else if event == "agent.attention" || event == "context.high" {
        2
    } else if event.ends_with(".completed") {
        1
    } else {
        0
    }
}

fn preset_sound(event: &str) -> Value {
    match priority(event) {
        3 => "builtin:error".into(),
        2 => "builtin:attention".into(),
        1 => "builtin:success".into(),
        _ => Value::Null,
    }
}

pub fn default_file() -> Value {
    let events: Map<String, Value> = EVENTS
        .iter()
        .map(|e| ((*e).to_string(), preset_sound(e)))
        .collect();
    json!({
        "schema": SCHEMA,
        "enabled": false,
        "audio": {
            "backend": "auto",
            "minimumIntervalMs": 1000,
            "coalesceWindowMs": 300,
            "events": events,
        }
    })
}

fn keys_match(map: &Map<String, Value>, keys: &[&str]) -> bool {
    map.len() == keys.len() && keys.iter().all(|k| map.contains_key(*k))
}

fn integer_within(value: &Value, min: f64, max: f64) -> bool {
    value
        .as_f64()
        .is_some_and(|n| n.fract() == 0. && (min..=max).contains(&n))
}

fn unsafe_path(path: &str) -> bool {
    if path
        .chars()
        .any(|c| c.is_ascii_control() || c == '$' || c == '`')
    {
        return true;
    }
    let percents: Vec<usize> = path.match_indices('%').map(|(i, _)| i).collect();
    percents.windows(2).any(|w| w[1] > w[0] + 1)
}

fn valid_sound(value: &Value, windows: bool) -> bool {
    let Some(sound) = value.as_str() else {
        return value.is_null();
    };
    if sound.starts_with("builtin:") {
        return BuiltInTone::from_sound(sound).is_some();
    }
    let Some(path) = sound.strip_prefix("file:") else {
        return false;
    };
    if path.is_empty() || unsafe_path(path) || path.contains("://") {
        return false;
    }
    if windows {
        let b = path.as_bytes();
        b.len() >= 3
            && b[0].is_ascii_alphabetic()
            && b[1] == b':'
            && (b[2] == b'\\' || b[2] == b'/')
            && !path[2..].contains(':')
    } else {
        path.starts_with('/') && !path.starts_with("//")
    }
}

pub fn parse(raw: &str, windows: bool) -> Option<Value> {
    validate(serde_json::from_str(raw).ok()?, windows)
}

fn validate(value: Value, windows: bool) -> Option<Value> {
    let root = value.as_object()?;
    if root.get("schema").and_then(Value::as_str) != Some(SCHEMA)
        || !keys_match(root, &["schema", "enabled", "audio"])
        || !root["enabled"].is_boolean()
    {
        return None;
    }
    let audio = root["audio"].as_object()?;
    if !keys_match(
        audio,
        &["backend", "minimumIntervalMs", "coalesceWindowMs", "events"],
    ) || audio["backend"] != "auto"
        || !integer_within(&audio["minimumIntervalMs"], 0., 60_000.)
        || !integer_within(&audio["coalesceWindowMs"], 0., 2_000.)
    {
        return None;
    }
    let events = audio["events"].as_object()?;
    events
        .iter()
        .all(|(event, sound)| EVENTS.contains(&event.as_str()) && valid_sound(sound, windows))
        .then_some(value)
}

impl Policy {
    pub fn load(file: PathBuf) -> Self {
        let read = std::fs::read_to_string(&file);
        Self::from_read(file, read)
    }

    pub fn from_read(file: PathBuf, read: std::io::Result<String>) -> Self {
        Self::from_read_on(cfg!(windows), file, read)
    }

    fn from_read_on(on_windows: bool, file: PathBuf, read: std::io::Result<String>) -> Self {
        let (state, value) = match read {
            Ok(raw) => match parse(&raw, on_windows) {
                Some(value) => (FileState::Valid, value),
                None => (FileState::Invalid, default_file()),
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                (FileState::Missing, default_file())
            }
            Err(_) => (FileState::Unreadable, default_file()),
        };
        Self { file, state, value }
    }

    pub fn enabled(&self) -> bool {
        self.value["enabled"].as_bool().unwrap_or(false)
    }

    pub fn sound(&self, alert: Alert) -> Option<&str> {
        self.value["audio"]["events"][alert.event()].as_str()
    }

    pub fn plays(&self, alert: Alert) -> bool {
        self.enabled() && self.sound(alert).is_some()
    }

    pub fn alert_sound(&self, alert: Alert) -> AlertSound {
        match self.sound(alert) {
            None => AlertSound::Off,
            Some(sound) => BuiltInTone::from_sound(sound)
                .map(AlertSound::BuiltIn)
                .unwrap_or(AlertSound::Custom),
        }
    }

    pub fn test_block(&self, alert: Alert) -> Option<TestBlock> {
        match self.state {
            FileState::Missing => return Some(TestBlock::FileMissing),
            FileState::Invalid => return Some(TestBlock::FileInvalid),
            FileState::Unreadable => return Some(TestBlock::FileUnreadable),
            FileState::Valid => {}
        }
        if !self.enabled() {
            return Some(TestBlock::SoundsOff);
        }
        self.sound(alert).is_none().then_some(TestBlock::AlertOff)
    }

    pub fn changed(&self, change: Change) -> Value {
        let mut value = match self.state {
            FileState::Valid => self.value.clone(),
            _ => default_file(),
        };
        match change {
            Change::Enabled(on) => value["enabled"] = on.into(),
            Change::Event(alert, on) => {
                let event = alert.event();
                value["audio"]["events"][event] = if on {
                    match self.sound(alert) {
                        Some(sound) if self.state == FileState::Valid => sound.into(),
                        _ => preset_sound(event),
                    }
                } else {
                    Value::Null
                };
            }
            Change::Tone(alert, tone) => {
                value["audio"]["events"][alert.event()] = tone.sound().into();
            }
            Change::Sound(alert, sound) => {
                if valid_sound(&Value::String(sound.clone()), cfg!(windows)) {
                    value["audio"]["events"][alert.event()] = sound.into();
                }
            }
        }
        value
    }

    pub fn apply(&self, change: Change) -> std::io::Result<Value> {
        let value = self.changed(change);
        write_file(&self.file, &value)?;
        Ok(value)
    }
}

fn write_file(path: &Path, value: &Value) -> std::io::Result<()> {
    let dir = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    std::fs::create_dir_all(dir)?;
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(FILE_NAME);
    let temp = dir.join(format!("{name}.{}-{nanos}.tmp", std::process::id()));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let written = (|| {
        use std::io::Write as _;
        let mut file = options.open(&temp)?;
        file.write_all(format!("{value}\n").as_bytes())?;
        file.sync_all()?;
        std::fs::rename(&temp, path)
    })();
    if written.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    written
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sound_file(name: &str) -> String {
        if cfg!(windows) {
            format!("file:C:\\s\\{name}")
        } else {
            format!("file:/s/{name}")
        }
    }

    fn file_with(enabled: bool, events: Value) -> String {
        json!({
            "schema": SCHEMA,
            "enabled": enabled,
            "audio": {
                "backend": "auto",
                "minimumIntervalMs": 1000,
                "coalesceWindowMs": 300,
                "events": events,
            }
        })
        .to_string()
    }

    fn policy_of(raw: &str) -> Policy {
        Policy::from_read(PathBuf::from("notifications.json"), Ok(raw.to_string()))
    }

    #[test]
    fn default_file_validates_and_round_trips() {
        let value = default_file();
        assert_eq!(
            parse(&value.to_string(), cfg!(windows)),
            Some(value.clone())
        );
        assert_eq!(value["schema"], SCHEMA);
        assert_eq!(value["enabled"], false);
        assert_eq!(value["audio"]["backend"], "auto");
        assert_eq!(value["audio"]["minimumIntervalMs"], 1000);
        assert_eq!(value["audio"]["coalesceWindowMs"], 300);
        let events = value["audio"]["events"].as_object().unwrap();
        assert_eq!(events.len(), 15);
        assert_eq!(events["agent.failed"], "builtin:error");
        assert_eq!(events["subagent.timed_out"], "builtin:error");
        assert_eq!(events["agent.attention"], "builtin:attention");
        assert_eq!(events["context.high"], "builtin:attention");
        assert_eq!(events["agent.completed"], "builtin:success");
        assert_eq!(events["agent.started"], Value::Null);
        assert_eq!(events["session.started"], Value::Null);
    }

    #[test]
    fn realistic_user_file_parses_and_plays() {
        let done = sound_file("done.wav");
        let raw = file_with(
            true,
            json!({
                "agent.completed": done,
                "agent.attention": "builtin:attention",
                "agent.failed": "builtin:error",
                "context.high": null,
            }),
        );
        let p = policy_of(&raw);
        assert_eq!(p.state, FileState::Valid);
        assert!(p.enabled());
        assert_eq!(p.sound(Alert::Reply), Some(done.as_str()));
        assert_eq!(p.alert_sound(Alert::Reply), AlertSound::Custom);
        assert_eq!(
            p.alert_sound(Alert::NeedsYou),
            AlertSound::BuiltIn(BuiltInTone::Attention)
        );
        assert_eq!(
            p.alert_sound(Alert::Failure),
            AlertSound::BuiltIn(BuiltInTone::Error)
        );
        assert!(Alert::ALL.iter().all(|a| p.plays(*a)));
        assert_eq!(p.test_block(Alert::Reply), None);
    }

    #[test]
    fn invalid_files_are_rejected() {
        let bad = [
            "not json".to_string(),
            "[]".to_string(),
            file_with(true, json!({ "agent.bogus": null })),
            file_with(true, json!({ "agent.completed": "builtin:nope" })),
            file_with(true, json!({ "agent.completed": "file:relative.wav" })),
            file_with(true, json!({ "agent.completed": "file:/a/$HOME.wav" })),
            file_with(true, json!({ "agent.completed": "file://host/x.wav" })),
            file_with(true, json!({ "agent.completed": "file:/%USER%/x.wav" })),
            file_with(true, json!({ "agent.completed": "file:\u{1}x.wav" })),
            r#"{"schema":"other","enabled":true,"audio":{"backend":"auto","minimumIntervalMs":1000,"coalesceWindowMs":300,"events":{}}}"#.into(),
            r#"{"schema":"gentle-shell.notifications/v1","enabled":true,"extra":1,"audio":{"backend":"auto","minimumIntervalMs":1000,"coalesceWindowMs":300,"events":{}}}"#.into(),
            r#"{"schema":"gentle-shell.notifications/v1","enabled":true,"audio":{"backend":"auto","minimumIntervalMs":1000.5,"coalesceWindowMs":300,"events":{}}}"#.into(),
            r#"{"schema":"gentle-shell.notifications/v1","enabled":true,"audio":{"backend":"auto","minimumIntervalMs":60001,"coalesceWindowMs":300,"events":{}}}"#.into(),
            r#"{"schema":"gentle-shell.notifications/v1","enabled":true,"audio":{"backend":"auto","minimumIntervalMs":1000,"coalesceWindowMs":2001,"events":{}}}"#.into(),
            r#"{"schema":"gentle-shell.notifications/v1","enabled":"yes","audio":{"backend":"auto","minimumIntervalMs":1000,"coalesceWindowMs":300,"events":{}}}"#.into(),
        ];
        for raw in bad {
            assert!(parse(&raw, cfg!(windows)).is_none(), "{raw}");
            let p = policy_of(&raw);
            assert_eq!(p.state, FileState::Invalid, "{raw}");
            assert_eq!(p.value, default_file());
            assert!(!p.enabled());
        }
    }

    #[test]
    fn sound_paths_follow_the_owning_system() {
        assert!(valid_sound(&json!("file:C:\\Sounds\\a.wav"), true));
        assert!(valid_sound(&json!("file:d:/a.wav"), true));
        assert!(valid_sound(&json!("file:/a.wav"), false));
        assert!(valid_sound(&json!("file:/100%.wav"), false));
        assert!(!valid_sound(&json!("file:/a.wav"), true));
        assert!(!valid_sound(&json!("file:C:a.wav"), true));
        assert!(!valid_sound(&json!("file:C:\\a:b.wav"), true));
        assert!(!valid_sound(&json!("file://a.wav"), false));
        assert!(!valid_sound(&json!("file:/a/`b.wav"), false));
        assert!(!valid_sound(&json!("builtin:other"), true));
        assert!(valid_sound(&Value::Null, false));
    }

    #[test]
    fn states_and_test_block_are_reported() {
        for (state, read, expected) in [
            (
                FileState::Missing,
                Err(std::io::ErrorKind::NotFound.into()),
                TestBlock::FileMissing,
            ),
            (
                FileState::Invalid,
                Ok("not json".into()),
                TestBlock::FileInvalid,
            ),
            (
                FileState::Unreadable,
                Err(std::io::ErrorKind::PermissionDenied.into()),
                TestBlock::FileUnreadable,
            ),
        ] {
            let p = Policy::from_read(PathBuf::from("notifications.json"), read);
            assert_eq!(p.state, state);
            assert!(!p.enabled());
            for alert in Alert::ALL {
                assert_eq!(p.test_block(alert), Some(expected));
            }
        }
        let off = policy_of(&file_with(false, json!({})));
        assert_eq!(off.test_block(Alert::Reply), Some(TestBlock::SoundsOff));
        let empty = policy_of(&file_with(true, json!({})));
        for alert in Alert::ALL {
            assert_eq!(empty.test_block(alert), Some(TestBlock::AlertOff));
        }
        let partial = policy_of(&file_with(
            true,
            json!({ "agent.completed": "builtin:success" }),
        ));
        assert_eq!(partial.test_block(Alert::Reply), None);
        assert_eq!(
            partial.test_block(Alert::NeedsYou),
            Some(TestBlock::AlertOff)
        );
        assert!(partial.plays(Alert::Reply));
        assert!(!partial.plays(Alert::NeedsYou));
        let muted = policy_of(&file_with(true, json!({ "agent.completed": null })));
        assert_eq!(muted.alert_sound(Alert::Reply), AlertSound::Off);
        assert!(!muted.plays(Alert::Reply));
        assert_eq!(muted.test_block(Alert::Reply), Some(TestBlock::AlertOff));
    }

    #[test]
    fn changed_preserves_other_events_and_file_sounds() {
        let raw = file_with(
            true,
            json!({
                "agent.completed": sound_file("done.wav"),
                "agent.attention": "builtin:attention",
                "agent.failed": "builtin:error",
                "subagent.failed": "builtin:error",
                "context.high": null,
            }),
        );
        let p = policy_of(&raw);
        let off = p.changed(Change::Event(Alert::Reply, false));
        assert_eq!(off["audio"]["events"]["agent.completed"], Value::Null);
        assert_eq!(off["audio"]["events"]["subagent.failed"], "builtin:error");
        assert_eq!(
            off["audio"]["events"]["agent.attention"],
            "builtin:attention"
        );
        let on = p.changed(Change::Event(Alert::Reply, true));
        assert_eq!(
            on["audio"]["events"]["agent.completed"],
            sound_file("done.wav")
        );
        let kept_builtin = p.changed(Change::Event(Alert::NeedsYou, true));
        assert_eq!(
            kept_builtin["audio"]["events"]["agent.attention"],
            "builtin:attention"
        );
        let missing_to_preset = policy_of(&file_with(
            true,
            json!({ "agent.completed": "builtin:success" }),
        ))
        .changed(Change::Event(Alert::NeedsYou, true));
        assert_eq!(
            missing_to_preset["audio"]["events"]["agent.attention"],
            "builtin:attention"
        );
        for value in [&off, &on, &kept_builtin, &missing_to_preset] {
            assert!(parse(&value.to_string(), cfg!(windows)).is_some());
        }

        let tone = p.changed(Change::Tone(Alert::Reply, BuiltInTone::Success));
        assert_eq!(
            tone["audio"]["events"]["agent.completed"],
            "builtin:success"
        );
        assert_eq!(tone["audio"]["events"]["subagent.failed"], "builtin:error");
        assert_eq!(
            tone["audio"]["events"]["agent.attention"],
            "builtin:attention"
        );
        let disabled = p.changed(Change::Enabled(false));
        assert_eq!(disabled["enabled"], false);
        assert_eq!(
            disabled["audio"]["events"]["agent.completed"],
            sound_file("done.wav")
        );
        assert_eq!(disabled["audio"]["events"]["agent.failed"], "builtin:error");

        let replaced = policy_of("{").changed(Change::Enabled(true));
        let mut expected = default_file();
        expected["enabled"] = true.into();
        assert_eq!(replaced, expected);
        let replaced_tone =
            policy_of("{").changed(Change::Tone(Alert::NeedsYou, BuiltInTone::Error));
        assert_eq!(
            replaced_tone["audio"]["events"]["agent.attention"],
            "builtin:error"
        );
        assert!(parse(&replaced_tone.to_string(), cfg!(windows)).is_some());
    }

    #[test]
    fn apply_writes_one_line_and_load_reads_it_back() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("nested").join(FILE_NAME);
        let missing = Policy::load(file.clone());
        assert_eq!(missing.state, FileState::Missing);
        let written = missing.apply(Change::Enabled(true)).unwrap();
        let raw = std::fs::read_to_string(&file).unwrap();
        assert!(raw.ends_with('\n') && !raw.trim_end().contains('\n'));
        assert!(raw.contains(SCHEMA));
        assert_eq!(parse(&raw, cfg!(windows)), Some(written.clone()));
        assert_eq!(
            std::fs::read_dir(file.parent().unwrap()).unwrap().count(),
            1
        );

        let loaded = Policy::load(file.clone());
        assert_eq!(loaded.state, FileState::Valid);
        assert!(loaded.enabled());
        assert_eq!(loaded.value, written);

        let toned = loaded
            .apply(Change::Tone(Alert::Reply, BuiltInTone::Attention))
            .unwrap();
        assert_eq!(
            toned["audio"]["events"]["agent.completed"],
            "builtin:attention"
        );
        let reloaded = Policy::load(file);
        assert_eq!(reloaded.state, FileState::Valid);
        assert_eq!(
            reloaded.alert_sound(Alert::Reply),
            AlertSound::BuiltIn(BuiltInTone::Attention)
        );
    }
}
