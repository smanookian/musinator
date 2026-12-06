//! Control socket: `musinator play|pause|toggle|next|prev|stop|status [--json]`,
//! `musinator <files or folders>` and `musinator --bar` talk to the running app over
//! `$XDG_RUNTIME_DIR/musinator.sock` (one JSON line each way). Without
//! `XDG_RUNTIME_DIR` the socket goes in a folder only the user can open:
//! `$TMPDIR/musinator-<uid>/`.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Result, bail};
use crossbeam_channel as cb;
use serde_json::{Value, json};

use crate::engine::{Engine, EngineView};
use crate::model::{fmt_time, khz, markup_escape, plain_text};

pub struct Request {
    pub cmd: String,
    /// Files and folders for "open".
    pub paths: Vec<PathBuf>,
    pub reply: cb::Sender<Value>,
}

/// Where the socket lives. `XDG_RUNTIME_DIR` is private to the user already; the
/// fallback folder in the shared temp folder is checked before it is used.
pub fn socket_path() -> Result<PathBuf> {
    let dir = match std::env::var_os("XDG_RUNTIME_DIR").filter(|d| !d.is_empty()) {
        Some(d) => PathBuf::from(d),
        // SAFETY: getuid has no preconditions and cannot fail.
        None => private_dir(&std::env::temp_dir(), unsafe { libc::getuid() })?,
    };
    Ok(dir.join("musinator.sock"))
}

/// `base/musinator-<uid>`, a folder only `uid` can open. Made with mode 0700 if it
/// is missing. One that is already there must be a real folder (not a link)
/// owned by `uid`: another user could have made it first to catch the socket.
fn private_dir(base: &Path, uid: u32) -> Result<PathBuf> {
    use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
    let dir = base.join(format!("musinator-{uid}"));
    match std::fs::DirBuilder::new().mode(0o700).create(&dir) {
        Ok(()) => return Ok(dir),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(e) => bail!("can't make the folder for Musinator's control socket ({}): {e}", dir.display()),
    }
    let m = std::fs::symlink_metadata(&dir)?;
    if !m.file_type().is_dir() || m.uid() != uid {
        bail!("{} belongs to someone else: remove it, or set XDG_RUNTIME_DIR", dir.display());
    }
    if m.mode() & 0o077 != 0 {
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))?;
    }
    Ok(dir)
}

/// Listen for commands. Fails if another Musinator is running.
pub fn serve() -> Result<cb::Receiver<Request>> {
    let p = socket_path()?;
    if UnixStream::connect(&p).is_ok() {
        bail!("Musinator is already running in another window: close it first, or use that one");
    }
    let _ = std::fs::remove_file(&p);
    let listener = UnixListener::bind(&p)?;
    let (tx, rx) = cb::unbounded();
    std::thread::Builder::new().name("ipc".into()).spawn(move || {
        for conn in listener.incoming().flatten() {
            let tx = tx.clone();
            std::thread::spawn(move || {
                let _ = conn.set_read_timeout(Some(Duration::from_secs(2)));
                let mut line = String::new();
                if BufReader::new(&conn).read_line(&mut line).is_err() {
                    return;
                }
                let v = serde_json::from_str::<Value>(&line).unwrap_or_default();
                let cmd = v["cmd"].as_str().unwrap_or_default().to_string();
                let paths =
                    v["paths"].as_array().map(|a| a.iter().filter_map(|p| p.as_str().map(PathBuf::from)).collect()).unwrap_or_default();
                let (rtx, rrx) = cb::bounded(1);
                if tx.send(Request { cmd, paths, reply: rtx }).is_err() {
                    return;
                }
                if let Ok(v) = rrx.recv_timeout(Duration::from_secs(2)) {
                    let mut w = &conn;
                    let _ = writeln!(w, "{v}");
                }
            });
        }
    })?;
    Ok(rx)
}

pub fn cleanup() {
    if let Ok(p) = socket_path() {
        let _ = std::fs::remove_file(p);
    }
}

/// Send one command to the running app.
pub fn call(cmd: &str) -> Result<Value> {
    send(json!({ "cmd": cmd }))
}

/// Ask the running app to play these files and folders.
pub fn open(paths: &[PathBuf]) -> Result<Value> {
    send(json!({ "cmd": "open", "paths": paths }))
}

fn send(msg: Value) -> Result<Value> {
    let mut s = UnixStream::connect(socket_path()?).map_err(|_| anyhow::anyhow!("Musinator is not running"))?;
    s.set_read_timeout(Some(Duration::from_secs(3)))?;
    writeln!(s, "{msg}")?;
    let mut line = String::new();
    BufReader::new(&s).read_line(&mut line)?;
    if line.trim().is_empty() {
        anyhow::bail!("Musinator did not answer");
    }
    Ok(serde_json::from_str(&line)?)
}

pub fn status(e: &Engine) -> Value {
    status_view(&e.view())
}

pub fn status_view(v: &EngineView) -> Value {
    let s = v.snapshot();
    let (shuffle, repeat, queue_len) = {
        let q = v.queue().lock();
        (q.shuffle, q.repeat.label(), q.up_next().len())
    };
    let out_rate = v.output_rate();
    let mut j = json!({
        "running": true,
        "state": s.state.label(),
        "volume": (s.volume * 100.0).round() as u32,
        "shuffle": shuffle,
        "repeat": repeat,
        "up_next": queue_len,
    });
    if let Some(t) = &s.track {
        let pos = v.position().as_secs_f64();
        let f = s.format.clone().unwrap_or_default();
        let resampled = out_rate != 0 && f.sample_rate != 0 && out_rate != f.sample_rate;
        j["title"] = json!(t.display_title());
        j["artist"] = json!(t.artist);
        j["album"] = json!(t.album);
        j["file"] = json!(t.r.as_ref().map(|r| r.id.clone()));
        j["position"] = json!((pos * 10.0).round() / 10.0);
        j["duration"] = json!(t.duration_ms.map(|d| d as f64 / 1000.0));
        j["format"] = json!({
            "codec": f.codec, "sample_rate": f.sample_rate, "bits": f.bits, "channels": f.channels,
            "output_rate": out_rate, "resampled": resampled, "latency_ms": v.latency().as_millis() as u64,
            "bit_perfect": !resampled && out_rate != 0 && s.volume >= 1.0 && s.gain_db.is_none(),
        });
        j["gain_db"] = json!(s.gain_db.map(|g| (g as f64 * 10.0).round() / 10.0));
    }
    j
}

/// Text for `musinator status`.
pub fn status_text(v: &Value) -> String {
    let state = v["state"].as_str().unwrap_or("stopped");
    let Some(title) = v["title"].as_str().map(plain_text) else { return format!("{state} · nothing playing") };
    let icon = match state {
        "playing" => "▶",
        "paused" => "⏸",
        _ => "■",
    };
    let pos = fmt_time((v["position"].as_f64().unwrap_or(0.0) * 1000.0) as u64);
    let dur = v["duration"].as_f64().map(|d| fmt_time((d * 1000.0) as u64)).unwrap_or_else(|| "--:--".into());
    let f = &v["format"];
    let rate = khz(f["sample_rate"].as_u64().unwrap_or(0) as u32);
    let mut fmt = match f["bits"].as_u64() {
        Some(b) => format!("{} {b}/{rate}", f["codec"].as_str().unwrap_or("")),
        None => format!("{} {rate}", f["codec"].as_str().unwrap_or("")),
    };
    if f["resampled"].as_bool() == Some(true) {
        fmt.push_str(&format!(" → {} kHz", khz(f["output_rate"].as_u64().unwrap_or(0) as u32)));
    }
    if f["resampled"].as_bool() != Some(true) {
        fmt.push_str(" kHz");
    }
    format!("{icon} {title} — {}  {pos} / {dur}  ({fmt}, vol {}%)", plain_text(v["artist"].as_str().unwrap_or("")), v["volume"])
}

/// One line of bar JSON. Empty line when idle. `markup`: Waybar reads `text` and
/// `tooltip` as Pango markup, so `&`, `<` and `>` from tags are escaped; the
/// Omarchy bar shows plain text and gets them as they are.
pub fn bar_line(markup: bool) -> String {
    match call("status") {
        Ok(v) => bar_json(&v, markup),
        Err(_) => String::new(),
    }
}

fn bar_json(v: &Value, markup: bool) -> String {
    let state = v["state"].as_str().unwrap_or("stopped");
    let Some(title) = v["title"].as_str() else { return String::new() };
    if state == "stopped" {
        return String::new();
    }
    let artist = v["artist"].as_str().unwrap_or("");
    let pos = fmt_time((v["position"].as_f64().unwrap_or(0.0) * 1000.0) as u64);
    let icon = if state == "playing" { "♪" } else { "⏸" };
    let short =
        |s: &str, n: usize| if s.chars().count() > n { format!("{}…", s.chars().take(n - 1).collect::<String>()) } else { s.to_string() };
    let text = if artist.is_empty() {
        format!("{icon} {}  {pos}", short(title, 40))
    } else {
        format!("{icon} {} · {}  {pos}", short(title, 32), short(artist, 24))
    };
    let tooltip = format!("{}\n{} — {}\n{}", title, artist, v["album"].as_str().unwrap_or(""), status_text(v));
    let (text, tooltip) = if markup { (markup_escape(&text), markup_escape(&tooltip)) } else { (text, tooltip) };
    json!({ "text": text, "tooltip": tooltip, "class": state, "alt": state }).to_string()
}

#[cfg(test)]
mod tests {
    use super::{bar_json, private_dir, status_text};
    use std::os::unix::fs::{MetadataExt, PermissionsExt};

    #[test]
    fn socket_folder_is_private_and_owned() {
        let base = tempfile::tempdir().unwrap();
        let me = std::fs::metadata(base.path()).unwrap().uid();
        let dir = private_dir(base.path(), me).unwrap();
        assert_eq!(std::fs::metadata(&dir).unwrap().permissions().mode() & 0o777, 0o700);
        // Ours already, but opened up: closed again.
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o777)).unwrap();
        assert_eq!(private_dir(base.path(), me).unwrap(), dir);
        assert_eq!(std::fs::metadata(&dir).unwrap().permissions().mode() & 0o777, 0o700);
        // A folder with someone's name that another user made first: refused.
        let other = me + 1;
        std::fs::create_dir(base.path().join(format!("musinator-{other}"))).unwrap();
        assert!(private_dir(base.path(), other).is_err());
    }

    #[test]
    fn a_link_in_place_of_the_socket_folder_is_refused() {
        let base = tempfile::tempdir().unwrap();
        let me = std::fs::metadata(base.path()).unwrap().uid();
        let elsewhere = base.path().join("elsewhere");
        std::fs::create_dir(&elsewhere).unwrap();
        std::os::unix::fs::symlink(&elsewhere, base.path().join(format!("musinator-{me}"))).unwrap();
        assert!(private_dir(base.path(), me).is_err());
    }

    fn playing(title: &str) -> serde_json::Value {
        serde_json::json!({ "state": "playing", "title": title, "artist": "Hanna & Barbera", "album": "<Live>", "position": 3.0,
            "format": { "codec": "MP3", "sample_rate": 44100 }, "volume": 70 })
    }

    #[test]
    fn waybar_gets_tags_escaped_the_omarchy_bar_plain() {
        let w: serde_json::Value = serde_json::from_str(&bar_json(&playing("Tom & Jerry <Live>"), true)).unwrap();
        assert!(w["text"].as_str().unwrap().contains("Tom &amp; Jerry &lt;Live&gt;"), "{w}");
        assert!(w["tooltip"].as_str().unwrap().contains("Hanna &amp; Barbera — &lt;Live&gt;"), "{w}");
        assert!(!w["tooltip"].as_str().unwrap().contains("& "), "nothing left unescaped: {w}");
        let o: serde_json::Value = serde_json::from_str(&bar_json(&playing("Tom & Jerry <Live>"), false)).unwrap();
        assert!(o["text"].as_str().unwrap().contains("Tom & Jerry <Live>"), "{o}");
    }

    #[test]
    fn status_drops_escape_sequences_from_tags() {
        let s = status_text(&playing("Evil\u{1b}]0;pwned\u{7}Song\u{9b}2J"));
        assert!(!s.chars().any(char::is_control), "{s:?}");
        assert!(s.contains("Evil]0;pwnedSong2J"), "{s:?}");
    }
}
