//! Voice messages and other sound: fetched ahead so they start at once,
//! measured, and played in place by whichever player the system has.
//! Nothing here opens a window; the row in the conversation is the only
//! control.

use anyhow::Result;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Semaphore;
use tokio::sync::mpsc::UnboundedSender;

use crate::api::Api;
use crate::app::AppEvent;
use crate::config::cache_dir;
use crate::model::Attachment;

/// The largest sound fetched before it is asked for. Voice messages are
/// far smaller; a long recording someone attached waits until it is played.
pub const AHEAD_LIMIT: u64 = 5 * 1024 * 1024;

/// A sound on local disk, and how long it runs when that could be found
/// out (it needs `ffprobe`, which comes with ffmpeg).
#[derive(Clone, Debug)]
pub struct Clip {
    pub path: PathBuf,
    pub length: Option<Duration>,
}

pub enum AudioState {
    Loading,
    Ready(Clip),
    Failed,
}

/// Download one sound (if it is not already here) and measure it, in the
/// background, reporting back to the app. `asked` is for one the user is
/// waiting to hear: it skips the queue and reports its progress.
pub fn fetch(
    api: Api,
    attachment: Attachment,
    asked: bool,
    limit: Arc<Semaphore>,
    tx: UnboundedSender<AppEvent>,
) {
    tokio::spawn(async move {
        let _permit = match asked {
            true => None,
            false => limit.acquire().await.ok(),
        };
        let guid = attachment.guid.clone();
        let result = load(&api, &attachment, asked.then_some(&tx)).await.map_err(|e| {
            crate::config::log(&format!("sound {guid} failed: {e:#}"));
            e.to_string()
        });
        let _ = tx.send(AppEvent::Audio { guid, result });
    });
}

async fn load(
    api: &Api,
    attachment: &Attachment,
    progress: Option<&UnboundedSender<AppEvent>>,
) -> Result<Clip> {
    // The server hands over Apple's recording format already converted to
    // MP3, so any player can take it.
    let path = crate::files::local_copy(api, attachment, progress).await?;
    let measured = path.clone();
    let length = tokio::task::spawn_blocking(move || length(&measured))
        .await
        .unwrap_or(None);
    Ok(Clip { path, length })
}

/// How long a sound file runs, if `ffprobe` is here to say.
fn length(path: &Path) -> Option<Duration> {
    let output = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
        ])
        .arg(path)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    seconds(&String::from_utf8_lossy(&output.stdout))
}

/// A length as `ffprobe` prints it: seconds, with a fraction.
fn seconds(text: &str) -> Option<Duration> {
    let seconds: f64 = text.lines().next()?.trim().parse().ok()?;
    // Anything else is a file that does not know its own length.
    (seconds > 0.0 && seconds < 86_400.0).then(|| Duration::from_secs_f64(seconds))
}

/// `0:07`, `12:40`, `1:02:03`.
pub fn clock(time: Duration) -> String {
    let all = time.as_secs();
    let (hours, minutes, seconds) = (all / 3600, all / 60 % 60, all % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

/// Players that make no window, best first. The first two play anything,
/// including Apple's format should the server not have converted it; the
/// rest are what a system without them is likely to have.
const PLAYERS: [(&str, &[&str]); 5] = [
    (
        "mpv",
        &["--no-video", "--no-terminal", "--force-window=no", "--audio-display=no", "--"],
    ),
    ("ffplay", &["-nodisp", "-autoexit", "-loglevel", "quiet"]),
    ("afplay", &[]),
    ("pw-play", &[]),
    ("paplay", &[]),
];

/// Start the first player, from the `from`th on, that this system has.
fn start(path: &Path, from: usize) -> Option<(Child, usize)> {
    PLAYERS.iter().enumerate().skip(from).find_map(|(index, (player, args))| {
        Command::new(player)
            .args(*args)
            .arg(path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .ok()
            .map(|child| (child, index))
    })
}

/// How a sound that was playing stands.
#[derive(Debug, PartialEq, Eq)]
pub enum Progress {
    Playing,
    Finished,
    /// The player gave up on it.
    Failed,
}

/// The one sound playing. Dropping it stops it.
pub struct Playing {
    /// The attachment being played.
    pub guid: String,
    pub clip: Clip,
    /// The player's process and which player it is; `None` when playing
    /// without sound, as the snapshot and the tests do.
    child: Option<(Child, usize)>,
    started: Instant,
}

impl Playing {
    /// Start playing. `silent` goes through the motions with no player and
    /// no sound. `None` if this system has nothing to play it with.
    pub fn start(guid: &str, clip: Clip, silent: bool) -> Option<Playing> {
        let child = match silent {
            true => None,
            false => Some(start(&clip.path, 0)?),
        };
        Some(Playing {
            guid: guid.to_string(),
            clip,
            child,
            started: Instant::now(),
        })
    }

    /// How far in it is, never past the end.
    pub fn elapsed(&self) -> Duration {
        let elapsed = self.started.elapsed();
        self.clip.length.map_or(elapsed, |length| elapsed.min(length))
    }

    pub fn progress(&mut self) -> Progress {
        match &mut self.child {
            Some((child, _)) => match child.try_wait() {
                Ok(None) => Progress::Playing,
                Ok(Some(status)) if status.success() => Progress::Finished,
                _ => Progress::Failed,
            },
            // Without sound it lasts as long as it would have.
            None => match self.started.elapsed() >= self.clip.length.unwrap_or(Duration::from_secs(3)) {
                true => Progress::Finished,
                false => Progress::Playing,
            },
        }
    }

    /// After a player gave up straight away (it could not read the file,
    /// most likely): try the next one this system has, from the start.
    /// False when there is none, or when it failed part way through, where
    /// starting again would only be a surprise.
    pub fn try_another(&mut self) -> bool {
        let Some((_, index)) = self.child else {
            return false;
        };
        if self.started.elapsed() > Duration::from_secs(2) {
            return false;
        }
        match start(&self.clip.path, index + 1) {
            Some(next) => {
                self.child = Some(next);
                self.started = Instant::now();
                true
            }
            None => false,
        }
    }
}

impl Drop for Playing {
    fn drop(&mut self) {
        if let Some((child, _)) = &mut self.child {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

// ----- recording a voice message ----------------------------------------

/// Where `ffmpeg` listens for the microphone, best first.
#[cfg(target_os = "linux")]
const MICROPHONES: [(&str, &str); 2] = [("pulse", "default"), ("alsa", "default")];
#[cfg(target_os = "macos")]
const MICROPHONES: [(&str, &str); 1] = [("avfoundation", ":default")];
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
const MICROPHONES: [(&str, &str); 0] = [];

/// The shortest recording worth keeping: less is a slip of the finger.
const SHORTEST: Duration = Duration::from_millis(700);

/// Start `ffmpeg` recording to `path` from the `from`th microphone on.
/// MP3, because that is what the server turns into a voice message.
fn record(path: &Path, from: usize) -> Option<(Child, usize)> {
    MICROPHONES.iter().enumerate().skip(from).find_map(|(index, (format, device))| {
        Command::new("ffmpeg")
            .args(["-hide_banner", "-loglevel", "error", "-f", format, "-i", device])
            .args(["-ac", "1", "-ar", "44100", "-c:a", "libmp3lame", "-b:a", "64k", "-f", "mp3", "-y"])
            .arg(path)
            // It is told to finish through here.
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .ok()
            .map(|child| (child, index))
    })
}

/// A voice message being recorded. Dropping it throws the recording away.
pub struct Recording {
    /// Where it is being written; removed with this unless handed over.
    path: Option<tempfile::TempPath>,
    /// The recorder; `None` when going through the motions without a
    /// microphone, as the snapshot and the tests do.
    child: Option<(Child, usize)>,
    started: Instant,
}

impl Recording {
    /// Start recording. `silent` records nothing and only keeps time.
    pub fn start(silent: bool) -> Result<Recording, String> {
        let dir = cache_dir().join("recordings");
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let path = tempfile::Builder::new()
            .prefix("voice-")
            .suffix(".mp3")
            .tempfile_in(&dir)
            .map_err(|e| e.to_string())?
            .into_temp_path();
        let child = match silent {
            true => None,
            false => Some(record(&path, 0).ok_or_else(|| {
                match MICROPHONES.is_empty() {
                    true => "Recording is not available on this system".to_string(),
                    false => "Recording needs ffmpeg installed".to_string(),
                }
            })?),
        };
        Ok(Recording { path: Some(path), child, started: Instant::now() })
    }

    pub fn elapsed(&self) -> Duration {
        self.started.elapsed()
    }

    /// Whether it is still recording. A recorder that gives up at once
    /// (no such microphone, most likely) is swapped for the next way of
    /// listening; false once there is none left.
    pub fn check(&mut self) -> bool {
        let Some((child, index)) = &mut self.child else {
            return true;
        };
        if matches!(child.try_wait(), Ok(None)) {
            return true;
        }
        if self.started.elapsed() > Duration::from_secs(2) {
            return false;
        }
        let Some(path) = &self.path else {
            return false;
        };
        match record(path, *index + 1) {
            Some(next) => {
                self.child = Some(next);
                self.started = Instant::now();
                true
            }
            None => false,
        }
    }

    /// Stop, and hand over the recording and how long it runs.
    pub fn finish(mut self) -> Result<(tempfile::TempPath, Duration), String> {
        let length = self.started.elapsed();
        if let Some((mut child, _)) = self.child.take() {
            use std::io::Write;
            // `q` is how ffmpeg is asked to finish the file properly.
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(b"q");
            }
            let asked = Instant::now();
            while matches!(child.try_wait(), Ok(None)) {
                if asked.elapsed() > Duration::from_secs(3) {
                    let _ = child.kill();
                    break;
                }
                std::thread::sleep(Duration::from_millis(15));
            }
            let _ = child.wait();
            let recorded = self.path.as_ref().and_then(|p| std::fs::metadata(p).ok()).map_or(0, |m| m.len());
            if recorded == 0 {
                return Err("Nothing was recorded: is there a microphone?".into());
            }
        }
        if length < SHORTEST {
            return Err("Too short to send: hold on a little longer".into());
        }
        let path = self.path.take().ok_or("The recording has gone")?;
        Ok((path, length))
    }
}

impl Drop for Recording {
    fn drop(&mut self) {
        if let Some((child, _)) = &mut self.child {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

// ----- the demo's voice message -----------------------------------------

/// How long the demo's voice message runs.
pub const DEMO_LENGTH: Duration = Duration::from_secs(4);

/// The demo's voice message, without making the file: enough to draw it.
pub fn demo_clip() -> Clip {
    Clip {
        path: cache_dir().join("demo-voice.wav"),
        length: Some(DEMO_LENGTH),
    }
}

/// Put the demo's voice message on disk so a player can be handed it.
pub fn write_demo(clip: &Clip) -> std::io::Result<()> {
    if clip.path.is_file() {
        return Ok(());
    }
    std::fs::create_dir_all(cache_dir())?;
    std::fs::write(&clip.path, crate::files::wav(&demo_pcm()))
}

/// A made-up voice message has nobody's voice in it, so the demo's is a
/// short run of soft notes instead. 16-bit mono at 44.1 kHz.
fn demo_pcm() -> Vec<u8> {
    const RATE: f32 = 44_100.0;
    // A rising and falling run on a five-note scale, in Hz.
    const NOTES: [f32; 8] = [392.0, 440.0, 523.25, 587.33, 659.25, 783.99, 659.25, 523.25];
    const APART: f32 = 0.36;
    let samples = (RATE * DEMO_LENGTH.as_secs_f32()) as usize;
    let mut pcm = Vec::with_capacity(samples * 2);
    for i in 0..samples {
        let t = i as f32 / RATE;
        let mut value = 0.0;
        for (n, pitch) in NOTES.iter().enumerate() {
            let since = t - n as f32 * APART;
            if since < 0.0 {
                break;
            }
            // Struck, then dying away, with a little brightness on top.
            let envelope = (since / 0.004).min(1.0) * (-since * 4.5).exp();
            let angle = std::f32::consts::TAU * pitch * since;
            value += (angle.sin() + 0.25 * (angle * 4.0).sin() * (-since * 12.0).exp()) * envelope;
        }
        // Fade the very end so it does not click.
        let tail = ((samples - i) as f32 / (RATE * 0.05)).min(1.0);
        let sample = (value * 0.22 * tail).clamp(-1.0, 1.0);
        pcm.extend_from_slice(&((sample * i16::MAX as f32) as i16).to_le_bytes());
    }
    pcm
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shows_lengths_the_way_a_clock_would() {
        assert_eq!(clock(Duration::from_millis(900)), "0:00");
        assert_eq!(clock(Duration::from_secs(7)), "0:07");
        assert_eq!(clock(Duration::from_secs(760)), "12:40");
        assert_eq!(clock(Duration::from_secs(3723)), "1:02:03");
    }

    #[test]
    fn reads_the_length_ffprobe_prints() {
        assert_eq!(seconds("12.538500\n"), Some(Duration::from_secs_f64(12.5385)));
        assert_eq!(seconds("N/A\n"), None);
        assert_eq!(seconds(""), None);
        assert_eq!(seconds("0.000000"), None);
    }

    #[test]
    fn the_demo_voice_message_is_as_long_as_it_says() {
        let wav = crate::files::wav(&demo_pcm());
        // 44 bytes of header, then two bytes a sample.
        let samples = (wav.len() - 44) / 2;
        assert_eq!(samples, 44_100 * DEMO_LENGTH.as_secs() as usize);
        assert!(wav.starts_with(b"RIFF"));
    }

    #[test]
    fn recording_without_a_microphone_keeps_time_and_refuses_a_slip() {
        let mut recording = Recording::start(true).unwrap();
        assert!(recording.check());
        assert!(recording.finish().is_err(), "too short to be meant");
        let recording = Recording::start(true).unwrap();
        std::thread::sleep(SHORTEST + Duration::from_millis(20));
        let (path, length) = recording.finish().unwrap();
        assert!(length >= SHORTEST && path.to_string_lossy().ends_with(".mp3"));
        assert!(path.is_file(), "kept until it is sent or dropped");
        let kept = path.to_path_buf();
        drop(path);
        assert!(!kept.exists());
    }

    #[test]
    fn playing_without_sound_runs_for_the_length_and_stops() {
        let clip = Clip {
            path: PathBuf::from("/nowhere/voice.mp3"),
            length: Some(Duration::from_millis(30)),
        };
        let mut playing = Playing::start("a", clip, true).unwrap();
        assert_eq!(playing.progress(), Progress::Playing);
        // Nothing to fall back to: there was no player in the first place.
        assert!(!playing.try_another());
        std::thread::sleep(Duration::from_millis(40));
        assert_eq!(playing.progress(), Progress::Finished);
        assert_eq!(playing.elapsed(), Duration::from_millis(30));
    }
}
