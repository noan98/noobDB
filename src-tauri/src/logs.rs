//! File-backed log sink with a fixed on-disk budget.
//!
//! `tracing` events are also written to `<data_dir>/noobdb.log` so the Settings
//! screen can show them — a packaged desktop build has no terminal to read
//! stdout from. The sink keeps two rotating segments: when the active file
//! reaches half the budget it is renamed to `noobdb.log.1` (replacing the
//! previous backup) and a fresh active file is started. The combined on-disk
//! size therefore stays around `MAX_TOTAL_BYTES` (~1 MiB) without unbounded
//! growth, while the most recent logs are always retained.

use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use tracing_subscriber::fmt::MakeWriter;

use crate::profiles::store::data_dir;

/// Combined on-disk budget across both segments (~1 MiB).
const MAX_TOTAL_BYTES: u64 = 1024 * 1024;
/// Per-segment cap. With two segments (active + one backup) the total on disk
/// stays within [`MAX_TOTAL_BYTES`] (plus at most one trailing event each).
const SEGMENT_CAP: u64 = MAX_TOTAL_BYTES / 2;

const CURRENT_NAME: &str = "noobdb.log";
const PREV_NAME: &str = "noobdb.log.1";

static STORE: OnceLock<LogStore> = OnceLock::new();

struct LogStore {
    dir: PathBuf,
    inner: Mutex<Inner>,
}

struct Inner {
    file: File,
    size: u64,
    /// ローテーションで current を backup へ改名した後、新しい current を開けなかった状態。
    /// `file` は改名後の backup の実体を指しているので、次の書き込みで再オープンを試みる。
    reopen_pending: bool,
}

fn open_append(path: &Path) -> io::Result<File> {
    OpenOptions::new().create(true).append(true).open(path)
}

impl LogStore {
    fn open(dir: PathBuf) -> io::Result<Self> {
        std::fs::create_dir_all(&dir)?;
        let file = open_append(&dir.join(CURRENT_NAME))?;
        let size = file.metadata().map(|m| m.len()).unwrap_or(0);
        Ok(LogStore {
            dir,
            inner: Mutex::new(Inner {
                file,
                size,
                reopen_pending: false,
            }),
        })
    }

    fn current_path(&self) -> PathBuf {
        self.dir.join(CURRENT_NAME)
    }

    fn prev_path(&self) -> PathBuf {
        self.dir.join(PREV_NAME)
    }

    fn write_bytes(&self, buf: &[u8]) -> io::Result<usize> {
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if inner.reopen_pending {
            // 前回のローテーションで新しい current を開けなかった。再オープンを試みる。
            if let Ok(file) = open_append(&self.current_path()) {
                inner.file = file;
                inner.size = 0;
                inner.reopen_pending = false;
            } else if inner.size >= SEGMENT_CAP * 2 {
                // 開けないまま backup が肥大化し続けるのを防ぐ (ログは捨てる)。
                return Ok(buf.len());
            }
        }
        inner.file.write_all(buf)?;
        inner.size += buf.len() as u64;
        if inner.size >= SEGMENT_CAP && !inner.reopen_pending {
            // Rotate: the active file becomes the single retained backup, then a
            // fresh active file is started. 改名後に新しい current を開けなかった場合は
            // `reopen_pending` を立て、次の書き込みで再試行する。
            if std::fs::rename(self.current_path(), self.prev_path()).is_ok() {
                match open_append(&self.current_path()) {
                    Ok(file) => {
                        inner.file = file;
                        inner.size = 0;
                    }
                    Err(_) => inner.reopen_pending = true,
                }
            }
        }
        Ok(buf.len())
    }

    fn read(&self) -> String {
        // ロックを持つのは 2 つのファイルハンドルを開く間だけ。開いたハンドルは
        // ローテーション (rename) されても元の実体を指し続けるので、ロック外で
        // 時間をかけて読んでも整合した断面になり、読み込み中に tracing の書き込みを
        // ブロックしない (#1530)。
        let (prev, cur) = {
            let _guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            (
                File::open(self.prev_path()).ok(),
                File::open(self.current_path()).ok(),
            )
        };
        let mut out = String::new();
        for mut file in [prev, cur].into_iter().flatten() {
            let mut bytes = Vec::new();
            if file.read_to_end(&mut bytes).is_ok() {
                // ロック外で読むので、書き込み途中の末尾 (UTF-8 の途中で切れた
                // マルチバイト文字) を読むことがある。lossy にして捨てない。
                out.push_str(&String::from_utf8_lossy(&bytes));
            }
        }
        out
    }

    fn clear(&self) -> io::Result<()> {
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        // アクティブファイルを空にする。新しいハンドルを開いて**成功したときだけ**
        // 既存の `inner.file` を差し替えるので、途中で失敗しても既存ハンドルは
        // 有効なまま残る (#H7: remove → 再オープンの順だと、再オープン失敗時に
        // `inner.file` が「削除済みで以後パスから見えないファイル」を指したままに
        // なり、以後の write は成功に見えても実体は次回起動までどこからも読めない
        // = 黙ってログが消える)。
        //
        // in-place の `set_len(0)` は使わない: Windows の SetEndOfFile は
        // write-data 権限を要求し、`open_append` の append 専用ハンドルでは
        // `Access Denied` になる (Unix の ftruncate は append fd でも成功するため
        // OS 差が出る)。代わりに `truncate(true)` で開き直す — 既存ファイルを
        // O_TRUNC で空にするだけなのでパスも inode も変わらず、全 OS で動く。
        let path = self.current_path();
        drop(
            OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .open(&path)?,
        );
        // 差し替え後のハンドルも `O_APPEND` にする。独自のオフセットを持つ書き込み専用
        // ハンドルだと、同じ data dir の別インスタンスが追記した後に自分の書き込みが
        // 先頭から上書きしてしまう。
        let fresh = open_append(&path)?;
        inner.file = fresh;
        inner.size = 0;
        inner.reopen_pending = false;
        // バックアップセグメントはアクティブハンドルに影響しないので、削除に
        // 失敗してもベストエフォートで無視してよい。
        let _ = std::fs::remove_file(self.prev_path());
        Ok(())
    }
}

/// Zero-sized handle that forwards writes to the global [`LogStore`]. `Copy` so
/// it satisfies `MakeWriter`, which hands out a fresh writer per event.
#[derive(Clone, Copy)]
pub struct LogWriter;

impl Write for LogWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match STORE.get() {
            Some(store) => store.write_bytes(buf),
            None => Ok(buf.len()),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for LogWriter {
    type Writer = LogWriter;
    fn make_writer(&'a self) -> Self::Writer {
        *self
    }
}

/// Opens the log file under the data dir and installs the global sink, returning
/// the writer to attach to `tracing`. Returns `None` when there is no data dir
/// or the file cannot be opened; logging then falls back to stdout only.
pub fn init() -> Option<LogWriter> {
    let store = LogStore::open(data_dir()?).ok()?;
    STORE.set(store).ok()?;
    Some(LogWriter)
}

/// Current log contents (backup segment followed by the active one), oldest
/// first. Empty when the sink was never installed.
pub fn read() -> String {
    STORE.get().map(LogStore::read).unwrap_or_default()
}

/// Removes both segments and starts a fresh active file. No-op when the sink was
/// never installed.
pub fn clear() -> io::Result<()> {
    match STORE.get() {
        Some(store) => store.clear(),
        None => Ok(()),
    }
}

/// Absolute path of the active log file, for display in the UI.
pub fn path() -> Option<String> {
    STORE
        .get()
        .map(|s| s.current_path().to_string_lossy().into_owned())
}

/// パニックメッセージとバックトレースを `noobdb.log` へ残すときの上限 (文字数)。
/// 巨大なペイロードでログ予算を食い潰さないよう切り詰める。
const PANIC_MESSAGE_MAX_CHARS: usize = 500;
const PANIC_BACKTRACE_MAX_CHARS: usize = 8_000;

/// 文字境界で `max` 文字に切り詰め、切ったときは末尾に `…` を付ける。
fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max).collect();
    out.push('…');
    out
}

/// パニックのペイロード (`panic!` の引数) を文字列にする。`&str` / `String` 以外は不明扱い。
fn panic_payload_text(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "<non-string panic payload>".to_string()
    }
}

/// パニックをログ 1 行分の文言にする (純関数。テスト用に分けている)。
fn format_panic(thread: &str, location: Option<String>, message: &str) -> String {
    format!(
        "panic in thread '{thread}' at {}: {}",
        location.as_deref().unwrap_or("<unknown location>"),
        truncate_chars(message, PANIC_MESSAGE_MAX_CHARS)
    )
}

/// パニックを `noobdb.log` に記録するフックを入れる (既存のフックは後ろで呼ぶ)。
///
/// 配布ビルドには端末が無く、パニックは標準エラーに出るだけで消えていた。メインスレッドの
/// FFI 境界でのパニックはプロセスごと abort するので、ログに何も残らないまま「ウィンドウが
/// 消える」ことになる。原因を追えるよう、場所・スレッド名・メッセージ・バックトレースを
/// 書いてから既存のフックへ渡す。ログへの書き込みは `File` への直接書き込み (バッファ無し) なので、
/// 直後に abort してもディスクに残る。メッセージは秘密を含みうる値の Display を避けるため
/// 上限で切り詰める (バックトレースは関数名とファイル位置だけ)。
pub fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let thread = std::thread::current();
        let thread_name = thread.name().unwrap_or("<unnamed>");
        let location = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()));
        let line = format_panic(thread_name, location, &panic_payload_text(info.payload()));
        let backtrace = std::backtrace::Backtrace::force_capture().to_string();
        tracing::error!(
            backtrace = %truncate_chars(&backtrace, PANIC_BACKTRACE_MAX_CHARS),
            "{line}"
        );
        previous(info);
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_panic_includes_thread_location_and_message() {
        let line = format_panic("main", Some("src/a.rs:1:2".into()), "boom");
        assert_eq!(line, "panic in thread 'main' at src/a.rs:1:2: boom");
        let line = format_panic("w", None, "x");
        assert!(line.contains("<unknown location>"));
    }

    #[test]
    fn format_panic_truncates_long_messages_on_char_boundary() {
        let long = "あ".repeat(PANIC_MESSAGE_MAX_CHARS + 10);
        let line = format_panic("t", None, &long);
        assert!(line.ends_with('…'));
        assert_eq!(
            line.chars().filter(|c| *c == 'あ').count(),
            PANIC_MESSAGE_MAX_CHARS
        );
    }

    #[test]
    fn panic_payload_text_handles_str_string_and_other() {
        let a: Box<dyn std::any::Any + Send> = Box::new("s");
        let b: Box<dyn std::any::Any + Send> = Box::new(String::from("t"));
        let c: Box<dyn std::any::Any + Send> = Box::new(1u8);
        assert_eq!(panic_payload_text(a.as_ref()), "s");
        assert_eq!(panic_payload_text(b.as_ref()), "t");
        assert_eq!(panic_payload_text(c.as_ref()), "<non-string panic payload>");
    }

    fn scratch_dir(tag: &str) -> PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!("noobdb_logtest_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        p
    }

    #[test]
    fn writes_and_reads_back_in_order() {
        let dir = scratch_dir("rw");
        let store = LogStore::open(dir.clone()).unwrap();
        store.write_bytes(b"first\n").unwrap();
        store.write_bytes(b"second\n").unwrap();
        assert_eq!(store.read(), "first\nsecond\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rotation_bounds_total_size_and_keeps_recent() {
        let dir = scratch_dir("rotate");
        let store = LogStore::open(dir.clone()).unwrap();

        // ~4 KiB entries, written well past the budget to force several rotations.
        let pad = "x".repeat(4080);
        let make = |i: u64| format!("{i:012} {pad}\n");
        let entry_len = make(0).len() as u64;
        let iterations = (MAX_TOTAL_BYTES / entry_len) * 3 + 5;
        for i in 0..iterations {
            store.write_bytes(make(i).as_bytes()).unwrap();
        }

        let on_disk = |p: PathBuf| std::fs::metadata(p).map(|m| m.len()).unwrap_or(0);
        let total = on_disk(store.current_path()) + on_disk(store.prev_path());
        // Each segment can overshoot its cap by at most one entry before it
        // rotates, so the combined size stays within the budget plus that slop.
        assert!(
            total <= MAX_TOTAL_BYTES + 2 * entry_len,
            "total {total} exceeds budget"
        );

        // The most recently written entry must survive rotation.
        let content = store.read();
        let last = format!("{:012}", iterations - 1);
        assert!(content.contains(&last), "recent entry was lost");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn read_tolerates_a_partially_written_multibyte_tail() {
        let dir = scratch_dir("lossy");
        let store = LogStore::open(dir.clone()).unwrap();
        store.write_bytes("ok\n".as_bytes()).unwrap();
        // 「あ」(3 バイト) の先頭 2 バイトだけが書かれた状態。
        store.write_bytes(&"あ".as_bytes()[..2]).unwrap();
        let text = store.read();
        assert!(text.starts_with("ok\n"), "got: {text:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn clear_empties_both_segments() {
        let dir = scratch_dir("clear");
        let store = LogStore::open(dir.clone()).unwrap();
        store.write_bytes(b"before\n").unwrap();
        store.clear().unwrap();
        assert_eq!(store.read(), "");
        // Writing still works after a clear.
        store.write_bytes(b"after\n").unwrap();
        assert_eq!(store.read(), "after\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    // H7: clear() はアクティブファイルを remove+再作成ではなく、同じパスを
    // O_TRUNC で開き直して空にするので、ファイルは再作成されず inode が保たれる。
    // Unix では inode 番号が変わらないことで検証できる。
    #[cfg(unix)]
    #[test]
    fn clear_truncates_active_file_preserving_inode() {
        use std::os::unix::fs::MetadataExt;

        let dir = scratch_dir("clear_inplace");
        let store = LogStore::open(dir.clone()).unwrap();
        store.write_bytes(b"before\n").unwrap();
        let ino_before = std::fs::metadata(store.current_path()).unwrap().ino();

        store.clear().unwrap();

        // The active log file still exists at the same path with the same
        // inode (truncated in place), not recreated from scratch.
        let meta_after = std::fs::metadata(store.current_path()).unwrap();
        assert_eq!(meta_after.ino(), ino_before, "active file was recreated");
        assert_eq!(meta_after.len(), 0);

        store.write_bytes(b"after\n").unwrap();
        assert_eq!(store.read(), "after\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    // clear 後のハンドルは O_APPEND なので、別インスタンスの追記を上書きしない (#1593)。
    #[test]
    fn writes_after_clear_do_not_overwrite_foreign_appends() {
        let dir = scratch_dir("clear_append");
        let store = LogStore::open(dir.clone()).unwrap();
        store.write_bytes(b"before\n").unwrap();
        store.clear().unwrap();
        let mut other = open_append(&store.current_path()).unwrap();
        other.write_all(b"foreign-line\n").unwrap();
        store.write_bytes(b"mine\n").unwrap();
        assert_eq!(store.read(), "foreign-line\nmine\n");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
