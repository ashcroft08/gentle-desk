//! In-app update install for Linux packages (.rpm/.deb).
//!
//! Tauri's updater plugin hands an AppImage update to itself, but a machine
//! installed from the `.rpm` or `.deb` has a binary whose bundle type is Rpm/Deb,
//! so the plugin's Linux path asks for a matching artifact and refuses the
//! AppImage entry in `latest.json` ("invalid updater binary format"). This
//! module installs the release's own package asset instead:
//!
//! - detect the installed package kind with `rpm -q` / `dpkg -s`, through an
//!   injectable command seam;
//! - build the release asset URL by convention and download it plus its `.sig`
//!   with reqwest blocking, bounded in size and time, into a temporary directory;
//! - verify the detached minisign signature against the updater's configured
//!   public key with `minisign-verify`, the same verifier the plugin uses;
//! - install with `pkexec rpm -U --nosignature` or `pkexec dpkg -i`, mapping
//!   dismissal (126/127) and other failures to distinct localized errors with no
//!   raw paths.

use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use base64::Engine;
use gentle_core::i18n::Language;
use minisign_verify::{PublicKey, Signature};

use crate::contract::{
    LinuxPackageInstallErrorKind, LinuxPackageInstallErrorView, LinuxPackageInstallResultView,
    UpdateRouteView,
};

/// Where every release artifact lives: `.../releases/download/v<version>/<file>`.
pub const RELEASE_BASE: &str = "https://github.com/ashcroft08/gentle-desk/releases/download";

/// The largest package this command downloads.
const MAX_ASSET_BYTES: u64 = 256 * 1024 * 1024;
/// The largest detached signature this command downloads.
const MAX_SIGNATURE_BYTES: u64 = 64 * 1024;
/// The whole download budget for one asset.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(300);
/// The whole budget for one probe or package install.
const COMMAND_TIMEOUT: Duration = Duration::from_secs(300);
/// How much stdout/stderr one command may keep.
const CAPTURE_BYTES: usize = 64 * 1024;

/// The Linux package family this machine was installed from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackageKind {
    Rpm,
    Deb,
}

impl PackageKind {
    fn asset_filename(self, version: &str) -> String {
        match self {
            PackageKind::Rpm => {
                format!("Gentle.Shell.Desktop-{version}-1.x86_64.rpm")
            }
            PackageKind::Deb => format!("Gentle.Shell.Desktop_{version}_amd64.deb"),
        }
    }
}

/// The exact release asset URL for `kind` at `version`, by convention.
pub fn asset_url(kind: PackageKind, version: &str) -> String {
    format!("{RELEASE_BASE}/v{version}/{}", kind.asset_filename(version))
}

/// The exact detached signature URL (`<asset>.sig`).
pub fn signature_url(kind: PackageKind, version: &str) -> String {
    format!("{}.sig", asset_url(kind, version))
}

/// Whether this run installs through the updater plugin or the Linux package
/// command. Only a Linux run that is not an AppImage uses the package command;
/// Windows, macOS and an AppImage keep the plugin unchanged.
pub fn route_for(os: &str, appimage: bool) -> UpdateRouteView {
    if os == "linux" && !appimage {
        UpdateRouteView::LinuxPackage
    } else {
        UpdateRouteView::Plugin
    }
}

/// The route of this process, read from the OS and `APPIMAGE`.
pub fn current_route() -> UpdateRouteView {
    let appimage = std::env::var_os("APPIMAGE").is_some_and(|value| !value.is_empty());
    route_for(std::env::consts::OS, appimage)
}

/// One command's answer as the seams carry it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CommandOutput {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

impl CommandOutput {
    fn success(&self) -> bool {
        self.code == Some(0)
    }
}

/// The injectable seam over `rpm`, `dpkg` and `pkexec` (or a test's recorder).
pub trait CommandRunner {
    fn run(&self, program: &str, args: &[&str]) -> Result<CommandOutput, String>;
}

/// The injectable seam over the two release downloads (or a test's fixture).
pub trait AssetFetcher {
    fn fetch(&self, url: &str, limit: u64) -> Result<Vec<u8>, String>;
}

/// The internal failure shape before it is worded for one language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Failure {
    kind: LinuxPackageInstallErrorKind,
    code: Option<i32>,
}

impl Failure {
    fn of(kind: LinuxPackageInstallErrorKind) -> Self {
        Self { kind, code: None }
    }

    fn view(self, language: Language) -> LinuxPackageInstallErrorView {
        let message = match self.kind {
            LinuxPackageInstallErrorKind::UnknownPackageKind => match language {
                Language::En => {
                    "This install is neither an .rpm nor a .deb package, so the app cannot update itself."
                        .to_owned()
                }
                Language::Es => {
                    "Esta instalación no es un paquete .rpm ni .deb, así que la app no puede actualizarse sola."
                        .to_owned()
                }
            },
            LinuxPackageInstallErrorKind::DownloadFailed => match language {
                Language::En => "The update could not be downloaded.".to_owned(),
                Language::Es => "No se pudo descargar la actualización.".to_owned(),
            },
            LinuxPackageInstallErrorKind::SignatureRejected => match language {
                Language::En => {
                    "The update signature could not be verified, so nothing was installed."
                        .to_owned()
                }
                Language::Es => {
                    "No se pudo verificar la firma de la actualización, así que no se instaló nada."
                        .to_owned()
                }
            },
            LinuxPackageInstallErrorKind::Cancelled => match language {
                Language::En => "The update was cancelled. Nothing was installed.".to_owned(),
                Language::Es => "Se canceló la actualización. No se instaló nada.".to_owned(),
            },
            LinuxPackageInstallErrorKind::InstallFailed => match language {
                Language::En => match self.code {
                    Some(code) => format!("The package installer failed (exit code {code})."),
                    None => "The package installer could not run.".to_owned(),
                },
                Language::Es => match self.code {
                    Some(code) => format!("El instalador del paquete falló (código de salida {code})."),
                    None => "No se pudo ejecutar el instalador del paquete.".to_owned(),
                },
            },
        };
        LinuxPackageInstallErrorView {
            kind: self.kind,
            message,
        }
    }
}

/// Detects the installed package kind: `rpm -q` first, then `dpkg -s`. If
/// neither recognizes `gentle-shell-desktop`, the answer is a typed refusal and
/// there is no fallback to the plugin.
pub fn detect_package_kind(
    runner: &dyn CommandRunner,
) -> Result<PackageKind, LinuxPackageInstallErrorView> {
    if runner
        .run("rpm", &["-q", "gentle-shell-desktop"])
        .is_ok_and(|output| output.success())
    {
        return Ok(PackageKind::Rpm);
    }
    if runner
        .run("dpkg", &["-s", "gentle-shell-desktop"])
        .is_ok_and(|output| output.success())
    {
        return Ok(PackageKind::Deb);
    }
    Err(Failure::of(LinuxPackageInstallErrorKind::UnknownPackageKind).view(Language::En))
}

/// Maps one `pkexec` exit code to the typed outcome. 0 is `Updated`; 126/127
/// are the dismissal/cancellation answer; every other code is an install
/// failure. Messages never carry raw paths or installer output.
pub fn pkexec_outcome(
    code: Option<i32>,
    language: Language,
) -> Result<LinuxPackageInstallResultView, LinuxPackageInstallErrorView> {
    match code {
        Some(0) => Ok(LinuxPackageInstallResultView::Updated),
        Some(126) | Some(127) => Err(Failure {
            kind: LinuxPackageInstallErrorKind::Cancelled,
            code,
        }
        .view(language)),
        other => Err(Failure {
            kind: LinuxPackageInstallErrorKind::InstallFailed,
            code: other,
        }
        .view(language)),
    }
}

fn decode_base64_text(value: &str) -> Result<String, String> {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(value.trim())
        .map_err(|error| format!("not base64: {error}"))?;
    String::from_utf8(bytes).map_err(|error| format!("not UTF-8 text: {error}"))
}

/// Verifies a detached signature against the updater's minisign public key, the
/// same way `tauri-plugin-updater` does at update time: both values are base64
/// of minisign text files.
pub fn verify_signature(
    pubkey_b64: &str,
    signature_b64: &str,
    content: &[u8],
) -> Result<(), String> {
    let public_key_text = decode_base64_text(pubkey_b64)?;
    let public_key = PublicKey::decode(&public_key_text)
        .map_err(|error| format!("invalid updater public key: {error}"))?;
    let signature_text = decode_base64_text(signature_b64)?;
    let signature = Signature::decode(&signature_text)
        .map_err(|error| format!("invalid signature: {error}"))?;
    public_key
        .verify(content, &signature, true)
        .map_err(|error| format!("signature does not verify: {error}"))
}

/// The whole package update with its seams exposed: detect, download both
/// files, verify the detached signature, write them into a temp dir, then run
/// `pkexec rpm -U --nosignature` or `pkexec dpkg -i`.
pub(crate) fn install_flow(
    version: &str,
    pubkey: &str,
    language: Language,
    runner: &dyn CommandRunner,
    fetcher: &dyn AssetFetcher,
) -> Result<LinuxPackageInstallResultView, LinuxPackageInstallErrorView> {
    if pubkey.trim().is_empty() {
        return Err(Failure::of(LinuxPackageInstallErrorKind::SignatureRejected).view(language));
    }
    let kind = detect_package_kind(runner).map_err(|error| LinuxPackageInstallErrorView {
        kind: error.kind,
        message: Failure::of(error.kind).view(language).message,
    })?;
    let url = asset_url(kind, version);
    let sig_url = signature_url(kind, version);
    let asset = fetcher
        .fetch(&url, MAX_ASSET_BYTES)
        .map_err(|_| Failure::of(LinuxPackageInstallErrorKind::DownloadFailed).view(language))?;
    let signature = fetcher
        .fetch(&sig_url, MAX_SIGNATURE_BYTES)
        .map_err(|_| Failure::of(LinuxPackageInstallErrorKind::SignatureRejected).view(language))?;
    let signature_text = std::str::from_utf8(&signature)
        .map_err(|_| Failure::of(LinuxPackageInstallErrorKind::SignatureRejected).view(language))?;
    verify_signature(pubkey, signature_text, &asset)
        .map_err(|_| Failure::of(LinuxPackageInstallErrorKind::SignatureRejected).view(language))?;

    let dir = tempfile::Builder::new()
        .prefix("gentle-desk-update-")
        .tempdir()
        .map_err(|_| Failure::of(LinuxPackageInstallErrorKind::InstallFailed).view(language))?;
    let filename = kind.asset_filename(version);
    let asset_path = dir.path().join(&filename);
    std::fs::write(&asset_path, &asset)
        .map_err(|_| Failure::of(LinuxPackageInstallErrorKind::InstallFailed).view(language))?;
    std::fs::write(dir.path().join(format!("{filename}.sig")), &signature)
        .map_err(|_| Failure::of(LinuxPackageInstallErrorKind::SignatureRejected).view(language))?;
    let file = asset_path
        .to_str()
        .ok_or_else(|| Failure::of(LinuxPackageInstallErrorKind::InstallFailed).view(language))?;
    let args: Vec<&str> = match kind {
        // Fedora's rpm verifies package signatures by default (`_pkgverify_level`
        // = all) and refuses an unsigned release asset with exit code 2. This
        // flow already verified the release's own detached minisign signature
        // above, so the rpm signature check is the redundant one it skips;
        // --nosignature keeps rpm's header digest check.
        PackageKind::Rpm => vec!["rpm", "-U", "--nosignature", file],
        PackageKind::Deb => vec!["dpkg", "-i", file],
    };
    let output = runner
        .run("pkexec", &args)
        .map_err(|_| Failure::of(LinuxPackageInstallErrorKind::InstallFailed).view(language))?;
    pkexec_outcome(output.code, language)
}

/// The real runner: one bounded-capture child process with a timeout.
struct SystemRunner;

impl CommandRunner for SystemRunner {
    fn run(&self, program: &str, args: &[&str]) -> Result<CommandOutput, String> {
        run_bounded(program, args, COMMAND_TIMEOUT)
    }
}

fn read_bounded<R: Read + Send + 'static>(
    mut reader: R,
    limit: usize,
) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut kept = Vec::new();
        let mut buffer = [0u8; 4096];
        loop {
            let read = match reader.read(&mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(read) => read,
            };
            if kept.len() < limit {
                let room = limit - kept.len();
                kept.extend_from_slice(&buffer[..read.min(room)]);
            }
        }
        kept
    })
}

fn run_bounded(program: &str, args: &[&str], timeout: Duration) -> Result<CommandOutput, String> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| error.to_string())?;
    let stdout = child
        .stdout
        .take()
        .map(|stream| read_bounded(stream, CAPTURE_BYTES));
    let stderr = child
        .stderr
        .take()
        .map(|stream| read_bounded(stream, CAPTURE_BYTES));
    let deadline = Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err("command timed out".to_owned());
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(error.to_string());
            }
        }
    };
    let stdout = stdout
        .map(|handle| handle.join().unwrap_or_default())
        .unwrap_or_default();
    let stderr = stderr
        .map(|handle| handle.join().unwrap_or_default())
        .unwrap_or_default();
    Ok(CommandOutput {
        code: status.code(),
        stdout: String::from_utf8_lossy(&stdout).into_owned(),
        stderr: String::from_utf8_lossy(&stderr).into_owned(),
    })
}

/// The real fetcher: one bounded GET with reqwest blocking and the updater's TLS
/// stack (the ring provider it already installs).
struct HttpFetcher;

impl AssetFetcher for HttpFetcher {
    fn fetch(&self, url: &str, limit: u64) -> Result<Vec<u8>, String> {
        crate::release::install_tls_provider();
        let client = reqwest::blocking::Client::builder()
            .timeout(DOWNLOAD_TIMEOUT)
            .connect_timeout(Duration::from_secs(15))
            .build()
            .map_err(|error| error.to_string())?;
        let response = client.get(url).send().map_err(|error| error.to_string())?;
        if !response.status().is_success() {
            return Err(format!("the release server answered {}", response.status()));
        }
        if response
            .content_length()
            .is_some_and(|length| length > limit)
        {
            return Err("the asset is larger than this app downloads".to_owned());
        }
        let mut bytes = Vec::new();
        response
            .take(limit + 1)
            .read_to_end(&mut bytes)
            .map_err(|error| error.to_string())?;
        if bytes.len() as u64 > limit {
            return Err("the asset is larger than this app downloads".to_owned());
        }
        Ok(bytes)
    }
}

/// The route this build installs through (frontend selection).
#[tauri::command]
#[specta::specta]
pub fn update_route() -> UpdateRouteView {
    current_route()
}

/// The Linux package update command (`install_linux_package_update { version }`):
/// runs off the window's thread and answers `Updated` or a typed localized
/// refusal.
#[tauri::command]
#[specta::specta]
pub async fn install_linux_package_update(
    bridge: tauri::State<'_, crate::commands::Bridge>,
    app: tauri::AppHandle<tauri::Wry>,
    version: String,
) -> Result<LinuxPackageInstallResultView, LinuxPackageInstallErrorView> {
    let language = bridge.inner().holder.language();
    let pubkey = crate::release::updater_pubkey(&app);
    tauri::async_runtime::spawn_blocking(move || {
        let Some(pubkey) = pubkey else {
            return Err(Failure::of(LinuxPackageInstallErrorKind::SignatureRejected).view(language));
        };
        install_flow(&version, &pubkey, language, &SystemRunner, &HttpFetcher)
    })
    .await
    .unwrap_or_else(|_| {
        Err(Failure::of(LinuxPackageInstallErrorKind::InstallFailed).view(language))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::{
        LinuxPackageInstallErrorKind, LinuxPackageInstallResultView, UpdateRouteView,
    };
    use gentle_core::i18n::Language;
    use std::cell::RefCell;
    use std::path::Path;

    fn fixture_text(name: &str) -> String {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name);
        std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("reading {}: {e}", path.display()))
            .trim_end_matches(['\r', '\n'])
            .to_owned()
    }

    fn fixture_bytes(name: &str) -> Vec<u8> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name);
        std::fs::read(&path).unwrap_or_else(|e| panic!("reading {}: {e}", path.display()))
    }

    struct FakeRunner {
        rpm: bool,
        dpkg: bool,
        pkexec: Option<i32>,
        calls: RefCell<Vec<(String, Vec<String>)>>,
    }

    impl FakeRunner {
        fn new(rpm: bool, dpkg: bool, pkexec: Option<i32>) -> Self {
            Self {
                rpm,
                dpkg,
                pkexec,
                calls: RefCell::new(Vec::new()),
            }
        }

        fn recorded(&self) -> Vec<(String, Vec<String>)> {
            self.calls.borrow().clone()
        }
    }

    impl CommandRunner for FakeRunner {
        fn run(&self, program: &str, args: &[&str]) -> Result<CommandOutput, String> {
            self.calls.borrow_mut().push((
                program.to_owned(),
                args.iter().map(|a| (*a).to_owned()).collect(),
            ));
            let code = match program {
                "rpm" => Some(if self.rpm { 0 } else { 1 }),
                "dpkg" => Some(if self.dpkg { 0 } else { 1 }),
                "pkexec" => self.pkexec,
                _ => Some(127),
            };
            Ok(CommandOutput {
                code,
                stdout: String::new(),
                stderr: String::new(),
            })
        }
    }

    struct FakeFetcher {
        asset: Vec<u8>,
        signature: Result<Vec<u8>, String>,
    }

    impl AssetFetcher for FakeFetcher {
        fn fetch(&self, url: &str, _limit: u64) -> Result<Vec<u8>, String> {
            if url.ends_with(".sig") {
                self.signature.clone()
            } else {
                Ok(self.asset.clone())
            }
        }
    }

    #[test]
    fn the_asset_urls_follow_the_release_convention() {
        assert_eq!(
            asset_url(PackageKind::Rpm, "0.30.0"),
            "https://github.com/ashcroft08/gentle-desk/releases/download/v0.30.0/Gentle.Shell.Desktop-0.30.0-1.x86_64.rpm"
        );
        assert_eq!(
            asset_url(PackageKind::Deb, "0.30.0"),
            "https://github.com/ashcroft08/gentle-desk/releases/download/v0.30.0/Gentle.Shell.Desktop_0.30.0_amd64.deb"
        );
        assert_eq!(
            signature_url(PackageKind::Deb, "0.30.0"),
            "https://github.com/ashcroft08/gentle-desk/releases/download/v0.30.0/Gentle.Shell.Desktop_0.30.0_amd64.deb.sig"
        );
    }

    #[test]
    fn the_route_is_the_package_command_only_on_a_non_appimage_linux() {
        assert_eq!(route_for("linux", false), UpdateRouteView::LinuxPackage);
        assert_eq!(route_for("linux", true), UpdateRouteView::Plugin);
        assert_eq!(route_for("windows", false), UpdateRouteView::Plugin);
        assert_eq!(route_for("macos", false), UpdateRouteView::Plugin);
    }

    #[test]
    fn package_kind_detection_asks_rpm_then_dpkg() {
        let rpm = FakeRunner::new(true, true, Some(0));
        assert_eq!(detect_package_kind(&rpm).unwrap(), PackageKind::Rpm);
        let calls = rpm.recorded();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].0, "rpm");
        assert_eq!(calls[0].1, vec!["-q", "gentle-shell-desktop"]);

        let deb = FakeRunner::new(false, true, Some(0));
        assert_eq!(detect_package_kind(&deb).unwrap(), PackageKind::Deb);
        let calls = deb.recorded();
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].0, "rpm");
        assert_eq!(calls[1].0, "dpkg");
        assert_eq!(calls[1].1, vec!["-s", "gentle-shell-desktop"]);

        let neither = FakeRunner::new(false, false, Some(0));
        let error = detect_package_kind(&neither).unwrap_err();
        assert_eq!(error.kind, LinuxPackageInstallErrorKind::UnknownPackageKind);
    }

    #[test]
    fn signature_verification_accepts_only_the_matching_content() {
        let pubkey = fixture_text("throwaway-pubkey.txt");
        let signature = fixture_text("throwaway-content.txt.sig");
        let content = fixture_bytes("throwaway-content.txt");

        verify_signature(&pubkey, &signature, &content)
            .expect("the throwaway signature verifies its own content");

        let mut tampered = content.clone();
        tampered[0] ^= 1;
        assert!(verify_signature(&pubkey, &signature, &tampered).is_err());

        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).expect("app config JSON");
        let embedded = crate::release::updater_pubkey_of(
            config
                .get("plugins")
                .and_then(|plugins| plugins.get("updater")),
        )
        .expect("the app config names a pubkey");
        assert!(verify_signature(&embedded, &signature, &content).is_err());
        assert!(verify_signature(&pubkey, "not base64 !!", &content).is_err());
    }

    #[test]
    fn pkexec_exit_codes_map_to_distinct_typed_messages() {
        assert_eq!(
            pkexec_outcome(Some(0), Language::En).unwrap(),
            LinuxPackageInstallResultView::Updated
        );

        let cancelled = pkexec_outcome(Some(126), Language::En).unwrap_err();
        assert_eq!(cancelled.kind, LinuxPackageInstallErrorKind::Cancelled);
        let dismissed = pkexec_outcome(Some(127), Language::Es).unwrap_err();
        assert_eq!(dismissed.kind, LinuxPackageInstallErrorKind::Cancelled);
        assert_ne!(cancelled.message, dismissed.message);
        assert!(!cancelled.message.contains('/'));

        let failed = pkexec_outcome(Some(1), Language::En).unwrap_err();
        assert_eq!(failed.kind, LinuxPackageInstallErrorKind::InstallFailed);
        assert_ne!(failed.message, cancelled.message);
        let failed_es = pkexec_outcome(Some(1), Language::Es).unwrap_err();
        assert_ne!(failed.message, failed_es.message);
        assert!(!failed.message.contains('/'));
    }

    #[test]
    fn the_flow_installs_a_verified_rpm_and_refuses_a_bad_signature() {
        let pubkey = fixture_text("throwaway-pubkey.txt");
        let signature = fixture_text("throwaway-content.txt.sig").into_bytes();
        let asset = fixture_bytes("throwaway-content.txt");

        let runner = FakeRunner::new(true, false, Some(0));
        let fetcher = FakeFetcher {
            asset: asset.clone(),
            signature: Ok(signature.clone()),
        };
        assert_eq!(
            install_flow("0.30.0", &pubkey, Language::En, &runner, &fetcher).unwrap(),
            LinuxPackageInstallResultView::Updated
        );
        let calls = runner.recorded();
        let pkexec = calls
            .iter()
            .find(|(program, _)| program == "pkexec")
            .expect("pkexec ran");
        assert_eq!(pkexec.1[0], "rpm");
        assert_eq!(pkexec.1[1], "-U");
        assert_eq!(pkexec.1[2], "--nosignature");
        assert!(pkexec.1[3].ends_with(".rpm"));

        let mut tampered = asset.clone();
        tampered[0] ^= 1;
        let runner = FakeRunner::new(true, false, Some(0));
        let fetcher = FakeFetcher {
            asset: tampered,
            signature: Ok(signature.clone()),
        };
        let error = install_flow("0.30.0", &pubkey, Language::En, &runner, &fetcher).unwrap_err();
        assert_eq!(error.kind, LinuxPackageInstallErrorKind::SignatureRejected);
        assert!(runner
            .recorded()
            .iter()
            .all(|(program, _)| program != "pkexec"));

        let runner = FakeRunner::new(false, true, Some(0));
        let fetcher = FakeFetcher {
            asset,
            signature: Err("missing signature".to_owned()),
        };
        let error = install_flow("0.30.0", &pubkey, Language::En, &runner, &fetcher).unwrap_err();
        assert_eq!(error.kind, LinuxPackageInstallErrorKind::SignatureRejected);
        assert!(runner
            .recorded()
            .iter()
            .all(|(program, _)| program != "pkexec"));
    }

    #[test]
    fn a_deb_installs_with_dpkg() {
        let pubkey = fixture_text("throwaway-pubkey.txt");
        let signature = fixture_text("throwaway-content.txt.sig").into_bytes();
        let asset = fixture_bytes("throwaway-content.txt");
        let runner = FakeRunner::new(false, true, Some(0));
        let fetcher = FakeFetcher {
            asset,
            signature: Ok(signature),
        };
        assert_eq!(
            install_flow("0.30.0", &pubkey, Language::En, &runner, &fetcher).unwrap(),
            LinuxPackageInstallResultView::Updated
        );
        let calls = runner.recorded();
        let pkexec = calls
            .iter()
            .find(|(program, _)| program == "pkexec")
            .expect("pkexec ran");
        assert_eq!(pkexec.1[0], "dpkg");
        assert_eq!(pkexec.1[1], "-i");
        assert!(pkexec.1[2].ends_with(".deb"));
    }

    #[test]
    fn a_missing_pubkey_is_a_signature_refusal_before_any_download() {
        let runner = FakeRunner::new(true, false, Some(0));
        let fetcher = FakeFetcher {
            asset: Vec::new(),
            signature: Err("no download expected".to_owned()),
        };
        let error = install_flow("0.30.0", "", Language::En, &runner, &fetcher).unwrap_err();
        assert_eq!(error.kind, LinuxPackageInstallErrorKind::SignatureRejected);
    }
}
