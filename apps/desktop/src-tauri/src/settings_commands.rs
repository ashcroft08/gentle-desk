//! Data & backup commands (settings-improvements T1): open the config folder,
//! export the non-secret preferences as pretty JSON, and import them back.
//!
//! Export and import carry only the safe preferences the Data & backup section
//! lists: theme, font family and size, language, notifications mode, Terminal
//! preferences and Files / Editor preferences. Credentials, provider accounts,
//! the phone secret and Web Push flags, workspaces, window state and panel widths
//! never travel.
//!
//! Import validates the document strictly (kind, schema, field shapes, unknown
//! enum values and value ranges) before touching the config, applies only those
//! safe preferences in one config edit, persists through the same writer every
//! config change uses, and answers the updated slice.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use gentle_core::i18n::Language;
use gentle_runtime::app_config::{
    AppConfig, EditorPrefs, Font, FontSize, Notifications, TerminalPrefs, Theme,
    EDITOR_FONT_SIZE_MAX, EDITOR_FONT_SIZE_MIN, EDITOR_HIGHLIGHT_LIMIT_KB_MAX,
    EDITOR_HIGHLIGHT_LIMIT_KB_MIN, EDITOR_TAB_SIZES, TERMINAL_FONT_SIZE_MAX,
    TERMINAL_FONT_SIZE_MIN, TERMINAL_SCROLLBACK_MAX, TERMINAL_SCROLLBACK_MIN,
};

use crate::commands::Bridge;
use crate::contract::ViewState;

/// The document kind export writes and import requires.
pub const SETTINGS_KIND: &str = "gentle-desk-settings";
/// The only schema version this build writes and reads.
pub const SETTINGS_SCHEMA: u32 = 1;

/// The backup document: the schema tag plus the safe preferences and nothing
/// else. `deny_unknown_fields` keeps an import from smuggling anything else in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettingsFile {
    kind: String,
    schema: u32,
    theme: Theme,
    font: Font,
    font_size: FontSize,
    language: Option<Language>,
    notifications: Notifications,
    terminal: TerminalPrefs,
    editor: EditorPrefs,
}

/// The exported document for `config`, as pretty JSON.
pub fn export_settings_from(config: &AppConfig) -> Result<String, String> {
    let file = SettingsFile {
        kind: SETTINGS_KIND.to_owned(),
        schema: SETTINGS_SCHEMA,
        theme: config.theme,
        font: config.font,
        font_size: config.font_size,
        language: config.language,
        notifications: config.notifications,
        terminal: config.terminal,
        editor: config.editor,
    };
    serde_json::to_string_pretty(&file)
        .map_err(|error| format!("the settings could not be exported: {error}"))
}

/// A JSON value accepted only when no object in the document repeats a key.
///
/// `serde_json::Value` silently keeps the last duplicate key, so the strict
/// import rule (settings import and the phone's own route) must walk the text
/// with this guard first and refuse a repeated key anywhere in the document.
struct UniqueKeys;

impl<'de> serde::Deserialize<'de> for UniqueKeys {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct Visit;
        impl<'de> serde::de::Visitor<'de> for Visit {
            type Value = UniqueKeys;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a JSON value without duplicate object keys")
            }

            fn visit_bool<E>(self, _: bool) -> Result<UniqueKeys, E> {
                Ok(UniqueKeys)
            }

            fn visit_i64<E>(self, _: i64) -> Result<UniqueKeys, E> {
                Ok(UniqueKeys)
            }

            fn visit_u64<E>(self, _: u64) -> Result<UniqueKeys, E> {
                Ok(UniqueKeys)
            }

            fn visit_f64<E>(self, _: f64) -> Result<UniqueKeys, E> {
                Ok(UniqueKeys)
            }

            fn visit_str<E>(self, _: &str) -> Result<UniqueKeys, E> {
                Ok(UniqueKeys)
            }

            fn visit_unit<E>(self) -> Result<UniqueKeys, E> {
                Ok(UniqueKeys)
            }

            fn visit_none<E>(self) -> Result<UniqueKeys, E> {
                Ok(UniqueKeys)
            }

            fn visit_some<D>(self, deserializer: D) -> Result<UniqueKeys, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                serde::Deserialize::deserialize(deserializer)
            }

            fn visit_seq<A>(self, mut seq: A) -> Result<UniqueKeys, A::Error>
            where
                A: serde::de::SeqAccess<'de>,
            {
                while seq.next_element::<UniqueKeys>()?.is_some() {}
                Ok(UniqueKeys)
            }

            fn visit_map<A>(self, mut map: A) -> Result<UniqueKeys, A::Error>
            where
                A: serde::de::MapAccess<'de>,
            {
                let mut seen = std::collections::HashSet::new();
                while let Some(key) = map.next_key::<String>()? {
                    if !seen.insert(key) {
                        return Err(serde::de::Error::custom("a key appears more than once"));
                    }
                    let UniqueKeys = map.next_value::<UniqueKeys>()?;
                }
                Ok(UniqueKeys)
            }
        }
        deserializer.deserialize_any(Visit)
    }
}

/// Parses and validates an exported settings document, answering a clear reason
/// when it is not a schema-1 gentle-desk settings file.
pub(crate) fn parse_import(json: &str) -> Result<SettingsFile, String> {
    serde_json::from_str::<UniqueKeys>(json)
        .map_err(|error| format!("the settings file is not valid JSON: {error}"))?;
    let value: serde_json::Value = serde_json::from_str(json)
        .map_err(|error| format!("the settings file is not valid JSON: {error}"))?;
    let Some(object) = value.as_object() else {
        return Err("the settings file must be a JSON object".to_owned());
    };
    let kind = object
        .get("kind")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| "the settings file has no \"kind\" field".to_owned())?;
    if kind != SETTINGS_KIND {
        return Err(format!(
            "unsupported settings kind \"{kind}\" (expected \"{SETTINGS_KIND}\")"
        ));
    }
    let schema = object
        .get("schema")
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(|| "the settings file has no numeric \"schema\" field".to_owned())?;
    if schema != u64::from(SETTINGS_SCHEMA) {
        return Err(format!(
            "unsupported settings schema {schema} (expected {SETTINGS_SCHEMA})"
        ));
    }
    let file: SettingsFile =
        serde_json::from_value(value).map_err(|error| format!("invalid settings: {error}"))?;
    validate_preferences(&file.terminal, &file.editor)?;
    Ok(file)
}

pub(crate) fn validate_terminal(terminal: &TerminalPrefs) -> Result<(), String> {
    if !(TERMINAL_FONT_SIZE_MIN..=TERMINAL_FONT_SIZE_MAX).contains(&terminal.font_size) {
        return Err(format!(
            "terminal font_size {} is out of range ({TERMINAL_FONT_SIZE_MIN}-{TERMINAL_FONT_SIZE_MAX})",
            terminal.font_size
        ));
    }
    if !(TERMINAL_SCROLLBACK_MIN..=TERMINAL_SCROLLBACK_MAX).contains(&terminal.scrollback) {
        return Err(format!(
            "terminal scrollback {} is out of range ({TERMINAL_SCROLLBACK_MIN}-{TERMINAL_SCROLLBACK_MAX})",
            terminal.scrollback
        ));
    }
    Ok(())
}

pub(crate) fn validate_editor(editor: &EditorPrefs) -> Result<(), String> {
    if !(EDITOR_FONT_SIZE_MIN..=EDITOR_FONT_SIZE_MAX).contains(&editor.font_size) {
        return Err(format!(
            "editor font_size {} is out of range ({EDITOR_FONT_SIZE_MIN}-{EDITOR_FONT_SIZE_MAX})",
            editor.font_size
        ));
    }
    if !EDITOR_TAB_SIZES.contains(&editor.tab_size) {
        return Err(format!(
            "editor tab_size {} is not one of 2, 4 or 8",
            editor.tab_size
        ));
    }
    if !(EDITOR_HIGHLIGHT_LIMIT_KB_MIN..=EDITOR_HIGHLIGHT_LIMIT_KB_MAX)
        .contains(&editor.highlight_limit_kb)
    {
        return Err(format!(
            "editor highlight_limit_kb {} is out of range ({EDITOR_HIGHLIGHT_LIMIT_KB_MIN}-{EDITOR_HIGHLIGHT_LIMIT_KB_MAX})",
            editor.highlight_limit_kb
        ));
    }
    Ok(())
}

fn validate_preferences(terminal: &TerminalPrefs, editor: &EditorPrefs) -> Result<(), String> {
    validate_terminal(terminal)?;
    validate_editor(editor)
}

/// Applies only the safe preferences of `file` to `config` in one edit.
pub(crate) fn apply_import(config: &mut AppConfig, file: &SettingsFile) -> bool {
    let mut changed = false;
    changed |= config.set_theme(file.theme);
    changed |= config.set_font(file.font);
    changed |= config.set_font_size(file.font_size);
    if config.language != file.language {
        config.language = file.language;
        changed = true;
    }
    changed |= config.set_notifications(file.notifications);
    changed |= config.set_terminal_prefs(file.terminal);
    changed |= config.set_editor_prefs(file.editor);
    changed
}

/// The folder that holds the config file, `None` when the path has no parent
/// folder (a bare file name or a root).
pub fn config_folder_of(config_path: &Path) -> Option<PathBuf> {
    config_path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .map(Path::to_path_buf)
}

/// Opens the config folder through `open` after resolving it from the config
/// file path. A run with no config path, or a path with no folder, is refused
/// before the opener runs; the folder is created when it does not exist yet.
pub fn open_config_folder_with(
    open: impl FnOnce(&Path) -> Result<(), String>,
    config_path: Option<&Path>,
) -> Result<(), String> {
    let config_path =
        config_path.ok_or_else(|| "the config folder could not be located this run".to_owned())?;
    let folder = config_folder_of(config_path)
        .ok_or_else(|| "the config file has no folder to open".to_owned())?;
    std::fs::create_dir_all(&folder)
        .map_err(|error| format!("the config folder could not be created: {error}"))?;
    open(&folder)
}

/// Opens the app's config folder in the OS file manager.
#[tauri::command]
#[specta::specta]
pub async fn open_config_folder(bridge: tauri::State<'_, Bridge>) -> Result<(), String> {
    let config_path = bridge.inner().config_path();
    tauri::async_runtime::spawn_blocking(move || {
        open_config_folder_with(
            |folder| {
                opener::open(folder).map_err(|error| {
                    format!("the config folder could not be opened by the system: {error}")
                })
            },
            config_path.as_deref(),
        )
    })
    .await
    .map_err(|error| format!("the config folder could not be opened: {error}"))?
}

/// Exports this run's non-secret preferences as pretty JSON.
#[tauri::command]
#[specta::specta]
pub fn export_settings(bridge: tauri::State<'_, Bridge>) -> Result<String, String> {
    export_settings_from(&bridge.inner().holder.config_value())
}

/// Imports the safe preferences of a settings document, validates it strictly,
/// persists them through the config writer and answers the updated slice.
#[tauri::command]
#[specta::specta]
pub fn import_settings(
    json: String,
    bridge: tauri::State<'_, Bridge>,
) -> Result<ViewState, String> {
    import_into_bridge(bridge.inner(), &json)
}

fn import_into_bridge(bridge: &Bridge, json: &str) -> Result<ViewState, String> {
    bridge.accepting_work()?;
    let file = parse_import(json)?;
    bridge
        .holder
        .update_config(|config| apply_import(config, &file));
    let view = bridge.holder.push_view();
    bridge.publish(&view)?;
    Ok(view)
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;
    use std::time::{Duration, Instant};

    use gentle_runtime::app_config::{
        load, MarkdownView, PanelWidths, TerminalCursorStyle, TerminalRightClick, TerminalShell,
        WindowState,
    };

    use super::*;
    use crate::bridge::AppStateHolder;

    const WAIT: Duration = Duration::from_secs(10);

    fn window_state() -> WindowState {
        WindowState {
            x: 0,
            y: 0,
            width: 800,
            height: 600,
            maximized: false,
            fullscreen: false,
            minimized: false,
        }
    }

    fn sample_config() -> AppConfig {
        AppConfig {
            theme: Theme::Gentle,
            font: Font::Georgia,
            font_size: FontSize::S110,
            language: Some(Language::Es),
            notifications: Notifications::Off,
            terminal: TerminalPrefs {
                shell: TerminalShell::Pwsh,
                font_size: 15,
                scrollback: 2_000,
                cursor_blink: false,
                cursor_style: TerminalCursorStyle::Underline,
                right_click: TerminalRightClick::Paste,
            },
            editor: EditorPrefs {
                markdown_view: MarkdownView::Edit,
                font_size: 16,
                tab_size: 4,
                word_wrap: true,
                highlight_limit_kb: 512,
            },
            ..AppConfig::default()
        }
    }

    #[test]
    fn export_carries_the_safe_preferences_and_nothing_secret() {
        let mut config = sample_config();
        config.add_workspace(r"C:\Users\me\secret-project");
        config.set_phone_access(true);
        config.set_phone_push(true);
        config.set_skipped_update("9.9.9");
        config.window = Some(window_state());
        config.panel_widths = PanelWidths {
            sidebar: 400,
            status: 450,
            thread: 500,
            terminal: 640,
        };

        let json = export_settings_from(&config).expect("the export serializes");
        let value: serde_json::Value = serde_json::from_str(&json).expect("the export is JSON");
        let object = value.as_object().expect("the export is an object");

        assert_eq!(object["kind"], serde_json::json!("gentle-desk-settings"));
        assert_eq!(object["schema"], serde_json::json!(1));
        assert_eq!(object["theme"], serde_json::json!("Gentle"));
        assert_eq!(object["font"], serde_json::json!("georgia"));
        assert_eq!(object["font_size"], serde_json::json!("110"));
        assert_eq!(object["language"], serde_json::json!("es"));
        assert_eq!(object["notifications"], serde_json::json!("off"));
        assert_eq!(
            object["terminal"],
            serde_json::json!({
                "shell": "pwsh",
                "font_size": 15,
                "scrollback": 2000,
                "cursor_blink": false,
                "cursor_style": "underline",
                "right_click": "paste"
            })
        );
        assert_eq!(
            object["editor"],
            serde_json::json!({
                "markdown_view": "edit",
                "font_size": 16,
                "tab_size": 4,
                "word_wrap": true,
                "highlight_limit_kb": 512
            })
        );
        let keys: Vec<&str> = object.keys().map(String::as_str).collect();
        assert_eq!(
            keys,
            [
                "editor",
                "font",
                "font_size",
                "kind",
                "language",
                "notifications",
                "schema",
                "terminal",
                "theme"
            ],
            "only the safe preference keys travel"
        );
        assert!(!json.contains("secret-project"), "{json}");
        assert!(!json.contains("phone"), "{json}");
        assert!(!json.contains("workspaces"), "{json}");
        assert!(!json.contains("panel_widths"), "{json}");
        assert!(json.contains("\n  "), "the export is pretty JSON");
    }

    #[test]
    fn an_export_imports_back_to_the_same_safe_preferences() {
        let source = sample_config();
        let json = export_settings_from(&source).expect("export");
        let file = parse_import(&json).expect("the exported document is valid");
        let mut target = AppConfig::default();

        assert!(apply_import(&mut target, &file));

        assert_eq!(target.theme, source.theme);
        assert_eq!(target.font, source.font);
        assert_eq!(target.font_size, source.font_size);
        assert_eq!(target.language, source.language);
        assert_eq!(target.notifications, source.notifications);
        assert_eq!(target.terminal, source.terminal);
        assert_eq!(target.editor, source.editor);
    }

    #[test]
    fn import_never_touches_workspaces_phone_window_or_panel_widths() {
        let mut config = AppConfig::default();
        config.add_workspace(r"C:\dev\keep");
        config.set_phone_access(true);
        config.set_phone_push(true);
        config.set_skipped_update("2.0.5");
        config.window = Some(window_state());
        config.panel_widths = PanelWidths {
            sidebar: 400,
            status: 450,
            thread: 500,
            terminal: 640,
        };
        let json = export_settings_from(&sample_config()).expect("export");
        let file = parse_import(&json).expect("parse");

        assert!(apply_import(&mut config, &file));

        assert_eq!(config.workspaces.len(), 1);
        assert_eq!(config.workspaces[0].path, r"C:\dev\keep");
        assert!(config.phone_access);
        assert!(config.phone_push);
        assert_eq!(config.skipped_update.as_deref(), Some("2.0.5"));
        assert!(config.window.is_some());
        assert_eq!(
            config.panel_widths,
            PanelWidths {
                sidebar: 400,
                status: 450,
                thread: 500,
                terminal: 640,
            }
        );
        assert_eq!(config.theme, Theme::Gentle);
    }

    #[test]
    fn import_clears_a_stored_language_when_the_document_carries_none() {
        let mut config = AppConfig::default();
        config.set_language(Language::Es);
        let mut source = sample_config();
        source.language = None;
        let json = export_settings_from(&source).expect("export");
        let file = parse_import(&json).expect("parse");

        assert!(apply_import(&mut config, &file));

        assert_eq!(config.language, None);
    }

    #[test]
    fn import_rejects_malformed_json_and_the_wrong_schema_kind_or_fields() {
        let valid = export_settings_from(&sample_config()).expect("export");
        let valid_value: serde_json::Value = serde_json::from_str(&valid).unwrap();

        let error = parse_import("{ not json").expect_err("malformed JSON");
        assert!(error.contains("not valid JSON"), "{error}");

        let error = parse_import("[]").expect_err("not an object");
        assert!(error.contains("JSON object"), "{error}");

        let mut wrong_kind = valid_value.clone();
        wrong_kind["kind"] = serde_json::json!("something-else");
        let error = parse_import(&wrong_kind.to_string()).expect_err("wrong kind");
        assert!(error.contains("unsupported settings kind"), "{error}");

        let mut wrong_schema = valid_value.clone();
        wrong_schema["schema"] = serde_json::json!(2);
        let error = parse_import(&wrong_schema.to_string()).expect_err("wrong schema");
        assert!(error.contains("unsupported settings schema"), "{error}");

        let mut unknown_shell = valid_value.clone();
        unknown_shell["terminal"]["shell"] = serde_json::json!("fish");
        let error = parse_import(&unknown_shell.to_string()).expect_err("unknown shell");
        assert!(error.contains("invalid settings"), "{error}");

        let mut unknown_markdown = valid_value.clone();
        unknown_markdown["editor"]["markdown_view"] = serde_json::json!("reader");
        let error = parse_import(&unknown_markdown.to_string()).expect_err("unknown markdown view");
        assert!(error.contains("invalid settings"), "{error}");

        let mut extra = valid_value.clone();
        extra["workspaces"] = serde_json::json!([]);
        let error = parse_import(&extra.to_string()).expect_err("unknown field");
        assert!(error.contains("invalid settings"), "{error}");

        let mut missing = valid_value.clone();
        missing.as_object_mut().unwrap().remove("theme");
        let error = parse_import(&missing.to_string()).expect_err("missing field");
        assert!(error.contains("invalid settings"), "{error}");
    }

    #[test]
    fn import_rejects_out_of_range_values_with_clear_errors() {
        let valid = export_settings_from(&sample_config()).expect("export");
        let valid_value: serde_json::Value = serde_json::from_str(&valid).unwrap();

        for (path, value, expected) in [
            (
                "terminal.font_size",
                serde_json::json!(99),
                "terminal font_size",
            ),
            (
                "terminal.scrollback",
                serde_json::json!(1),
                "terminal scrollback",
            ),
            ("editor.font_size", serde_json::json!(1), "editor font_size"),
            ("editor.tab_size", serde_json::json!(3), "editor tab_size"),
            (
                "editor.highlight_limit_kb",
                serde_json::json!(99999),
                "editor highlight_limit_kb",
            ),
        ] {
            let mut mutated = valid_value.clone();
            let (section, field) = path.split_once('.').unwrap();
            mutated[section][field] = value;
            let error = parse_import(&mutated.to_string()).expect_err(path);
            assert!(error.contains(expected), "{path}: {error}");
        }
    }

    #[test]
    fn an_import_persists_through_the_writer_and_answers_the_updated_slice() {
        use crate::config::{ConfigSnapshot, ConfigWriter};

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        let holder = AppStateHolder::with_config(ConfigSnapshot::at(Some(&path)));
        holder.arm_config_saves(ConfigWriter::spawn(Some(path.clone())));
        let json = export_settings_from(&sample_config()).expect("export");
        let file = parse_import(&json).expect("parse");

        holder.update_config(|config| apply_import(config, &file));
        let view = holder.push_view();

        assert_eq!(
            view.terminal_prefs.shell,
            crate::contract::TerminalShellView::Pwsh
        );
        assert_eq!(
            view.editor_prefs.markdown_view,
            crate::contract::MarkdownModeView::Edit
        );
        let loaded = wait_for("the imported settings to reach the file", || {
            let loaded = load(&path);
            (loaded.config.theme == Theme::Gentle
                && loaded.config.editor == sample_config().editor
                && loaded.config.terminal == sample_config().terminal)
                .then_some(loaded)
        });
        assert_eq!(loaded.notice, None);
        assert_eq!(loaded.config.language, Some(Language::Es));
        assert_eq!(loaded.config.notifications, Notifications::Off);
    }

    #[test]
    fn the_config_folder_is_the_parent_of_the_config_file() {
        let folder = config_folder_of(Path::new(
            r"C:\Users\me\AppData\Roaming\gentle-desk\config.json",
        ));
        assert_eq!(
            folder.as_deref(),
            Some(Path::new(r"C:\Users\me\AppData\Roaming\gentle-desk"))
        );
        assert_eq!(config_folder_of(Path::new("config.json")), None);
    }

    #[test]
    fn open_config_folder_with_refuses_unknown_paths_without_calling_the_opener() {
        let called = Mutex::new(Vec::<PathBuf>::new());

        let result = open_config_folder_with(
            |folder: &Path| {
                called.lock().unwrap().push(folder.to_path_buf());
                Ok(())
            },
            None,
        );
        assert!(result.is_err(), "a run with no config path is refused");
        assert!(called.lock().unwrap().is_empty());

        let result = open_config_folder_with(
            |folder: &Path| {
                called.lock().unwrap().push(folder.to_path_buf());
                Ok(())
            },
            Some(Path::new("config.json")),
        );
        assert!(result.is_err(), "a config path with no folder is refused");
        assert!(called.lock().unwrap().is_empty());
    }

    #[test]
    fn open_config_folder_with_opens_the_parent_folder_and_propagates_errors() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested").join("config.json");
        let called = Mutex::new(Vec::<PathBuf>::new());

        open_config_folder_with(
            |folder: &Path| {
                called.lock().unwrap().push(folder.to_path_buf());
                Ok(())
            },
            Some(&path),
        )
        .expect("the folder open is accepted");

        let opened = called.lock().unwrap().clone();
        assert_eq!(opened, vec![dir.path().join("nested")]);
        assert!(
            opened[0].is_dir(),
            "the config folder exists by the time the opener runs"
        );

        let failed = open_config_folder_with(
            |_folder: &Path| Err("the file manager refused".to_owned()),
            Some(&path),
        );
        assert_eq!(failed, Err("the file manager refused".to_owned()));
    }

    #[test]
    fn an_import_document_with_a_duplicate_key_is_refused() {
        let base = export_settings_from(&AppConfig::default()).expect("the export builds");
        let duplicate_top = base.replace(r#""schema": 1,"#, r#""schema": 1, "schema": 1,"#);
        assert_ne!(duplicate_top, base);
        assert!(parse_import(&duplicate_top).is_err());
        let duplicate_nested =
            base.replace(r#""terminal": {"#, r#""terminal": { "font_size": 15,"#);
        assert_ne!(duplicate_nested, base);
        assert!(parse_import(&duplicate_nested).is_err());
        assert!(parse_import(&base).is_ok(), "the untouched export parses");
    }

    fn wait_for<T>(what: &str, mut probe: impl FnMut() -> Option<T>) -> T {
        let deadline = Instant::now() + WAIT;
        loop {
            if let Some(value) = probe() {
                return value;
            }
            assert!(Instant::now() < deadline, "waited {WAIT:?} for {what}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}
