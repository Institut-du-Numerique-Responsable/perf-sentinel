//! Per-window `Report` archive writer for the daemon: NDJSON output
//! with size rotation, count-based pruning, bounded mpsc channel with
//! drop-on-full policy. See `docs/design/08-PERIODIC-DISCLOSURE.md`.

use std::ffi::OsStr;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use thiserror::Error;
use tokio::sync::mpsc::{self, Receiver, Sender, error::TrySendError};
use tokio::task::JoinHandle;

use crate::config::DaemonArchiveConfig;
use crate::report::Report;
use crate::report::metrics::{ArchiveDropReason, MetricsState};
use crate::report::periodic::hasher::{ARCHIVE_CHAIN_SEED, archive_chain_hash};

use super::rollup_writer::RollupWriter;
use std::sync::Arc;

const CHANNEL_CAPACITY: usize = 256;

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ArchiveError {
    #[error("failed to open archive file {path}: {source}")]
    Open {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("archive path {path} is a symlink or another reparse point, refusing to follow")]
    SymlinkRefused { path: String },
}

/// Owned snapshot of one scoring window, serialised by the writer task.
pub struct OwnedArchive {
    pub ts: Timestamp,
    pub report: Report,
}

#[derive(Debug)]
pub struct ArchiveHandle {
    pub tx: Sender<OwnedArchive>,
    pub join: JoinHandle<()>,
}

/// Try to push a window to the writer without blocking. A full or
/// closed channel drops the window, counted on
/// `perf_sentinel_archive_windows_dropped_total` and logged. Free
/// function so the analysis worker can call it on a cloned `Sender`
/// without holding the `ArchiveHandle` (whose `join` stays with
/// `daemon::run`).
pub fn try_send(tx: &Sender<OwnedArchive>, archive: OwnedArchive, metrics: &MetricsState) {
    match tx.try_send(archive) {
        Ok(()) => {}
        Err(TrySendError::Full(_)) => {
            metrics.record_archive_drop(ArchiveDropReason::ChannelFull);
            tracing::warn!(
                "archive channel full, dropping window (see \
                 perf_sentinel_archive_windows_dropped_total)"
            );
        }
        Err(TrySendError::Closed(_)) => {
            metrics.record_archive_drop(ArchiveDropReason::WriterExited);
            tracing::warn!(
                "archive writer task has exited, dropping window (see \
                 perf_sentinel_archive_windows_dropped_total)"
            );
        }
    }
}

/// Spawn the archive writer task and return its sender.
///
/// # Errors
///
/// [`ArchiveError::Open`] on open failure, [`ArchiveError::SymlinkRefused`]
/// when the configured path is a symlink, or on Windows any other reparse point (operator must point to a real
/// file the daemon owns).
pub fn spawn(
    cfg: &DaemonArchiveConfig,
    metrics: Arc<MetricsState>,
) -> Result<ArchiveHandle, ArchiveError> {
    let path = PathBuf::from(&cfg.path);
    refuse_symlink(&path)?;
    let windows = if cfg.windows {
        let mut file = open_append(&path)?;
        terminate_incomplete_line(&mut file).map_err(|source| ArchiveError::Open {
            path: path.display().to_string(),
            source,
        })?;
        let (prev, seq) = resume_chain(&path);
        Some(WindowSink {
            bytes_written: metadata_len(&path),
            path: path.clone(),
            file,
            cap_bytes: cfg.max_size_mb.saturating_mul(1_048_576),
            max_files: cfg.max_files,
            prev,
            seq,
        })
    } else {
        probe_rollup_dir(&path)?;
        None
    };
    let retention_days = cfg.rollup_retention_days;
    let (tx, rx) = mpsc::channel::<OwnedArchive>(CHANNEL_CAPACITY);
    let join = tokio::task::spawn_blocking(move || {
        let rollups = RollupWriter::open(
            &path,
            retention_days,
            metrics.archive_drops_total(),
            &metrics,
        );
        run_writer(rx, windows, rollups, &metrics);
    });
    Ok(ArchiveHandle { tx, join })
}

fn refuse_symlink(path: &Path) -> Result<(), ArchiveError> {
    if is_symlink(path) {
        return Err(ArchiveError::SymlinkRefused {
            path: path.display().to_string(),
        });
    }
    Ok(())
}

/// Whether `path` is a regular file, without following it. A FIFO, a
/// socket or a device (`/dev/stdout` in a container) is not, and reading
/// one back at startup would block.
pub(super) fn is_regular_file(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_file())
}

/// [`is_regular_file`], and on Unix owned by this process: a file another
/// user planted in the archive directory is neither read nor deleted.
pub(super) fn is_owned_regular_file(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_file() && owned(&meta))
}

#[cfg(unix)]
use crate::unix_owner::{current_euid, owned};

#[cfg(not(unix))]
fn owned(_meta: &std::fs::Metadata) -> bool {
    true
}

/// Open `path` read-only when it is a regular file this process owns: no
/// symlink, no FIFO (opened non-blocking, so one cannot hang the open), no
/// file another user planted in a shared directory.
pub(super) fn open_owned_regular(path: &Path) -> std::io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    #[cfg(not(unix))]
    no_follow(&mut options);
    let file = options.open(path)?;
    let meta = file.metadata()?;
    if !meta.is_file() || is_reparse_point(&meta) || !owned(&meta) {
        return Err(std::io::Error::other(
            "not a regular file owned by this user, refusing to read it",
        ));
    }
    Ok(file)
}

/// Whether `path` is a symlink, without following it. Shared with the
/// incident appender, which refuses the same thing under its own error.
pub(super) fn is_symlink(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_symlink())
}

/// Stop at a symlink on the last path component instead of following
/// it, so nothing sits between `is_symlink` and the open. `O_NOFOLLOW`
/// fails the open on Unix. Windows has no such flag: the open lands on
/// the reparse point itself and `is_reparse_point` judges the handle.
pub(super) fn no_follow(options: &mut OpenOptions) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.custom_flags(libc::O_NOFOLLOW);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt as _;
        // FILE_FLAG_OPEN_REPARSE_POINT
        options.custom_flags(0x0020_0000);
    }
}

/// Whether the handle `no_follow` opened carries a reparse point. On
/// Windows that is a symlink or a junction, but also a cloud sync
/// placeholder, a `compact /exe` file or a dedup stub, all refused: a
/// handle opened past the owning filter must not be written through.
/// Always false off Windows, where the open already failed.
pub(crate) fn is_reparse_point(metadata: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt as _;
        // FILE_ATTRIBUTE_REPARSE_POINT
        metadata.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    {
        let _ = metadata;
        false
    }
}

pub(super) fn open_append(path: &Path) -> Result<File, ArchiveError> {
    let open_error = |source| ArchiveError::Open {
        path: path.display().to_string(),
        source,
    };
    let mut options = OpenOptions::new();
    options.create(true).read(true).append(true);
    // The window Reports hold every finding, endpoint and normalized SQL
    // shape, so they are no more readable than the acks stored beside them.
    // A file already there is tightened to owner-only below, and refused
    // when another user owns it.
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.mode(0o600);
    }
    no_follow(&mut options);
    let file = options.open(path).map_err(open_error)?;
    let meta = file.metadata().map_err(open_error)?;
    if is_reparse_point(&meta) {
        return Err(ArchiveError::SymlinkRefused {
            path: path.display().to_string(),
        });
    }
    if !meta.is_file() {
        return Err(open_error(std::io::Error::other("not a regular file")));
    }
    #[cfg(unix)]
    tighten_to_owner_only(&file, "window archive").map_err(open_error)?;
    Ok(file)
}

/// With the window lines off nothing else opens a file before the writer
/// thread runs, so check here that the rollups' directory takes one: the
/// snapshot's temporary file, created and removed.
fn probe_rollup_dir(archive_path: &Path) -> Result<(), ArchiveError> {
    let dir = super::rollup_writer::rollup_dir(archive_path);
    let probe = dir.join(".perf-sentinel-rollup-probe.tmp");
    open_truncate(&probe).map_err(|source| ArchiveError::Open {
        path: dir.display().to_string(),
        source,
    })?;
    let _ = std::fs::remove_file(probe);
    Ok(())
}

/// Owner-only, no-follow, truncating open for the rollup snapshot's
/// temporary file.
pub(crate) fn open_truncate(path: &Path) -> std::io::Result<File> {
    let mut options = OpenOptions::new();
    options.create(true).write(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.mode(0o600);
    }
    no_follow(&mut options);
    let file = options.open(path)?;
    #[cfg(unix)]
    tighten_to_owner_only(&file, "rollup temporary file")?;
    Ok(file)
}

/// Bring an existing file back to owner-only, or refuse it.
///
/// `mode(0o600)` applies on creation, so a file that was already there can
/// carry group or world bits. Mounting a Kubernetes volume under an
/// `fsGroup` adds them to the files already on it, which is not the threat
/// this guard is for: the daemon created that file and still owns it.
///
/// The tightening is an `fchmod` on the handle already opened with
/// `no_follow`, so no path is resolved a second time and a swap between the
/// open and the chmod cannot land. It succeeds for the file's owner and fails
/// for anyone else. This daemon must not write its detail and templates into
/// a file another user owns.
///
/// # Errors
///
/// The mode could not be read, or the file is not ours to tighten.
#[cfg(unix)]
pub(crate) fn tighten_to_owner_only(file: &File, what: &str) -> std::io::Result<()> {
    use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
    let meta = file.metadata()?;
    // Root can chmod any file, so the failing fchmod alone does not keep
    // root from writing into a file another user planted.
    if meta.uid() != current_euid()? {
        return Err(std::io::Error::other(format!(
            "{what} belongs to another user, refusing to write to it"
        )));
    }
    let mode = meta.permissions().mode() & 0o777;
    if mode & 0o077 != 0 {
        file.set_permissions(std::fs::Permissions::from_mode(0o600))
            .map_err(|source| {
                std::io::Error::other(format!(
                    "{what} has mode {mode:o} and is not ours to tighten to 0600: {source}"
                ))
            })?;
    }
    Ok(())
}

/// Keep a crash-truncated record from being joined to the next window.
/// A complete JSON value that only missed its newline stays usable. A
/// partial value becomes one malformed line that disclosure can skip.
pub(super) fn terminate_incomplete_line(file: &mut File) -> std::io::Result<()> {
    let len = file.metadata()?.len();
    if len == 0 {
        return Ok(());
    }
    file.seek(SeekFrom::Start(len - 1))?;
    let mut last = [0];
    file.read_exact(&mut last)?;
    if last[0] != b'\n' {
        file.write_all(b"\n")?;
    }
    Ok(())
}

fn metadata_len(path: &Path) -> u64 {
    std::fs::metadata(path).map_or(0, |m| m.len())
}

// Synchronous buffered I/O on a dedicated blocking thread: producers
// drop-on-full via try_send so a stalled filesystem never blocks the
// analysis path, and rotation runs once per cap_bytes (rare). It is a
// blocking thread rather than a runtime worker because every call in here
// parks the caller, a truncation and a rotation included. A worker parked
// on a slow disk stops polling every other task it holds.
fn run_writer(
    mut rx: Receiver<OwnedArchive>,
    mut windows: Option<WindowSink>,
    mut rollups: RollupWriter,
    metrics: &Arc<MetricsState>,
) {
    while let Some(archive) = rx.blocking_recv() {
        rollups.observe(
            archive.ts,
            &archive.report,
            metrics.archive_drops_total(),
            metrics,
        );
        if let Some(sink) = windows.as_mut() {
            sink.write(&archive, metrics);
        }
    }
    rollups.shutdown(metrics.archive_drops_total(), metrics);
}

/// The window file and its chain head.
struct WindowSink {
    path: PathBuf,
    file: File,
    bytes_written: u64,
    cap_bytes: u64,
    max_files: u32,
    prev: String,
    seq: u64,
}

impl WindowSink {
    fn write(&mut self, archive: &OwnedArchive, metrics: &MetricsState) {
        let line = match serialize_envelope(
            archive,
            &self.prev,
            self.seq,
            metrics.archive_drops_total(),
        ) {
            Ok(line) => line,
            Err(err) => {
                metrics.record_archive_drop(ArchiveDropReason::SerializeError);
                tracing::warn!(
                    error = %err,
                    "archive serialization failed, dropping window (see \
                     perf_sentinel_archive_windows_dropped_total)"
                );
                return;
            }
        };
        if let Err(err) = write_line(&mut self.file, &line) {
            // A failed write can still have landed part of the line, so the
            // file is cut back to the last complete window. Leaving the
            // fragment there would publish an I/O error as tampering.
            metrics.record_archive_drop(ArchiveDropReason::WriteError);
            tracing::warn!(
                error = %err,
                "archive write failed, dropping line (see \
                 perf_sentinel_archive_windows_dropped_total)"
            );
            if let Err(err) = self.file.set_len(self.bytes_written) {
                tracing::warn!(error = %err, "archive truncation after a failed write failed");
                // The fragment stays: seal it and resync the count, or a
                // later truncation would cut into a complete window. The
                // resync must read the fd, not the path: a rename under the
                // writer would map a path stat to 0 and a later set_len(0)
                // would destroy the archive. On a stat error, keep the old
                // count: it marks the last complete window.
                let _ = terminate_incomplete_line(&mut self.file);
                self.bytes_written = self.file.metadata().map_or(self.bytes_written, |m| m.len());
            }
            return;
        }
        if let Some(hash) = extract_hash(&line) {
            self.prev = hash;
        }
        self.seq = self.seq.saturating_add(1);
        self.bytes_written = self.bytes_written.saturating_add(line.len() as u64 + 1);
        if self.cap_bytes > 0 && self.bytes_written >= self.cap_bytes {
            match rotate(&self.path, &mut self.file, self.max_files) {
                // A rotated file opens a fresh chain: the reader treats a
                // seed-rooted first line as a start, not as a break.
                Ok(()) => {
                    self.bytes_written = 0;
                    self.prev = ARCHIVE_CHAIN_SEED.to_string();
                    self.seq = 0;
                }
                Err(err) => {
                    tracing::warn!(error = %err, "archive rotation failed, continuing on current file");
                }
            }
        }
    }
}

/// Serialise one window and chain it to `prev`.
///
/// `hash` covers `{ts, report, prev, seq}` in canonical form, so editing
/// any of them breaks it. `prev` ties the line to its predecessor, so
/// removing or reordering a line breaks the next one. `seq` pins the line's
/// position so a break says how many lines are off, not only that one is.
/// A tail cut cleanly off the file stays invisible to both: what remains
/// is a shorter self-consistent chain, and only an anchor kept outside the
/// file can see it. It detects tampering after the fact, not an insincere
/// writer: whoever owns the daemon can rewrite the whole chain.
///
/// `drops` is the daemon-lifetime cumulative drop count at write time
/// (see `MetricsState::archive_drops_total`). Two consecutive lines
/// whose `drops` differ bracket the loss between them, which is how the
/// disclosure aggregator counts the windows a period lost without a
/// Prometheus scrape. Cumulative rather than per-line: a burst of drops
/// with no subsequent write still shows on the next line that does land.
fn serialize_envelope(
    archive: &OwnedArchive,
    prev: &str,
    seq: u64,
    drops: u64,
) -> Result<String, serde_json::Error> {
    let body = serde_json::json!({
        "ts": crate::time::rfc3339(archive.ts),
        "report": &archive.report,
        "prev": prev,
        "seq": seq,
        "drops": drops,
    });
    let hash = archive_chain_hash(&body)?;
    let mut line = body;
    if let Some(obj) = line.as_object_mut() {
        obj.insert("hash".to_string(), serde_json::Value::String(hash));
    }
    serde_json::to_string(&line)
}

/// Chain head already on disk as `(prev, next_seq)`, so a restarted
/// daemon continues instead of opening a break at every restart. Falls
/// back to the seed on an empty, unreadable or pre-chain file, and on a
/// FIFO or device, whose read would block startup forever.
fn resume_chain(path: &Path) -> (String, u64) {
    let seed = || (ARCHIVE_CHAIN_SEED.to_string(), 0);
    if !is_regular_file(path) {
        return seed();
    }
    let Ok(file) = File::open(path) else {
        return seed();
    };
    // A linear scan avoids any record-size ceiling. A sidecar head can be
    // added if startup on multi-gigabyte unrotated archives becomes slow.
    BufReader::new(file)
        .lines()
        .map_while(Result::ok)
        .filter_map(|line| {
            let value: serde_json::Value = serde_json::from_str(&line).ok()?;
            let hash = value.get("hash")?.as_str()?.to_string();
            let seq = value.get("seq").and_then(serde_json::Value::as_u64)?;
            Some((hash, seq.saturating_add(1)))
        })
        .last()
        .unwrap_or_else(seed)
}

fn extract_hash(line: &str) -> Option<String> {
    serde_json::from_str::<serde_json::Value>(line)
        .ok()?
        .get("hash")?
        .as_str()
        .map(ToString::to_string)
}

/// Write one line straight to the file.
///
/// Unbuffered because, at window cadence, buffering saves nothing, and
/// a `BufWriter` would leave a half-written line on an ungraceful death
/// (SIGKILL, OOM) or hold bytes the caller then cannot account for when a
/// write fails. Both cases end up published as a chain break.
pub(super) fn write_line(file: &mut File, line: &str) -> std::io::Result<()> {
    let mut record = Vec::with_capacity(line.len() + 1);
    record.extend_from_slice(line.as_bytes());
    record.push(b'\n');
    file.write_all(&record)
}

fn rotate(active: &Path, file: &mut File, max_files: u32) -> std::io::Result<()> {
    file.flush()?;
    let stamp = Timestamp::now().strftime("%Y%m%dT%H%M%S%NZ").to_string();
    let rotated_name = match active.file_stem().and_then(OsStr::to_str) {
        Some(stem) => format!("{stem}-{stamp}.ndjson"),
        None => format!("archive-{stamp}.ndjson"),
    };
    let rotated_path = active.parent().map_or_else(
        || PathBuf::from(&rotated_name),
        |dir| dir.join(&rotated_name),
    );
    std::fs::rename(active, &rotated_path)?;
    // create_new refuses to open if `active` already exists, which
    // closes the TOCTOU race where a co-resident attacker plants a
    // symlink between the rename and the re-open.
    let mut fresh_options = OpenOptions::new();
    fresh_options.create_new(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        fresh_options.mode(0o600);
    }
    let fresh = fresh_options.open(active)?;
    *file = fresh;
    prune(active, max_files)?;
    Ok(())
}

fn prune(active: &Path, max_files: u32) -> std::io::Result<()> {
    // A bare filename ("archive.ndjson") yields `parent() == Some("")`
    // which resolves to the current working directory, not "no parent".
    let dir_buf: PathBuf;
    let dir: &Path = match active.parent() {
        Some(d) if !d.as_os_str().is_empty() => d,
        _ => {
            dir_buf = PathBuf::from(".");
            dir_buf.as_path()
        }
    };
    let active_name = active.file_name().and_then(OsStr::to_str).unwrap_or("");
    let active_stem = active.file_stem().and_then(OsStr::to_str).unwrap_or("");
    if active_stem.is_empty() {
        return Ok(());
    }
    let prefix = format!("{active_stem}-");

    // Ordered by the stamp in the name, not the mtime a planted file can
    // set, and only over files this process owns.
    let mut candidates: Vec<(String, PathBuf)> = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let p = entry.path();
        let Some(name) = p.file_name().and_then(OsStr::to_str) else {
            continue;
        };
        if name == active_name {
            continue;
        }
        let Some(rest) = name.strip_prefix(&prefix) else {
            continue;
        };
        let Some(stamp) = rest.strip_suffix(".ndjson") else {
            continue;
        };
        if !is_rotation_stamp(stamp) || !is_owned_regular_file(&p) {
            continue;
        }
        candidates.push((rotation_sort_key(stamp), p));
    }
    candidates.sort_by(|a, b| b.0.cmp(&a.0));
    for (_, path) in candidates.into_iter().skip(max_files as usize) {
        if let Err(err) = std::fs::remove_file(&path) {
            tracing::warn!(path = %path.display(), error = %err, "failed to prune rotated archive");
        }
    }
    Ok(())
}

/// A stamp that sorts in time order: the fraction padded to its full
/// width, so `T120000Z` and `T1200005Z` compare by value.
fn rotation_sort_key(stamp: &str) -> String {
    let body = stamp.strip_suffix('Z').unwrap_or(stamp);
    format!("{body:0<24}")
}

fn is_rotation_stamp(s: &str) -> bool {
    // Format: YYYYMMDDTHHMMSS<frac>Z where frac is up to 9 digits
    // (nanoseconds via `%f`). Cap at 15 digits total to avoid matching
    // an unrelated stamp with an arbitrarily long suffix.
    let Some(without_z) = s.strip_suffix('Z') else {
        return false;
    };
    let mut parts = without_z.splitn(2, 'T');
    let Some(date) = parts.next() else {
        return false;
    };
    let Some(time) = parts.next() else {
        return false;
    };
    date.len() == 8
        && date.bytes().all(|b| b.is_ascii_digit())
        && (6..=15).contains(&time.len())
        && time.bytes().all(|b| b.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_helpers::empty_report;
    // Only the Unix-gated `writer_refuses_symlink_target` test uses this.
    #[cfg(unix)]
    use core::assert_matches;
    use tempfile::TempDir;

    #[cfg(unix)]
    #[test]
    fn a_file_the_process_does_not_own_is_refused_rather_than_tightened() {
        use std::os::unix::fs::MetadataExt as _;
        let dir = TempDir::new().unwrap();
        let ours = dir.path().join("ours");
        std::fs::write(&ours, b"").unwrap();
        let our_uid = std::fs::metadata(&ours).unwrap().uid();
        // /dev/null is mode 0666 and owned by root, so it is the one file
        // every developer and runner has that this process cannot chmod.
        let theirs = File::open("/dev/null").unwrap();
        if theirs.metadata().unwrap().uid() == our_uid {
            // Running as root, where there is no refusal left to observe.
            return;
        }
        let err = tighten_to_owner_only(&theirs, "incident archive").unwrap_err();
        let message = err.to_string();
        assert!(
            message.contains("another user") && message.contains("incident archive"),
            "the refusal names the owner and the file: {message}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn open_owned_regular_refuses_devices_fifos_and_other_users_files() {
        use std::os::unix::fs::MetadataExt as _;
        let dir = TempDir::new().unwrap();
        let ours = dir.path().join("ours.ndjson");
        std::fs::write(&ours, b"{}\n").unwrap();
        assert!(open_owned_regular(&ours).is_ok());
        assert!(is_owned_regular_file(&ours));
        // A device opens without blocking and is refused as not regular.
        assert!(open_owned_regular(Path::new("/dev/null")).is_err());
        // A FIFO with no writer would block a plain open forever.
        let fifo = dir.path().join("fifo.ndjson");
        if std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .is_ok_and(|s| s.success())
        {
            assert!(open_owned_regular(&fifo).is_err());
            assert!(!is_owned_regular_file(&fifo));
        }
        // A regular file root owns, unless this process is root.
        let passwd = Path::new("/etc/passwd");
        let our_uid = std::fs::metadata(&ours).unwrap().uid();
        if std::fs::metadata(passwd).is_ok_and(|m| m.uid() != our_uid) {
            assert!(open_owned_regular(passwd).is_err());
            assert!(!is_owned_regular_file(passwd));
        }
    }

    #[test]
    fn rotation_stamps_sort_in_time_order_whatever_their_fraction() {
        let mut stamps = [
            "20260101T120000Z",
            "20260101T1200005Z",
            "20251231T235959999Z",
        ];
        stamps.sort_by_key(|s| rotation_sort_key(s));
        assert_eq!(
            stamps,
            [
                "20251231T235959999Z",
                "20260101T120000Z",
                "20260101T1200005Z"
            ]
        );
    }

    fn cfg(dir: &TempDir, max_size_mb: u64, max_files: u32) -> DaemonArchiveConfig {
        DaemonArchiveConfig {
            path: dir.path().join("archive.ndjson").display().to_string(),
            max_size_mb,
            max_files,
            ..DaemonArchiveConfig::default()
        }
    }

    fn test_metrics() -> Arc<MetricsState> {
        Arc::new(MetricsState::new())
    }

    fn dropped(metrics: &MetricsState, reason: ArchiveDropReason) -> u64 {
        metrics
            .archive_windows_dropped_total
            .with_label_values(&[reason.as_str()])
            .get()
    }

    fn sample_archive() -> OwnedArchive {
        OwnedArchive {
            ts: Timestamp::now(),
            report: empty_report(),
        }
    }

    #[tokio::test]
    async fn writer_appends_lines() {
        let dir = TempDir::new().unwrap();
        let handle = spawn(&cfg(&dir, 100, 12), test_metrics()).unwrap();
        handle.tx.send(sample_archive()).await.unwrap();
        handle.tx.send(sample_archive()).await.unwrap();
        drop(handle.tx);
        handle.join.await.unwrap();

        let contents = std::fs::read_to_string(dir.path().join("archive.ndjson")).unwrap();
        let lines: Vec<&str> = contents.lines().collect();
        assert_eq!(lines.len(), 2);
        for line in lines {
            let v: serde_json::Value = serde_json::from_str(line).unwrap();
            assert!(v.get("ts").is_some());
            assert!(v.get("report").is_some());
        }
    }

    #[tokio::test]
    async fn a_restarted_writer_resumes_the_chain_instead_of_breaking_it() {
        // The writer opens in append mode, so without reading the last hash
        // back every daemon restart would look like tampering to disclose.
        let dir = TempDir::new().unwrap();
        let first = spawn(&cfg(&dir, 100, 12), test_metrics()).unwrap();
        first.tx.send(sample_archive()).await.unwrap();
        drop(first.tx);
        first.join.await.unwrap();

        let second = spawn(&cfg(&dir, 100, 12), test_metrics()).unwrap();
        second.tx.send(sample_archive()).await.unwrap();
        drop(second.tx);
        second.join.await.unwrap();

        let contents = std::fs::read_to_string(dir.path().join("archive.ndjson")).unwrap();
        let lines: Vec<serde_json::Value> = contents
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(lines.len(), 2);
        assert_eq!(
            lines[0]["prev"].as_str().unwrap(),
            ARCHIVE_CHAIN_SEED,
            "the first line roots the chain"
        );
        assert_eq!(
            lines[1]["prev"].as_str().unwrap(),
            lines[0]["hash"].as_str().unwrap(),
            "the line written after the restart must reference the last one on disk"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_fifo_archive_starts_from_the_seed_instead_of_blocking() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("archive.fifo");
        assert!(
            std::process::Command::new("mkfifo")
                .arg(&path)
                .status()
                .unwrap()
                .success()
        );
        let (tx, rx) = std::sync::mpsc::channel();
        let probe = path.clone();
        std::thread::spawn(move || tx.send(resume_chain(&probe)).unwrap());
        let resumed = rx
            .recv_timeout(std::time::Duration::from_secs(5))
            .expect("resume_chain blocked on a FIFO");
        assert_eq!(resumed, (ARCHIVE_CHAIN_SEED.to_string(), 0));
    }

    #[test]
    fn a_window_larger_than_64_mib_still_resumes() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("archive.ndjson");
        let line = serde_json::json!({
            "hash": "large-window-head",
            "seq": 7,
            "padding": "x".repeat(64 * 1024 * 1024),
        });
        std::fs::write(&path, serde_json::to_vec(&line).unwrap()).unwrap();
        assert_eq!(resume_chain(&path), ("large-window-head".to_string(), 8),);
    }

    #[tokio::test]
    async fn restart_separates_a_crash_truncated_line_from_the_next_window() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("archive.ndjson");
        let first = serialize_envelope(&sample_archive(), ARCHIVE_CHAIN_SEED, 0, 0).unwrap();
        std::fs::write(&path, format!("{first}\n{{\"partial\"")).unwrap();

        let handle = spawn(&cfg(&dir, 100, 12), test_metrics()).unwrap();
        handle.tx.send(sample_archive()).await.unwrap();
        drop(handle.tx);
        handle.join.await.unwrap();

        let contents = std::fs::read_to_string(path).unwrap();
        let lines: Vec<&str> = contents.lines().collect();
        assert_eq!(lines.len(), 3);
        assert!(serde_json::from_str::<serde_json::Value>(lines[1]).is_err());
        let first: serde_json::Value = serde_json::from_str(lines[0]).unwrap();
        let resumed: serde_json::Value = serde_json::from_str(lines[2]).unwrap();
        assert_eq!(resumed["prev"], first["hash"]);
        assert_eq!(resumed["seq"], 1);
    }

    /// Every line carries the daemon-lifetime cumulative drop count so
    /// the disclosure aggregator can derive per-period losses from the
    /// archive alone. A drop recorded before a write shows on that
    /// write's line.
    #[tokio::test]
    async fn lines_carry_the_cumulative_drop_count() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("archive.ndjson");
        let metrics = test_metrics();
        let handle = spawn(&cfg(&dir, 100, 12), Arc::clone(&metrics)).unwrap();
        handle.tx.send(sample_archive()).await.unwrap();
        // Wait for the first line to land before recording the drop, so
        // the two lines bracket it deterministically (the writer reads
        // the counter when it dequeues, not when the producer sends).
        let mut first_line_landed = false;
        for _ in 0..2_000 {
            if std::fs::read_to_string(&path).map_or(0, |c| c.lines().count()) == 1 {
                first_line_landed = true;
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(2)).await;
        }
        assert!(first_line_landed, "first archive line never landed");
        metrics.record_archive_drop(ArchiveDropReason::ChannelFull);
        handle.tx.send(sample_archive()).await.unwrap();
        drop(handle.tx);
        handle.join.await.unwrap();

        let contents = std::fs::read_to_string(path).unwrap();
        let lines: Vec<serde_json::Value> = contents
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0]["drops"], 0);
        assert_eq!(lines[1]["drops"], 1);
    }

    /// Push enough oversized envelopes to cross the 1 MB cap, then close
    /// the channel and wait for the writer to drain. Each report
    /// serialises to a few hundred bytes on its own, so the warning
    /// makes a handful of sends rotate.
    async fn push_until_rotation(handle: ArchiveHandle) {
        for _ in 0..30 {
            let mut archive = sample_archive();
            archive.report.warnings = vec!["x".repeat(60_000)];
            handle.tx.send(archive).await.unwrap();
        }
        drop(handle.tx);
        handle.join.await.unwrap();
    }

    #[tokio::test]
    async fn writer_rotates_at_size_cap_and_preserves_history() {
        let dir = TempDir::new().unwrap();
        let handle = spawn(&cfg(&dir, 1, 4), test_metrics()).unwrap();
        push_until_rotation(handle).await;

        let mut active_lines = 0usize;
        let mut rotated_lines = 0usize;
        for entry in std::fs::read_dir(dir.path()).unwrap() {
            let entry = entry.unwrap();
            let name = entry.file_name().to_string_lossy().into_owned();
            let content = std::fs::read_to_string(entry.path()).unwrap();
            let lines = content.lines().count();
            if name == "archive.ndjson" {
                active_lines = lines;
            } else if name.starts_with("archive-") && name.ends_with(".ndjson") {
                assert!(lines > 0, "rotated archive {name} must not be empty");
                rotated_lines += lines;
            }
        }
        assert!(
            rotated_lines >= 1,
            "expected rotated archive to carry history"
        );
        assert!(active_lines + rotated_lines >= 30);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn the_window_archive_and_what_it_rotates_into_are_owner_only() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = TempDir::new().unwrap();
        let handle = spawn(&cfg(&dir, 1, 4), test_metrics()).unwrap();
        push_until_rotation(handle).await;

        let mut checked = 0usize;
        for entry in std::fs::read_dir(dir.path()).unwrap() {
            let entry = entry.unwrap();
            let mode = entry.metadata().unwrap().permissions().mode() & 0o777;
            assert_eq!(
                mode,
                0o600,
                "{} carries every finding and normalized SQL shape of its window, \
                 mode is {mode:o}",
                entry.file_name().to_string_lossy()
            );
            checked += 1;
        }
        assert!(checked >= 2, "expected an active and a rotated archive");
    }

    #[tokio::test]
    async fn writer_prunes_to_max_files_using_timestamp_filter() {
        let dir = TempDir::new().unwrap();
        // Five real rotation files plus one decoy that does not match the
        // timestamp suffix: prune must spare the decoy.
        for i in 0..5 {
            let p = dir
                .path()
                .join(format!("archive-2026010{i}T000000000000000Z.ndjson"));
            File::create(&p).unwrap();
        }
        let decoy = dir.path().join("archive-evil.ndjson");
        File::create(&decoy).unwrap();

        let handle = spawn(&cfg(&dir, 1, 2), test_metrics()).unwrap();
        for _ in 0..15 {
            let mut archive = sample_archive();
            archive.report.warnings = vec!["x".repeat(80_000)];
            handle.tx.send(archive).await.unwrap();
        }
        drop(handle.tx);
        handle.join.await.unwrap();

        assert!(decoy.exists(), "non-stamp file must be spared by prune");
        assert_eq!(
            daily_files(&dir).len(),
            1,
            "window rotation must spare the daily rollup file"
        );
        let rotated: Vec<_> = std::fs::read_dir(dir.path())
            .unwrap()
            .filter_map(Result::ok)
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                if name.starts_with("archive-")
                    && name.ends_with(".ndjson")
                    && name != "archive-evil.ndjson"
                    && !name.contains("-daily-")
                {
                    Some(name)
                } else {
                    None
                }
            })
            .collect();
        assert!(
            rotated.len() <= 2,
            "pruning should keep at most 2 rotated files, got {rotated:?}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn no_follow_fails_the_open_on_a_symlink() {
        let dir = TempDir::new().unwrap();
        let real = dir.path().join("real.ndjson");
        File::create(&real).unwrap();
        let link = dir.path().join("link.ndjson");
        std::os::unix::fs::symlink(&real, &link).unwrap();
        let mut options = OpenOptions::new();
        options.read(true);
        no_follow(&mut options);
        assert!(options.open(&link).is_err(), "the flag refuses the link");
        assert!(
            options.open(&real).is_ok(),
            "and opens the file it points to"
        );
    }

    // Uses `std::os::unix::fs::symlink` to create the symlink under test, so
    // it only builds and runs on Unix. The symlink-refusal logic itself is
    // cross-platform (`symlink_metadata().is_symlink()`).
    #[cfg(unix)]
    #[tokio::test]
    async fn writer_refuses_symlink_target() {
        let dir = TempDir::new().unwrap();
        let real = dir.path().join("real.ndjson");
        File::create(&real).unwrap();
        let link = dir.path().join("archive.ndjson");
        std::os::unix::fs::symlink(&real, &link).unwrap();

        let err = spawn(
            &DaemonArchiveConfig {
                path: link.display().to_string(),
                max_size_mb: 1,
                max_files: 4,
                ..DaemonArchiveConfig::default()
            },
            test_metrics(),
        )
        .unwrap_err();
        assert_matches!(err, ArchiveError::SymlinkRefused { .. });
    }

    #[tokio::test]
    async fn try_send_counts_full_and_closed_drops() {
        let metrics = test_metrics();
        let (tx, rx) = mpsc::channel::<OwnedArchive>(1);
        try_send(&tx, sample_archive(), &metrics);
        assert_eq!(dropped(&metrics, ArchiveDropReason::ChannelFull), 0);
        try_send(&tx, sample_archive(), &metrics);
        assert_eq!(
            dropped(&metrics, ArchiveDropReason::ChannelFull),
            1,
            "a full channel must count the dropped window"
        );
        drop(rx);
        try_send(&tx, sample_archive(), &metrics);
        assert_eq!(
            dropped(&metrics, ArchiveDropReason::WriterExited),
            1,
            "a closed channel must count the dropped window"
        );
    }

    #[test]
    fn is_rotation_stamp_accepts_valid_format() {
        assert!(is_rotation_stamp("20260514T083000000123456Z"));
        assert!(is_rotation_stamp("20260101T000000Z"));
    }

    #[test]
    fn is_rotation_stamp_rejects_malformed() {
        assert!(!is_rotation_stamp("evil"));
        assert!(!is_rotation_stamp("20260514T083000"));
        assert!(!is_rotation_stamp("2026-05-14T08:30:00Z"));
        assert!(!is_rotation_stamp(""));
    }

    fn daily_files(dir: &TempDir) -> Vec<PathBuf> {
        std::fs::read_dir(dir.path())
            .unwrap()
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.to_string_lossy().contains("-daily-"))
            .collect()
    }

    #[tokio::test]
    async fn every_window_also_lands_in_the_daily_rollup() {
        let dir = TempDir::new().unwrap();
        let handle = spawn(&cfg(&dir, 100, 12), test_metrics()).unwrap();
        for _ in 0..3 {
            handle.tx.send(sample_archive()).await.unwrap();
        }
        drop(handle.tx);
        handle.join.await.unwrap();
        let daily = daily_files(&dir);
        assert_eq!(daily.len(), 1);
        let line = std::fs::read_to_string(&daily[0]).unwrap();
        let value: serde_json::Value = serde_json::from_str(line.trim()).unwrap();
        assert_eq!(value["state"]["windows_aggregated"], 3);
    }

    #[tokio::test]
    async fn windows_off_writes_rollups_only() {
        let dir = TempDir::new().unwrap();
        let config = DaemonArchiveConfig {
            windows: false,
            ..cfg(&dir, 100, 12)
        };
        let handle = spawn(&config, test_metrics()).unwrap();
        handle.tx.send(sample_archive()).await.unwrap();
        drop(handle.tx);
        handle.join.await.unwrap();
        assert!(!dir.path().join("archive.ndjson").exists());
        assert_eq!(daily_files(&dir).len(), 1);
    }

    #[tokio::test]
    async fn windows_off_still_refuses_an_unusable_archive_directory() {
        let dir = TempDir::new().unwrap();
        let config = DaemonArchiveConfig {
            path: dir
                .path()
                .join("missing/archive.ndjson")
                .display()
                .to_string(),
            windows: false,
            ..DaemonArchiveConfig::default()
        };
        assert!(spawn(&config, test_metrics()).is_err());
    }
}
