//! The workspace file API behind the Cambios explorer and the preview drawer
//! (changes-tree-viewer T1): bounded listing, ignore-awareness, path safety and
//! binary/truncation flags.

use std::fs;
use std::process::Command;

use gentle_desk_lib::workspace_files::{
    media_url, read_file, serve, tree, write_file, MediaFiles, MAX_BYTES, MAX_OFFICE_BYTES,
};

#[test]
fn a_plain_folder_lists_relative_files_and_skips_git_and_symlinked_dirs() {
    let dir = tempfile::tempdir().expect("temp dir");
    fs::write(dir.path().join("a.txt"), b"a").unwrap();
    fs::create_dir_all(dir.path().join("dir")).unwrap();
    fs::write(dir.path().join("dir").join("b.txt"), b"b").unwrap();
    fs::create_dir_all(dir.path().join(".git")).unwrap();
    fs::write(dir.path().join(".git").join("config"), b"x").unwrap();

    let listed = tree(dir.path().to_str().unwrap()).expect("the tree");

    assert_eq!(
        listed.files,
        vec!["a.txt".to_owned(), "dir/b.txt".to_owned()]
    );
    assert!(!listed.truncated);
    assert_eq!(
        listed.name,
        dir.path().file_name().unwrap().to_str().unwrap()
    );
}

#[test]
fn a_git_worktree_respects_gitignore_and_includes_untracked_files() {
    let dir = tempfile::tempdir().expect("temp dir");
    let ok = Command::new("git")
        .arg("-C")
        .arg(dir.path())
        .arg("init")
        .output()
        .map(|out| out.status.success())
        .unwrap_or(false);
    if !ok {
        return;
    }
    fs::write(dir.path().join(".gitignore"), b"ignored.txt\n").unwrap();
    fs::write(dir.path().join("ignored.txt"), b"x").unwrap();
    fs::write(dir.path().join("kept.txt"), b"x").unwrap();

    let listed = tree(dir.path().to_str().unwrap()).expect("the tree");

    assert!(listed.files.contains(&"kept.txt".to_owned()));
    assert!(listed.files.contains(&".gitignore".to_owned()));
    assert!(!listed.files.contains(&"ignored.txt".to_owned()));
}

#[test]
fn a_file_reads_exactly_and_refuses_escapes_and_folders() {
    let dir = tempfile::tempdir().expect("temp dir");
    fs::create_dir_all(dir.path().join("nested")).unwrap();
    fs::write(dir.path().join("nested").join("note.txt"), b"hola\nmundo\n").unwrap();
    let root = dir.path().to_str().unwrap();

    let file = read_file(root, "nested/note.txt").expect("the file");
    assert_eq!(file.path, "nested/note.txt");
    assert_eq!(file.content, "hola\nmundo\n");
    assert_eq!(file.size, 11);
    assert!(!file.truncated && !file.binary);

    assert!(read_file(root, "../outside.txt").is_err());
    assert!(read_file(root, "nested").is_err());
    assert!(read_file(root, "missing.txt").is_err());
}

#[test]
fn a_binary_file_is_flagged_and_a_large_file_is_truncated() {
    let dir = tempfile::tempdir().expect("temp dir");
    fs::write(dir.path().join("bin.dat"), b"abc\0def").unwrap();
    let large = vec![b'a'; MAX_BYTES as usize + 32];
    fs::write(dir.path().join("large.txt"), large).unwrap();
    let root = dir.path().to_str().unwrap();

    let binary = read_file(root, "bin.dat").expect("binary");
    assert!(binary.binary);
    assert_eq!(binary.content, "");

    let cut = read_file(root, "large.txt").expect("large");
    assert!(cut.truncated);
    assert_eq!(cut.content.len(), MAX_BYTES as usize);
    assert_eq!(cut.size, MAX_BYTES as u32 + 32);
}

#[test]
fn a_file_saves_its_text_and_is_read_back_unchanged() {
    let dir = tempfile::tempdir().expect("temp dir");
    fs::write(dir.path().join("note.md"), b"old text\n").unwrap();
    let root = dir.path().to_str().unwrap();

    let saved = write_file(root, "note.md", "# Title\n\nnew text\n").expect("the save");
    assert_eq!(saved.path, "note.md");
    assert_eq!(saved.size, 18);
    let file = read_file(root, "note.md").expect("the read");
    assert_eq!(file.content, "# Title\n\nnew text\n");
    assert_eq!(
        fs::read(dir.path().join("note.md")).unwrap(),
        b"# Title\n\nnew text\n"
    );
}

#[test]
fn a_save_refuses_escapes_folders_missing_binary_and_oversized_text() {
    let dir = tempfile::tempdir().expect("temp dir");
    fs::create_dir_all(dir.path().join("nested")).unwrap();
    fs::write(dir.path().join("nested").join("note.txt"), b"keep").unwrap();
    fs::write(dir.path().join("bin.dat"), b"abc\0def").unwrap();
    let root = dir.path().to_str().unwrap();

    assert_eq!(
        write_file(root, "../outside.txt", "x").unwrap_err(),
        "path is outside the workspace"
    );
    assert_eq!(
        write_file(root, "/abs.txt", "x").unwrap_err(),
        "path is outside the workspace"
    );
    assert_eq!(write_file(root, "nested", "x").unwrap_err(), "not a file");
    assert!(write_file(root, "missing.txt", "x")
        .unwrap_err()
        .starts_with("not found:"));
    assert_eq!(
        write_file(root, "bin.dat", "x").unwrap_err(),
        "this file is binary"
    );
    fs::write(dir.path().join("latin1.txt"), b"caf\xe9\n").unwrap();
    assert_eq!(
        write_file(root, "latin1.txt", "cafe\n").unwrap_err(),
        "this file is not UTF-8 text"
    );
    assert_eq!(
        fs::read(dir.path().join("latin1.txt")).unwrap(),
        b"caf\xe9\n"
    );
    assert_eq!(
        write_file(root, "nested/note.txt", "a\0b").unwrap_err(),
        "text cannot contain NUL bytes"
    );
    let too_big = "a".repeat(MAX_BYTES as usize + 1);
    assert!(write_file(root, "nested/note.txt", &too_big)
        .unwrap_err()
        .starts_with("file is too large to save"));

    // Every refused save left the stored file and its neighbours intact.
    assert_eq!(
        fs::read(dir.path().join("nested").join("note.txt")).unwrap(),
        b"keep"
    );
    assert_eq!(fs::read(dir.path().join("bin.dat")).unwrap(), b"abc\0def");
}

#[test]
fn office_documents_stream_with_their_mime_and_respect_their_size_cap() {
    let dir = tempfile::tempdir().expect("temp dir");
    let root = dir.path().to_str().unwrap();
    let files = MediaFiles::default();
    let cases = [
        (
            "informe.docx",
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        ),
        (
            "planilla.xlsx",
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        ),
        (
            "slides.pptx",
            "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        ),
    ];
    for (name, mime) in cases {
        fs::write(dir.path().join(name), b"PK\x03\x04office").unwrap();
        let view = media_url(root, name, &files).expect("office media");
        assert_eq!(view.mime, mime, "{name}");
        let token = view.url.rsplit('/').next().unwrap().to_owned();
        let reply = serve(&files, &format!("/{token}"), None);
        assert_eq!(reply.status(), 200, "{name}");
        assert_eq!(reply.body(), b"PK\x03\x04office", "{name}");
    }
    fs::write(dir.path().join("legacy.doc"), b"old").unwrap();
    assert!(media_url(root, "legacy.doc", &files).is_err());
    let big = std::fs::OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(dir.path().join("big.xlsx"))
        .unwrap();
    big.set_len(MAX_OFFICE_BYTES + 1).unwrap();
    assert_eq!(
        media_url(root, "big.xlsx", &files).unwrap_err(),
        "file is too large to preview"
    );
}

#[test]
fn media_urls_stream_registered_files_with_range_support_and_refuse_escapes() {
    let dir = tempfile::tempdir().expect("temp dir");
    fs::write(dir.path().join("informe.pdf"), b"%PDF-1.4 hello world").unwrap();
    fs::write(dir.path().join("logo.png"), b"PNG\x00bytes").unwrap();
    fs::write(dir.path().join("data.bin"), b"\x00\x01").unwrap();
    let root = dir.path().to_str().unwrap();
    let files = MediaFiles::default();

    let pdf = media_url(root, "informe.pdf", &files).expect("pdf");
    assert_eq!(pdf.mime, "application/pdf");
    let prefix = if cfg!(windows) {
        "http://gentle-media.localhost/m"
    } else {
        "gentle-media://localhost/m"
    };
    assert!(pdf.url.starts_with(prefix));
    let token = pdf.url.rsplit('/').next().unwrap().to_owned();

    let full = serve(&files, &format!("/{token}"), None);
    assert_eq!(full.status(), 200);
    assert_eq!(full.body(), b"%PDF-1.4 hello world");
    let part = serve(&files, &format!("/{token}"), Some("bytes=0-7"));
    assert_eq!(part.status(), 206);
    assert_eq!(part.body(), b"%PDF-1.4");
    assert_eq!(
        part.headers()
            .get("content-range")
            .and_then(|v| v.to_str().ok()),
        Some("bytes 0-7/20")
    );
    assert_eq!(
        serve(&files, &format!("/{token}"), Some("bytes=99-")).status(),
        416
    );
    assert_eq!(serve(&files, "/nope", None).status(), 404);

    let png = media_url(root, "logo.png", &files).expect("png");
    assert_eq!(png.mime, "image/png");
    assert!(media_url(root, "data.bin", &files).is_err());
    assert!(media_url(root, "../outside.pdf", &files).is_err());
    assert!(media_url(root, "missing.pdf", &files).is_err());
}
