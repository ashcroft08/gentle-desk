//! Notification sound playback: one player process at a time, bounded by a
//! deadline; built-in tones are cached as WAV files first.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const PLAYBACK_TIMEOUT: Duration = Duration::from_millis(11_000);

static PLAYING: AtomicBool = AtomicBool::new(false);

pub fn builtin_wav(id: &str) -> Option<Vec<u8>> {
    const RATE: u32 = 22_050;
    let tones: &[f64] = match id {
        "success" => &[660., 880.],
        "error" => &[330., 220.],
        "attention" => &[880., 880., 880.],
        _ => return None,
    };
    let count = 2646usize;
    let mut samples: Vec<i16> = Vec::with_capacity(tones.len() * (count + 661));
    for &frequency in tones {
        for i in 0..count {
            let envelope = 1f64.min(i as f64 / 220.).min((count - 1 - i) as f64 / 440.);
            let t = 2. * std::f64::consts::PI * frequency * i as f64 / RATE as f64;
            samples.push((4000. * envelope * t.sin()).round() as i16);
        }
        samples.extend(std::iter::repeat_n(0, 661));
    }
    let data = (samples.len() * 2) as u32;
    let mut wav = Vec::with_capacity(44 + data as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&RATE.to_le_bytes());
    wav.extend_from_slice(&(RATE * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data.to_le_bytes());
    for sample in samples {
        wav.extend_from_slice(&sample.to_le_bytes());
    }
    Some(wav)
}

#[derive(Debug)]
pub enum PlaybackError {
    Busy,
    CacheUnavailable,
    CacheWrite { dir: PathBuf, error: String },
    NoPlayer,
    Start(String),
    Exit { code: Option<i32>, stderr: String },
    TimedOut,
    Wait(String),
}

#[derive(Debug)]
enum ResolveError {
    Unavailable,
    CacheWrite { dir: PathBuf, error: String },
}

struct Reservation;

impl Drop for Reservation {
    fn drop(&mut self) {
        PLAYING.store(false, Ordering::Release);
    }
}

fn reserve() -> Option<Reservation> {
    if PLAYING.swap(true, Ordering::AcqRel) {
        None
    } else {
        Some(Reservation)
    }
}

pub fn play(sound: &str) -> Result<(), PlaybackError> {
    let _reservation = reserve().ok_or(PlaybackError::Busy)?;
    play_reserved(sound)
}

pub fn play_async(sound: String) {
    let Some(reservation) = reserve() else {
        return;
    };
    let _ = std::thread::Builder::new()
        .name("alert-sound".into())
        .spawn(move || {
            let _ = play_reserved(&sound);
            drop(reservation);
        });
}

fn play_reserved(sound: &str) -> Result<(), PlaybackError> {
    let path = resolve_sound(sound).map_err(|error| match error {
        ResolveError::Unavailable => PlaybackError::CacheUnavailable,
        ResolveError::CacheWrite { dir, error } => PlaybackError::CacheWrite { dir, error },
    })?;
    run_player(&path)
}

fn cache_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Some(dir) = std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()) {
            return PathBuf::from(dir).join("gentle-desk").join("sounds");
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Some(dir) = std::env::var_os("XDG_CACHE_HOME").filter(|v| !v.is_empty()) {
            return PathBuf::from(dir).join("gentle-desk").join("sounds");
        }
        if let Some(dir) = std::env::var_os("HOME").filter(|v| !v.is_empty()) {
            return PathBuf::from(dir)
                .join(".cache")
                .join("gentle-desk")
                .join("sounds");
        }
    }
    std::env::temp_dir().join("gentle-desk").join("sounds")
}

fn resolve_sound(sound: &str) -> Result<PathBuf, ResolveError> {
    if let Some(path) = sound.strip_prefix("file:") {
        if path.is_empty() {
            return Err(ResolveError::Unavailable);
        }
        return Ok(PathBuf::from(path));
    }
    let id = sound
        .strip_prefix("builtin:")
        .ok_or(ResolveError::Unavailable)?;
    let bytes = builtin_wav(id).ok_or(ResolveError::Unavailable)?;
    let dir = cache_dir();
    let path = dir.join(format!("{id}.wav"));
    let current = std::fs::metadata(&path).is_ok_and(|m| m.len() == bytes.len() as u64);
    if !current {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default();
        let temp = dir.join(format!("{id}.{}-{nanos}.tmp", std::process::id()));
        let write = (|| {
            std::fs::create_dir_all(&dir)?;
            std::fs::write(&temp, &bytes)?;
            std::fs::rename(&temp, &path)
        })();
        if let Err(error) = write {
            let _ = std::fs::remove_file(&temp);
            return Err(ResolveError::CacheWrite {
                dir,
                error: error.to_string(),
            });
        }
    }
    Ok(path)
}

#[cfg(target_os = "windows")]
fn player_command(path: &Path) -> Option<Command> {
    use std::os::windows::process::CommandExt;
    let mut command = Command::new(r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe");
    command
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            "(New-Object System.Media.SoundPlayer $env:GENTLE_ALERT_SOUND).PlaySync()",
        ])
        .env("GENTLE_ALERT_SOUND", path)
        .creation_flags(0x0800_0000);
    Some(command)
}

#[cfg(target_os = "macos")]
fn player_command(path: &Path) -> Option<Command> {
    let mut command = Command::new("/usr/bin/afplay");
    command.arg(path);
    Some(command)
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn player_command(path: &Path) -> Option<Command> {
    let player = ["/usr/bin/paplay", "/usr/bin/pw-play", "/usr/bin/aplay"]
        .into_iter()
        .find(|p| Path::new(p).is_file())?;
    let mut command = Command::new(player);
    command.arg(path);
    Some(command)
}

fn run_player(path: &Path) -> Result<(), PlaybackError> {
    let Some(mut command) = player_command(path) else {
        return Err(PlaybackError::NoPlayer);
    };
    let mut child = match command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(error) => {
            return Err(PlaybackError::Start(format!(
                "{}: {error}",
                command.get_program().to_string_lossy()
            )));
        }
    };
    let stderr = child
        .stderr
        .take()
        .ok_or(PlaybackError::Start("stderr pipe".into()))?;
    let (sender, receiver) = std::sync::mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let _ = sender.send(bounded_stderr(stderr));
    });
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {}
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(PlaybackError::Wait(error.to_string()));
            }
        }
        if started.elapsed() >= PLAYBACK_TIMEOUT {
            let _ = child.kill();
            let _ = child.wait();
            return Err(PlaybackError::TimedOut);
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let detail = receiver
        .recv_timeout(Duration::from_millis(100))
        .unwrap_or_default();
    if status.success() {
        Ok(())
    } else {
        Err(PlaybackError::Exit {
            code: status.code(),
            stderr: detail,
        })
    }
}

fn bounded_stderr(mut stderr: impl Read) -> String {
    const LIMIT: usize = 4096;
    let mut kept = Vec::new();
    let mut buffer = [0; 1024];
    loop {
        match stderr.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => {
                let keep = count.min(LIMIT.saturating_sub(kept.len()));
                kept.extend_from_slice(&buffer[..keep]);
            }
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        }
    }
    let text = String::from_utf8_lossy(&kept);
    let line = text
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("");
    line.char_indices()
        .nth(200)
        .map(|(end, _)| line[..end].to_string())
        .unwrap_or_else(|| line.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_tones_match_gentle_shell_sizes() {
        assert_eq!(builtin_wav("success").unwrap().len(), 13_272);
        assert_eq!(builtin_wav("error").unwrap().len(), 13_272);
        assert_eq!(builtin_wav("attention").unwrap().len(), 19_886);
        assert_eq!(&builtin_wav("success").unwrap()[..4], b"RIFF");
        assert_eq!(&builtin_wav("error").unwrap()[..4], b"RIFF");
        assert_eq!(&builtin_wav("attention").unwrap()[..4], b"RIFF");
        assert!(builtin_wav("other").is_none());
    }

    #[test]
    fn file_sounds_resolve_to_their_path() {
        let path = std::env::temp_dir().join("gentle-desk-sound.wav");
        let sound = format!("file:{}", path.display());
        assert_eq!(resolve_sound(&sound).unwrap(), path);
    }

    #[test]
    fn invalid_sounds_are_rejected() {
        for sound in [
            "",
            "file:",
            "builtin:",
            "builtin:nope",
            "nope",
            "/tmp/a.wav",
        ] {
            assert!(resolve_sound(sound).is_err(), "{sound}");
        }
    }

    #[test]
    fn play_is_busy_while_a_slot_is_reserved() {
        let slot = reserve().expect("slot");
        assert!(matches!(play("builtin:success"), Err(PlaybackError::Busy)));
        drop(slot);
        drop(reserve().expect("slot released"));
    }

    #[test]
    fn stderr_keeps_the_first_line_bounded() {
        assert_eq!(bounded_stderr(&b"\n  first  \nsecond"[..]), "first");
        let long = "x".repeat(250);
        assert_eq!(bounded_stderr(long.as_bytes()), "x".repeat(200));
    }
}
