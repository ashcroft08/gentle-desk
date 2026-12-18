//! Windowless tests of the local-file open rule (`odd/tasks/chat-file-links.md`,
//! S2, S3): a path a reply names resolves against the chat folder, must stay
//! inside it when relative, must exist, and only an accepted path reaches the
//! opener. The opener is a closure, so no program is started.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use gentle_desk_lib::path_link::{open_with, resolve};

fn temp() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

fn folder(dir: &Path) -> PathBuf {
    let base = dir.join("workspace");
    fs::create_dir_all(base.join("postulaciones")).unwrap();
    base
}

fn write(path: &Path) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, "content").unwrap();
}

#[test]
fn a_relative_file_path_resolves_inside_the_chat_folder() {
    let dir = temp();
    let base = folder(dir.path());
    let document = base.join("postulaciones").join("Formato hoja de vida.docx");
    write(&document);

    let resolved = resolve(
        "postulaciones/Formato hoja de vida.docx",
        Some(base.to_str().unwrap()),
    )
    .expect("the existing document inside the folder is opened");

    assert!(resolved.exists());
    assert_eq!(
        fs::canonicalize(&resolved).unwrap(),
        fs::canonicalize(&document).unwrap(),
        "the resolved path is the document itself"
    );
}

#[test]
fn a_relative_folder_path_with_a_trailing_separator_resolves_too() {
    let dir = temp();
    let base = folder(dir.path());

    let resolved = resolve("postulaciones/", Some(base.to_str().unwrap()))
        .expect("an existing folder inside the chat folder is opened");

    assert!(resolved.is_dir());
}

#[test]
fn an_absolute_path_is_accepted_on_its_own() {
    let dir = temp();
    let outside = dir.path().join("elsewhere").join("notes.pdf");
    write(&outside);

    let resolved = resolve(outside.to_str().unwrap(), None)
        .expect("an absolute existing path needs no chat folder");

    assert!(resolved.exists());
}

#[test]
fn a_relative_path_escaping_the_chat_folder_is_refused() {
    let dir = temp();
    let base = folder(dir.path());
    let outside = dir.path().join("outside.docx");
    write(&outside);

    let error = resolve("../outside.docx", Some(base.to_str().unwrap()))
        .expect_err("a `..` escape must be refused");

    assert!(
        error.contains("outside the chat folder"),
        "the reason names the boundary: {error}"
    );
}

#[test]
fn nested_parent_segments_cannot_escape_the_chat_folder() {
    let dir = temp();
    let base = folder(dir.path());
    fs::create_dir_all(base.join("sub")).unwrap();
    let outside = dir.path().join("outside.docx");
    write(&outside);

    assert!(
        resolve("sub/../../outside.docx", Some(base.to_str().unwrap())).is_err(),
        "a nested `..` escape is refused"
    );
    assert!(
        resolve("sub/../postulaciones/", Some(base.to_str().unwrap())).is_ok(),
        "a `..` that stays inside the chat folder still resolves"
    );
}

#[test]
fn a_chat_folder_carrying_control_characters_is_refused() {
    let dir = temp();
    let base = folder(dir.path());
    write(&base.join("doc.md"));
    let bad = format!("{}\n", base.to_str().unwrap());

    assert!(
        resolve("doc.md", Some(&bad)).is_err(),
        "a folder carrying control characters is refused"
    );
}

#[test]
fn a_missing_path_is_refused_before_the_opener_runs() {
    let dir = temp();
    let base = folder(dir.path());
    let opened = Mutex::new(Vec::<PathBuf>::new());

    let result = open_with(
        &|path: &Path| {
            opened.lock().unwrap().push(path.to_path_buf());
            Ok(())
        },
        "postulaciones/missing.docx",
        Some(base.to_str().unwrap()),
    );

    assert!(result.is_err(), "a non-existent document is refused");
    assert!(
        opened.lock().unwrap().is_empty(),
        "the system opener was never called"
    );
}

#[test]
fn empty_paths_control_characters_and_missing_folders_are_refused() {
    let dir = temp();
    let base = folder(dir.path());
    let inside = base.join("doc.md");
    write(&inside);

    for (path, folder) in [
        ("", Some(base.to_str().unwrap())),
        ("   ", Some(base.to_str().unwrap())),
        ("doc.md\n", Some(base.to_str().unwrap())),
        ("doc\u{0}.md", Some(base.to_str().unwrap())),
        ("doc.md", None),
        ("doc.md", Some("")),
        ("doc.md", Some("   ")),
    ] {
        assert!(
            resolve(path, folder).is_err(),
            "`{path:?}` with folder `{folder:?}` must be refused"
        );
    }
}

#[test]
fn an_accepted_path_reaches_the_opener_once_and_its_error_is_returned() {
    let dir = temp();
    let base = folder(dir.path());
    let document = base.join("doc.md");
    write(&document);
    let opened = Mutex::new(Vec::<PathBuf>::new());

    let result = open_with(
        &|path: &Path| {
            opened.lock().unwrap().push(path.to_path_buf());
            Err("no program is registered for this file".to_owned())
        },
        "doc.md",
        Some(base.to_str().unwrap()),
    );

    assert_eq!(
        result,
        Err("no program is registered for this file".to_owned())
    );
    assert_eq!(
        opened.lock().unwrap().len(),
        1,
        "the opener ran exactly once on the resolved path"
    );
}
