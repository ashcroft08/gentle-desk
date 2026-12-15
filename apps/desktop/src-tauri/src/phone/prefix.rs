//! The secret path prefix (phone-access S3): one 64-hex value, stored in the
//! app's own data folder, compared in constant time, rotatable while the server
//! runs.
//!
//! The prefix is the whole reason the bridge is not "anyone on your tailnet can
//! read your chats": `tailscale serve` exposes the port to every device on the
//! tailnet, and the owner check admits all of them. The prefix is the capability
//! only the user's own phone has, because the user copied the one line Settings
//! printed.
//!
//! It lives beside the app's own config (`<roaming app data>/gentle-desk/phone`),
//! not in a cache: a rotation that did not survive a restart would silently
//! invalidate the address on the phone's home screen. On Unix the file is written
//! owner-only; on Windows it sits in the user's own `AppData\Roaming`, whose ACL
//! is already that user's alone.
//!
//! The bytes come from the operating system's own random source (`getrandom`), and
//! nothing else: this is a capability token, and a capability token comes from a
//! CSPRNG or it is not one. `getrandom` adds no package — it is already locked
//! through `rand`, `tempfile`, `uuid` and `zip`.

use std::ffi::OsStr;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

/// The file the prefix is kept in, inside the phone folder.
pub const PREFIX_FILE: &str = "prefix";

/// How many bytes of the operating system's random source one prefix is.
pub const PREFIX_BYTES: usize = 32;

/// How many hex characters the prefix is: [`PREFIX_BYTES`] written as a path
/// segment.
pub const PREFIX_LEN: usize = PREFIX_BYTES * 2;

/// The secret prefix of this run, and the file it came from.
///
/// The value is read once when the store opens and replaced as a whole on
/// [`rotate`](PrefixStore::rotate), so a running server compares against the
/// current one without a restart, and a rotation can never be observed halfway.
#[derive(Debug)]
pub struct PrefixStore {
    path: PathBuf,
    current: Mutex<String>,
}

impl PrefixStore {
    /// Open the prefix in `dir`, creating the folder and a first prefix when they
    /// are not there.
    ///
    /// A file that is not a prefix — truncated by a crash, edited by hand, left by
    /// an older shape — is replaced by a fresh one rather than kept or treated as
    /// a failure: the only thing a damaged file could do is weaken the one secret
    /// this server has, and the user's recovery (copy the new line) is the same
    /// either way.
    pub fn open(dir: &Path) -> Result<Self, String> {
        std::fs::create_dir_all(dir)
            .map_err(|error| format!("the phone folder could not be created: {error}"))?;
        let path = dir.join(PREFIX_FILE);

        let (current, write) = match std::fs::read_to_string(&path) {
            Ok(text) => {
                let text = text.trim().to_owned();
                if is_prefix(&text) {
                    (text, false)
                } else {
                    (fresh_prefix()?, true)
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => (fresh_prefix()?, true),
            Err(error) => {
                return Err(format!("the phone secret could not be read: {error}"));
            }
        };

        let store = Self {
            path,
            current: Mutex::new(current),
        };
        if write {
            store.persist(&store.current())?;
        }
        Ok(store)
    }

    /// Where the prefix is kept.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The prefix the running server compares against.
    pub fn current(&self) -> String {
        lock(&self.current).clone()
    }

    /// Replace the prefix with a fresh one, on disk first: the phone's old address
    /// stops working the moment this returns, and the new one is the value this
    /// returns.
    ///
    /// The file is written before the in-memory value moves, so a failed write
    /// leaves both the server and the file on the prefix that still works.
    pub fn rotate(&self) -> Result<String, String> {
        let fresh = fresh_prefix()?;
        self.persist(&fresh)?;
        *lock(&self.current) = fresh.clone();
        Ok(fresh)
    }

    /// Write `value` as the prefix of this folder.
    fn persist(&self, value: &str) -> Result<(), String> {
        write_atomic(&self.path, format!("{value}\n").as_bytes(), "phone secret")
    }
}

/// Write `bytes` to `path` atomically and owner-only, for the files this folder
/// holds: the secret prefix, the VAPID private key and the push subscriptions.
///
/// The bytes go to a fresh temporary file in the SAME folder, created with mode
/// 600 on Unix before a single secret byte is written, and the finished file is
/// renamed over the target in one step. So a crash or a failed write leaves the
/// previous file intact and never a half-written secret; the temporary file is
/// removed on failure. On Windows the folder is the user's own
/// `AppData\Roaming`, whose ACL is already that user's alone (see [`restrict`]).
pub(crate) fn write_atomic(path: &Path, bytes: &[u8], what: &str) -> Result<(), String> {
    let name = path
        .file_name()
        .and_then(OsStr::to_str)
        .ok_or_else(|| format!("the {what} could not be written: the path has no file name"))?;
    let temporary = path.with_file_name(format!(".{name}.tmp-{}", fresh_prefix()?));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let written = (|| -> std::io::Result<()> {
        let mut file = options.open(&temporary)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&temporary, path)
    })();
    if let Err(error) = written {
        let _ = std::fs::remove_file(&temporary);
        return Err(format!("the {what} could not be written: {error}"));
    }
    restrict(path).map_err(|error| format!("the {what} could not be kept owner-only: {error}"))
}

/// Where this run keeps the phone secret, from the user's roaming app data
/// directory: `<roaming app data>/gentle-desk/phone`.
///
/// The rule is the app config file's own (`<roaming app data>/gentle-desk/`), so
/// the secret sits beside the config and not in a folder of its own invention. The
/// environment value is a parameter, so the rule is testable without touching the
/// real one.
pub fn state_dir(app_data: Option<&OsStr>) -> Option<PathBuf> {
    let root = app_data.filter(|value| !value.is_empty())?;
    Some(PathBuf::from(root).join("gentle-desk").join("phone"))
}

/// Whether two path segments are the same secret, compared in constant time.
///
/// The loop runs over the longer of the two, never stopping at the first
/// difference and always folding the lengths in, so the time taken depends on the
/// lengths alone and never on how much of a guess was right. The length is public:
/// the prefix is documented as 64 hex characters, and the number of bytes in a
/// path is visible on the wire regardless.
pub fn constant_time_eq(expected: &str, given: &str) -> bool {
    let expected = expected.as_bytes();
    let given = given.as_bytes();
    let longest = expected.len().max(given.len());
    let mut difference = expected.len() ^ given.len();
    for index in 0..longest {
        let left = expected.get(index).copied().unwrap_or_default();
        let right = given.get(index).copied().unwrap_or_default();
        difference |= usize::from(left ^ right);
    }
    difference == 0
}

/// Whether `value` is a prefix this server could have generated.
fn is_prefix(value: &str) -> bool {
    value.len() == PREFIX_LEN
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// [`PREFIX_BYTES`] fresh bytes from the operating system's random source.
///
/// The source is `getrandom`'s — `ProcessPrng` on Windows, `getrandom(2)` or
/// `/dev/urandom` elsewhere — and a read that fails is the `Err`, never a weaker
/// fallback: a bridge that cannot draw a secret serves none.
pub fn random_bytes() -> Result<[u8; PREFIX_BYTES], String> {
    let mut bytes = [0u8; PREFIX_BYTES];
    getrandom::fill(&mut bytes)
        .map_err(|error| format!("the OS random source could not be read: {error}"))?;
    Ok(bytes)
}

/// One whole secret prefix: [`random_bytes`] as [`PREFIX_LEN`] lowercase hex
/// characters.
pub fn fresh_prefix() -> Result<String, String> {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(PREFIX_LEN);
    for byte in random_bytes()? {
        out.push(HEX[usize::from(byte >> 4)] as char);
        out.push(HEX[usize::from(byte & 0x0f)] as char);
    }
    Ok(out)
}

/// Keep the written file to its owner. On Unix that is mode 600; on Windows the
/// folder is the user's own `AppData\Roaming`, whose ACL already excludes every
/// other account, and a wider change would need an ACL API this app does not use.
#[cfg(unix)]
fn restrict(path: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
}

#[cfg(not(unix))]
fn restrict(_path: &Path) -> std::io::Result<()> {
    Ok(())
}

/// A lock that survives a poisoned mutex: a thread that died must not stop the
/// server from naming its own secret.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}
