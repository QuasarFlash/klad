use crate::{places, report};
use klad_core::bundle::{now_ms, write_atomic};
use posthog::{CaptureExceptionOptions, ClientOptionsBuilder, ErrorTrackingOptionsBuilder, Event};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, OnceLock, mpsc};
use std::time::Duration;
use uuid::Uuid;

const TOKEN: Option<&str> = option_env!("KLAD_POSTHOG_TOKEN");
const HOST: &str = "https://eu.i.posthog.com";
const MAX_PENDING: usize = 64;
const WEEK: u64 = 7 * 86400 * 1000;
const SESSION: &str = "KLAD_LAUNCH_ID";
static RUN: OnceLock<Run> = OnceLock::new();

struct Run {
    id: Uuid,
    dir: PathBuf,
    wake: mpsc::SyncSender<()>,
    errors: AtomicU32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) enum Kind {
    Launch,
    Ready,
    GraphicsFailure(u32),
    NativeExit(u32),
    StartupError,
    Panic(String),
    EditorError(String),
}

impl Kind {
    fn name(&self) -> &'static str {
        match self {
            Self::Launch => "editor_launched",
            Self::Ready => "editor_ready",
            Self::GraphicsFailure(_) => "GraphicsStartupFailure",
            Self::NativeExit(_) => "EditorProcessExit",
            Self::StartupError => "EditorStartupError",
            Self::Panic(_) => "RustPanic",
            Self::EditorError(_) => "EditorError",
        }
    }

    fn issue(&self) -> Option<String> {
        let detail = match self {
            Self::Launch | Self::Ready => return None,
            Self::GraphicsFailure(code) | Self::NativeExit(code) => format!("0x{code:08X}"),
            Self::StartupError => return Some(self.name().into()),
            Self::Panic(place) | Self::EditorError(place) => place.clone(),
        };
        Some(format!("{} {detail}", self.name()))
    }
}

#[derive(Serialize, Deserialize)]
struct Record {
    id: Uuid,
    launch: Uuid,
    version: String,
    time: u64,
    kind: Kind,
    graphics: Option<String>,
}

fn disabled(dir: &Path) -> bool {
    dir.join("disabled").try_exists().unwrap_or(true)
}

pub(crate) fn enabled() -> Option<bool> {
    RUN.get().map(|run| !disabled(&run.dir))
}

fn files(dir: &Path) -> Vec<PathBuf> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.extension().is_some_and(|ext| ext == "json")
                && p.file_stem()
                    .is_some_and(|s| Uuid::try_parse_ascii(s.as_encoded_bytes()).is_ok())
        })
        .collect()
}

fn allow(dir: &Path, yes: bool) -> anyhow::Result<()> {
    let flag = dir.join("disabled");
    if yes {
        if flag.exists() {
            fs::remove_file(flag)?;
        }
    } else {
        write_atomic(&flag, b"off")?;
        files(dir).iter().for_each(|p| {
            let _ = fs::remove_file(p);
        });
    }
    Ok(())
}

pub(crate) fn set_enabled(yes: bool) -> anyhow::Result<()> {
    if let Some(run) = RUN.get() {
        allow(&run.dir, yes)?;
    }
    Ok(())
}

fn project_token(token: Option<&str>) -> Option<&str> {
    token.map(str::trim).filter(|s| s.starts_with("phc_") && s.len() > 4)
}

pub(crate) fn start() {
    let Some(token) = project_token(TOKEN) else { return };
    if cfg!(any(test, debug_assertions))
        || crate::updates::site() != Some("https://klad.studio")
        || std::env::var_os("KLAD_NO_TELEMETRY").is_some()
    {
        return;
    }
    let Some(dir) = places::config().map(|p| p.join("klad/telemetry")) else {
        return;
    };
    let inherited = std::env::var(SESSION).ok().and_then(|s| Uuid::parse_str(&s).ok());
    #[cfg(windows)]
    if inherited.is_some() {
        unsafe { std::env::remove_var(SESSION) };
    }
    let (wake, rx) = mpsc::sync_channel(1);
    let run = Run {
        id: inherited.unwrap_or_else(Uuid::new_v4),
        dir: dir.clone(),
        wake,
        errors: AtomicU32::new(0),
    };
    if RUN.set(run).is_err() {
        return;
    }
    let _ = std::thread::Builder::new()
        .name("klad diagnostics".into())
        .spawn(move || {
            while rx.recv().is_ok() {
                std::thread::sleep(Duration::from_millis(300));
                let _ = drain(&dir, |batch| deliver(batch, token));
            }
        });
    if inherited.is_none() {
        record(Kind::Launch, None);
    }
}

#[cfg(windows)]
pub(crate) fn inherit(command: &mut std::process::Command) {
    if let Some(run) = RUN.get() {
        command.env(SESSION, run.id.to_string());
    }
}

pub(crate) fn location(place: &std::panic::Location<'_>) -> String {
    let file = place.file().rsplit(['/', '\\']).next().unwrap_or("unknown");
    format!("{file}:{}", place.line())
}

pub(crate) fn record(kind: Kind, graphics: Option<String>) {
    let Some(run) = RUN.get() else { return };
    if disabled(&run.dir) || (matches!(kind, Kind::EditorError(_)) && run.errors.fetch_add(1, Ordering::Relaxed) >= 5) {
        return;
    }
    let event = Record {
        id: Uuid::new_v4(),
        launch: run.id,
        version: env!("CARGO_PKG_VERSION").into(),
        time: now_ms(),
        kind,
        graphics,
    };
    if let Ok(bytes) = serde_json::to_vec(&event) {
        let path = run.dir.join(format!("{}.json", event.id));
        if write_atomic(&path, &bytes).is_ok() {
            if disabled(&run.dir) {
                let _ = fs::remove_file(path);
            } else {
                let _ = run.wake.try_send(());
            }
        }
    }
}

fn drain(dir: &Path, send: impl FnOnce(&[Record]) -> anyhow::Result<()>) -> anyhow::Result<()> {
    let lock = fs::OpenOptions::new()
        .create(true)
        .read(true)
        .append(true)
        .open(dir.join("sending"))?;
    lock.lock()?;
    let mut batch = Vec::new();
    for path in files(dir) {
        let parsed = fs::read(&path)
            .ok()
            .and_then(|b| serde_json::from_slice::<Record>(&b).ok());
        match parsed {
            Some(r) if now_ms().saturating_sub(r.time) < WEEK && path == dir.join(format!("{}.json", r.id)) => {
                batch.push(r)
            }
            _ => {
                let _ = fs::remove_file(path);
            }
        }
    }
    batch.sort_by_key(|r| std::cmp::Reverse(r.time));
    for r in batch.drain(MAX_PENDING.min(batch.len())..) {
        let _ = fs::remove_file(dir.join(format!("{}.json", r.id)));
    }
    if !batch.is_empty() && !disabled(dir) {
        send(&batch)?;
        for r in batch {
            let _ = fs::remove_file(dir.join(format!("{}.json", r.id)));
        }
    }
    Ok(())
}

fn enqueue(client: &posthog::Client, r: &Record, system: &str) -> anyhow::Result<()> {
    let props = [
        ("$app_version", r.version.clone()),
        ("$os", std::env::consts::OS.into()),
        ("system", system.into()),
        ("occurred_at", report::stamp(r.time / 1000)),
        ("record_id", r.id.to_string()),
        ("graphics", r.graphics.clone().unwrap_or_default()),
    ];
    if let Some(issue) = r.kind.issue() {
        let mut options = CaptureExceptionOptions::new()
            .distinct_id(r.launch.to_string())
            .option("process_person_profile", false)?
            .property("$geoip_disable", true)?
            .property("$issue_name", &issue)?
            .fingerprint(format!("klad-{issue}"));
        for (key, value) in props {
            options = options.property(key, value)?;
        }
        client.capture_exception_with(&std::io::Error::other(issue), options)?;
    } else {
        let mut event = Event::new(r.kind.name().to_owned(), r.launch.to_string());
        event.insert_option("process_person_profile", false)?;
        event.insert_prop("$geoip_disable", true)?;
        for (key, value) in props {
            event.insert_prop(key, value)?;
        }
        client.capture(event);
    }
    Ok(())
}

fn options(token: &str, failed: Arc<AtomicBool>) -> anyhow::Result<ClientOptionsBuilder> {
    let mut options = ClientOptionsBuilder::default();
    options
        .api_key(token.to_owned())
        .host(HOST)
        .blocking_http_client(
            reqwest::blocking::Client::builder()
                .timeout(Duration::from_secs(5))
                .redirect(reqwest::redirect::Policy::none())
                .build()?,
        )
        .error_tracking(
            ErrorTrackingOptionsBuilder::default()
                .capture_stacktrace(false)
                .build()?,
        )
        .max_capture_attempts(1)
        .before_send(|mut e| {
            if enabled() == Some(false) {
                return None;
            }
            let id = e.remove_prop("record_id")?;
            e.set_uuid(Uuid::parse_str(id.as_str()?).ok()?);
            Some(e)
        })
        .on_error(move |_| failed.store(true, Ordering::Relaxed));
    Ok(options)
}

fn deliver(batch: &[Record], token: &str) -> anyhow::Result<()> {
    let failed = Arc::new(AtomicBool::new(false));
    let client = posthog::client(options(token, failed.clone())?.build()?);
    let system = report::system();
    for r in batch.iter().rev() {
        enqueue(&client, r, &system)?;
    }
    client.flush();
    client.shutdown();
    anyhow::ensure!(!failed.load(Ordering::Relaxed), "delivery failed");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_configured_project_token_enables_reporting() {
        for token in [None, Some(""), Some("  "), Some("phc_"), Some("personal_key")] {
            assert!(project_token(token).is_none());
        }
        assert_eq!(project_token(Some(" phc_test ")), Some("phc_test"));
    }

    fn example(kind: Kind) -> Record {
        Record {
            id: Uuid::new_v4(),
            launch: Uuid::new_v4(),
            version: "1.0.6".into(),
            time: now_ms(),
            kind,
            graphics: Some("Dx12 NVIDIA RTX 4050".into()),
        }
    }

    fn store(dir: &Path, event: &Record) {
        write_atomic(
            &dir.join(format!("{}.json", event.id)),
            &serde_json::to_vec(event).unwrap(),
        )
        .unwrap();
    }

    #[test]
    fn offline_retries_keep_the_same_event_and_opting_out_clears_the_queue() {
        let dir = std::env::temp_dir().join(Uuid::new_v4().to_string());
        assert!(!disabled(&dir));
        let event = example(Kind::Launch);
        store(&dir, &event);
        let error = drain(&dir, |_| anyhow::bail!("offline")).unwrap_err();
        assert_eq!(error.to_string(), "offline");
        assert_eq!(files(&dir).len(), 1);
        drain(&dir, |batch| {
            assert_eq!(batch[0].id, event.id);
            Ok(())
        })
        .unwrap();
        assert!(files(&dir).is_empty());
        store(&dir, &event);
        allow(&dir, false).unwrap();
        assert!(disabled(&dir) && files(&dir).is_empty());
        store(&dir, &event);
        drain(&dir, |_| panic!("sent while disabled")).unwrap();
        allow(&dir, true).unwrap();
        assert!(!disabled(&dir));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_queue_limits_backlog_and_expires_old_reports() {
        let dir = std::env::temp_dir().join(Uuid::new_v4().to_string());
        let mut old = example(Kind::Ready);
        old.time -= WEEK;
        store(&dir, &old);
        drain(&dir, |_| panic!("sent expired record")).unwrap();
        for _ in 0..MAX_PENDING + 2 {
            store(&dir, &example(Kind::Launch));
        }
        drain(&dir, |batch| {
            assert_eq!(batch.len(), MAX_PENDING);
            Ok(())
        })
        .unwrap();
        assert!(files(&dir).is_empty());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn sdk_reports_exceptions_without_profiles_or_raw_stack_frames() {
        let (tx, rx) = mpsc::channel();
        let config = options("phc_test", Arc::new(AtomicBool::new(false)))
            .unwrap()
            .host("http://127.0.0.1:1")
            .before_send(move |e| {
                tx.send(e).unwrap();
                None
            })
            .build()
            .unwrap();
        let client = posthog::client(config);
        let mut r = example(Kind::Launch);
        for kind in [
            Kind::Launch,
            Kind::Ready,
            Kind::GraphicsFailure(0xc0000005),
            Kind::NativeExit(101),
            Kind::Panic(location(std::panic::Location::caller())),
            Kind::EditorError("editor.rs:42".into()),
        ] {
            r.kind = kind;
            r.id = Uuid::new_v4();
            enqueue(&client, &r, "Windows").unwrap();
        }
        client.flush();
        client.shutdown();
        let sent: Vec<_> = rx.try_iter().collect();
        assert_eq!(sent.len(), 6);
        assert_eq!(sent[0].event_name(), "editor_launched");
        assert_eq!(sent[1].event_name(), "editor_ready");
        for event in &sent {
            assert_eq!(event.options()["process_person_profile"], false);
            assert_eq!(event.properties()["$geoip_disable"], true);
            assert_eq!(event.distinct_id(), r.launch.to_string());
            assert!(!event.properties().contains_key("record_id"));
        }
        for event in &sent[2..] {
            assert_eq!(event.event_name(), "$exception");
            let list = &event.properties()["$exception_list"];
            assert!(list[0]["stacktrace"].is_null());
            assert!(!list.to_string().contains("crates/app"));
        }
        assert!(
            sent[2].properties()["$exception_list"]
                .to_string()
                .contains("0xC0000005")
        );
    }
}
