//! The skills Gentle Desk hands to every gentle-shell child by default
//! (odd/tasks/diagram-tool.md, S4).
//!
//! The D2 skill travels inside the app (`skills/d2-diagrams/SKILL.md`) and is
//! written to the app's own local-data folder, never to the user's pi home or
//! workspace. Every spawned child gets `--skill <dir>` after the launcher's own
//! arguments, so pi advertises the skill in every chat and the agent draws
//! diagrams with D2 when asked. Nothing is installed on the machine and the
//! user's files are never edited.

use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;

/// The bundled skill's directory name and its exact content.
pub const D2_SKILL_DIR: &str = "d2-diagrams";
pub const D2_SKILL: &str = include_str!("../skills/d2-diagrams/SKILL.md");

/// Where the app keeps its bundled skills under the local data root
/// (`LOCALAPPDATA` on Windows, `$XDG_DATA_HOME` / `$HOME/.local/share` on Unix
/// through [`gentle_backend::dirs::data_root`]).
pub fn skill_root(local_app_data: Option<OsString>) -> Option<PathBuf> {
    let root = local_app_data.filter(|value| !value.is_empty())?;
    Some(PathBuf::from(root).join("gentle-desk").join("skills"))
}

/// Writes the bundled D2 skill under local app data and returns its directory,
/// the path pi's `--skill` takes. An existing identical file is left alone; a
/// stale or damaged one is rewritten. `None` when there is no local data dir or
/// it cannot be written: the chat still works, only without the extra skill.
pub fn ensure_d2_skill(local_app_data: Option<OsString>) -> Option<PathBuf> {
    let dir = skill_root(local_app_data)?.join(D2_SKILL_DIR);
    let file = dir.join("SKILL.md");
    if fs::read_to_string(&file).ok().as_deref() != Some(D2_SKILL) {
        if fs::create_dir_all(&dir).is_err() {
            return None;
        }
        if fs::write(&file, D2_SKILL).is_err() {
            return None;
        }
    }
    Some(dir)
}

/// The child's arguments with the bundled skill appended as `--skill <dir>`.
/// Idempotent: the same directory is never passed twice.
pub fn with_bundled_skills(
    mut args: Vec<OsString>,
    local_app_data: Option<OsString>,
) -> Vec<OsString> {
    let Some(dir) = ensure_d2_skill(local_app_data) else {
        return args;
    };
    let flag = OsString::from("--skill");
    let target = dir.into_os_string();
    let already = args
        .windows(2)
        .any(|pair| pair[0] == flag && pair[1] == target);
    if !already {
        args.push(flag);
        args.push(target);
    }
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    fn local_data(dir: &tempfile::TempDir) -> Option<OsString> {
        Some(dir.path().as_os_str().to_os_string())
    }

    #[test]
    fn writes_the_bundled_skill_under_local_app_data() {
        let dir = tempfile::tempdir().unwrap();
        let root = ensure_d2_skill(local_data(&dir)).expect("the skill dir is returned");

        assert_eq!(
            root,
            dir.path()
                .join("gentle-desk")
                .join("skills")
                .join("d2-diagrams")
        );
        let written = fs::read_to_string(root.join("SKILL.md")).unwrap();
        assert_eq!(written, D2_SKILL);
        // A Windows checkout may carry CRLF; the frontmatter survives either ending.
        let normalized = written.replace("\r\n", "\n");
        assert!(normalized.starts_with("---\nname: d2-diagrams\n"));
        assert!(normalized.contains("```d2"));
    }

    #[test]
    fn rewrites_a_stale_file_but_leaves_an_identical_one_alone() {
        let dir = tempfile::tempdir().unwrap();
        let root = ensure_d2_skill(local_data(&dir)).unwrap();
        let file = root.join("SKILL.md");
        fs::write(&file, "old skill").unwrap();

        assert_eq!(ensure_d2_skill(local_data(&dir)), Some(root.clone()));
        assert_eq!(fs::read_to_string(&file).unwrap(), D2_SKILL);
    }

    #[test]
    fn appends_the_skill_flag_once_and_keeps_the_launcher_arguments() {
        let dir = tempfile::tempdir().unwrap();
        let args = vec![OsString::from("--isolated"), OsString::from("--model")];
        let with = with_bundled_skills(args.clone(), local_data(&dir));

        let expected_dir = dir
            .path()
            .join("gentle-desk")
            .join("skills")
            .join("d2-diagrams");
        assert_eq!(
            with,
            vec![
                OsString::from("--isolated"),
                OsString::from("--model"),
                OsString::from("--skill"),
                expected_dir.into_os_string(),
            ]
        );
        // A second pass finds the same flag + directory and adds nothing.
        let again = with_bundled_skills(with.clone(), local_data(&dir));
        assert_eq!(again, with);
    }

    fn env_os(dir: &std::path::Path) -> Option<OsString> {
        Some(dir.as_os_str().to_os_string())
    }

    #[test]
    fn skills_resolve_under_the_xdg_data_dir_when_legacy_is_unset() {
        let root = tempfile::tempdir().unwrap();
        let xdg_data = root.path().join("data");
        let env = gentle_backend::dirs::DirEnv {
            local_app_data: None,
            xdg_data_home: env_os(&xdg_data),
            home: env_os(&root.path().join("home")),
            windows: false,
            ..Default::default()
        };
        let resolved = skill_root(env.data_root().map(|path| path.into_os_string())).unwrap();
        assert_eq!(resolved, xdg_data.join("gentle-desk").join("skills"));
    }

    #[test]
    fn skills_keep_using_the_legacy_local_app_data_when_set() {
        let root = tempfile::tempdir().unwrap();
        let legacy = root.path().join("localappdata");
        let env = gentle_backend::dirs::DirEnv {
            local_app_data: env_os(&legacy),
            xdg_data_home: env_os(&root.path().join("data")),
            home: env_os(&root.path().join("home")),
            windows: false,
            ..Default::default()
        };
        let resolved = skill_root(env.data_root().map(|path| path.into_os_string())).unwrap();
        assert_eq!(resolved, legacy.join("gentle-desk").join("skills"));
    }

    #[test]
    fn a_run_without_local_app_data_changes_no_argument() {
        let args = vec![OsString::from("--isolated")];
        assert_eq!(with_bundled_skills(args.clone(), None), args);
        assert_eq!(
            with_bundled_skills(args.clone(), Some(OsString::new())),
            args
        );
    }
}
