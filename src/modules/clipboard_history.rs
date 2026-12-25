// ============ IMPORTS ============
use iced::widget::button;
use serde::{Deserialize, Serialize};
use std::{collections::VecDeque, io::Write, path::{Path, PathBuf}, pin::Pin, process::Stdio, time::Duration};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;





// ============ CRATES ============
use crate::helpers::color::{ColorType, Gradient};
use crate::helpers::style::{SideOption, TextOrientation, UserStyle, orient_text, set_style, match_color_or_gradient};
use crate::ron::ActionOnClick;
use crate::update::Message;
use crate::AppData;





// ============ CONSTANTS ============
const COMMAND_TIMEOUT: Duration = Duration::from_secs(3);
const PLAIN_TEXT_TYPES: [&str; 3] = ["UTF8_STRING", "STRING", "TEXT"];





// ============ ENUM/STRUCT ============
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClipboardEntry
{
    pub id:        u64,
    pub text:      String,
    pub timestamp: i64,
    pub pinned:    bool
}

#[derive(Debug, Clone, Default)]
pub struct ClipboardHistoryData
{
    pub entries:       VecDeque<ClipboardEntry>,
    pub next_id:       u64,
    pub window_open:   bool,
    pub open_position: (i32, i32),
    pub search:        String,
    pub loaded:        bool
}

impl ClipboardHistoryData
{
    /// Returns true when the history changed and should be saved
    pub fn add(&mut self, text: String, max_entries: usize, now: i64) -> bool
    {
        if text.trim().is_empty() { return false; }

        // Copying something again moves it to the top and keeps its pin
        let previous = self.entries.iter().position(|e| e.text == text);
        if previous == Some(0) { return false; }
        let pinned = previous.and_then(|i| self.entries.remove(i)).is_some_and(|e| e.pinned);

        self.next_id += 1;
        self.entries.push_front(ClipboardEntry { id: self.next_id, text, timestamp: now, pinned });
        self.trim(max_entries);
        true
    }

    /// The limit counts unpinned entries only, so pins are never pushed out
    pub fn trim(&mut self, max_entries: usize)
    {
        let mut unpinned = 0;
        self.entries.retain(|e|
        {
            if e.pinned { return true; }
            unpinned += 1;
            unpinned <= max_entries
        });
    }

    pub fn get(&self, id: u64) -> Option<&ClipboardEntry> { self.entries.iter().find(|e| e.id == id) }

    pub fn remove(&mut self, id: u64) { self.entries.retain(|e| e.id != id); }

    pub fn clear_unpinned(&mut self) { self.entries.retain(|e| e.pinned); }

    pub fn toggle_pin(&mut self, id: u64)
    {
        if let Some(entry) = self.entries.iter_mut().find(|e| e.id == id) { entry.pinned = !entry.pinned; }
    }

    /// Entries matching the search, pinned ones first, newest first inside each group
    pub fn visible(&self) -> Vec<&ClipboardEntry>
    {
        let needle = self.search.to_lowercase();
        let matches = |e: &&ClipboardEntry| needle.is_empty() || e.text.to_lowercase().contains(&needle);
        self.entries.iter().filter(|e| e.pinned).filter(matches)
            .chain(self.entries.iter().filter(|e| !e.pinned).filter(matches))
            .collect()
    }

    pub fn load(&mut self, path: &Path, max_entries: usize)
    {
        self.loaded = true;
        let Ok(content) = std::fs::read_to_string(path) else { return; };
        match serde_json::from_str::<VecDeque<ClipboardEntry>>(&content)
        {
            Ok(mut saved) =>
            {
                for entry in &mut saved
                {
                    self.next_id += 1;
                    entry.id = self.next_id;
                }
                self.entries.append(&mut saved);
                self.trim(max_entries);
            }
            Err(e) =>
            {
                eprintln!("[icebar] clipboard history: unreadable file ({e}), keeping a copy as .corrupt");
                let _ = std::fs::rename(path, path.with_extension("corrupt"));
            }
        }
    }

    /// Clipboard text can be private, so the file is readable by its owner only
    pub fn save(&self, path: &Path) -> std::io::Result<()>
    {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};

        if let Some(parent) = path.parent() { std::fs::create_dir_all(parent)?; }
        let tmp = path.with_extension("tmp");
        let mut file = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&tmp)?;
        file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
        file.write_all(serde_json::to_string(&self.entries)?.as_bytes())?;
        std::fs::rename(tmp, path)
    }
}

/// Everything the watcher needs. The subscription restarts when any of it changes
#[derive(Debug, Clone, Hash)]
pub struct ClipboardWatchConfig
{
    pub watch_command:      Vec<String>,
    pub list_types_command: Vec<String>,
    pub paste_command:      Vec<String>,
    pub sensitive_types:    Vec<String>,
    pub max_entry_bytes:    usize
}





// ============ CONFIG ============
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct ClipboardHistoryConfig
{
    pub clipboard_history_format:                        String,
    pub clipboard_history_max_entries:                   usize,
    pub clipboard_history_max_entry_bytes:               usize,
    pub clipboard_history_persist:                       bool,
    pub clipboard_history_file:                          Option<String>,
    /// Must print one line each time the clipboard changes, and keep running
    pub clipboard_history_watch_command:                 Vec<String>,
    /// Prints the offered types, one per line. Empty skips the type checks
    pub clipboard_history_list_types_command:            Vec<String>,
    /// Prints the clipboard text
    pub clipboard_history_paste_command:                 Vec<String>,
    /// Receives the text to copy on standard input
    pub clipboard_history_copy_command:                  Vec<String>,
    pub clipboard_history_sensitive_types:               Vec<String>,
    pub action_on_left_click_clipboard_history:          ActionOnClick,
    pub action_on_right_click_clipboard_history:         ActionOnClick,
    pub clipboard_history_padding:                       u16,
    pub clipboard_history_text_size:                     u32,
    pub clipboard_history_text_color:                    ColorType,
    pub clipboard_history_text_orientation:              TextOrientation,
    pub clipboard_history_button_color:                  ColorType,
    pub clipboard_history_button_hovered_color:          ColorType,
    pub clipboard_history_button_hovered_text_color:     ColorType,
    pub clipboard_history_button_pressed_text_color:     ColorType,
    pub clipboard_history_button_pressed_color:          ColorType,
    pub clipboard_history_border_color:                  ColorType,
    pub clipboard_history_border_size:                   f32,
    pub clipboard_history_border_radius:                 [f32; 4],
    pub clipboard_history_side_separator:                Option<SideOption>,
    pub clipboard_history_side_separator_color:          ColorType,
    pub clipboard_history_side_separator_width:          f32,
    pub clipboard_history_side_separator_height:         f32,
    pub clipboard_history_button_gradient_color:         Option<Gradient>,
    pub clipboard_history_button_hovered_gradient_color: Option<Gradient>,
    pub clipboard_history_button_pressed_gradient_color: Option<Gradient>,
    pub clipboard_history_button_shadow_color:           Option<ColorType>,
    pub clipboard_history_button_shadow_x:               f32,
    pub clipboard_history_button_shadow_y:               f32,
    pub clipboard_history_button_shadow_blur:            f32
}

fn command(parts: &[&str]) -> Vec<String> { parts.iter().map(|p| p.to_string()).collect() }

impl Default for ClipboardHistoryConfig
{
    fn default() -> Self
    {
        Self
        {
            clipboard_history_format:                        " 󰅍 {count} ".into(),
            clipboard_history_max_entries:                   50,
            clipboard_history_max_entry_bytes:               100_000,
            clipboard_history_persist:                       false,
            clipboard_history_file:                          None,
            clipboard_history_watch_command:                 command(&["wl-paste", "--watch", "sh", "-c", "cat >/dev/null; echo"]),
            clipboard_history_list_types_command:            command(&["wl-paste", "--list-types"]),
            clipboard_history_paste_command:                 command(&["wl-paste", "--no-newline", "--type", "text"]),
            clipboard_history_copy_command:                  command(&["wl-copy"]),
            clipboard_history_sensitive_types:               command(&["x-kde-passwordManagerHint"]),
            action_on_left_click_clipboard_history:          ActionOnClick::DefaultAction,
            action_on_right_click_clipboard_history:         ActionOnClick::DefaultAction,
            clipboard_history_padding:                       0,
            clipboard_history_text_size:                     12,
            clipboard_history_text_color:                    ColorType::RGB([220, 220, 220]),
            clipboard_history_text_orientation:              TextOrientation::Horizontal,
            clipboard_history_button_color:                  ColorType::RGB([40, 40, 50]),
            clipboard_history_button_hovered_color:          ColorType::RGB([60, 60, 75]),
            clipboard_history_button_hovered_text_color:     ColorType::RGB([255, 255, 255]),
            clipboard_history_button_pressed_text_color:     ColorType::RGB([255, 255, 255]),
            clipboard_history_button_pressed_color:          ColorType::RGB([30, 30, 40]),
            clipboard_history_border_color:                  ColorType::RGB([80, 80, 100]),
            clipboard_history_border_size:                   1.0,
            clipboard_history_border_radius:                 [3.0, 3.0, 3.0, 3.0],
            clipboard_history_side_separator:                None,
            clipboard_history_side_separator_color:          ColorType::RGB([75, 75, 75]),
            clipboard_history_side_separator_width:          1.,
            clipboard_history_side_separator_height:         16.,
            clipboard_history_button_gradient_color:         None,
            clipboard_history_button_hovered_gradient_color: None,
            clipboard_history_button_pressed_gradient_color: None,
            clipboard_history_button_shadow_color:           None,
            clipboard_history_button_shadow_x:               0.0,
            clipboard_history_button_shadow_y:               0.0,
            clipboard_history_button_shadow_blur:            0.0
        }
    }
}

impl ClipboardHistoryConfig
{
    pub fn watch_config(&self) -> ClipboardWatchConfig
    {
        ClipboardWatchConfig
        {
            watch_command:      self.clipboard_history_watch_command.clone(),
            list_types_command: self.clipboard_history_list_types_command.clone(),
            paste_command:      self.clipboard_history_paste_command.clone(),
            sensitive_types:    self.clipboard_history_sensitive_types.clone(),
            max_entry_bytes:    self.clipboard_history_max_entry_bytes
        }
    }
}





// ============ FUNCTIONS ============
pub fn history_file_path(cfg: &ClipboardHistoryConfig) -> Option<PathBuf>
{
    if let Some(custom) = &cfg.clipboard_history_file
    {
        return match custom.strip_prefix("~/")
        {
            Some(rest) => home::home_dir().map(|h| h.join(rest)),
            None       => Some(PathBuf::from(custom))
        };
    }
    let state_dir = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| home::home_dir().map(|h| h.join(".local/state")))?;
    Some(state_dir.join("icebar/clipboard_history.json"))
}



/// Loads the saved history once. Does nothing if persistence is off
pub fn load_history(data: &mut ClipboardHistoryData, cfg: &ClipboardHistoryConfig)
{
    if data.loaded || !cfg.clipboard_history_persist { return; }
    if let Some(path) = history_file_path(cfg) { data.load(&path, cfg.clipboard_history_max_entries); }
}



pub fn save_history(app: &AppData)
{
    let cfg = &app.ron_config.clipboard_history;
    if !cfg.clipboard_history_persist { return; }
    if let Some(path) = history_file_path(cfg)
        && let Err(e) = app.modules_data.clipboard_history_data.save(&path)
    {
        eprintln!("[icebar] clipboard history: failed to save: {e}");
    }
}



pub fn define_clipboard_history_text(app: &AppData) -> String
{
    let cfg  = &app.ron_config.clipboard_history;
    let text = cfg.clipboard_history_format
        .replace("{count}", &app.modules_data.clipboard_history_data.entries.len().to_string());
    orient_text(&text, &cfg.clipboard_history_text_orientation)
}



pub fn define_clipboard_history_style(app: &AppData, status: button::Status) -> iced::widget::button::Style
{
    let cfg = &app.ron_config.clipboard_history;
    let normal_background  = match_color_or_gradient(cfg.clipboard_history_button_gradient_color.as_ref(),         cfg.clipboard_history_button_color);
    let hovered_background = match_color_or_gradient(cfg.clipboard_history_button_hovered_gradient_color.as_ref(), cfg.clipboard_history_button_hovered_color);
    let pressed_background = match_color_or_gradient(cfg.clipboard_history_button_pressed_gradient_color.as_ref(), cfg.clipboard_history_button_pressed_color);
    set_style(UserStyle
    {
        status,
        hovered_text:       cfg.clipboard_history_button_hovered_text_color,
        pressed_text:       cfg.clipboard_history_button_pressed_text_color,
        normal_text:        cfg.clipboard_history_text_color,
        border_color:       cfg.clipboard_history_border_color,
        border_size:        cfg.clipboard_history_border_size,
        border_radius:      cfg.clipboard_history_border_radius,
        normal_background,
        hovered_background,
        pressed_background,
        shadow_color:       cfg.clipboard_history_button_shadow_color,
        shadow_x:           cfg.clipboard_history_button_shadow_x,
        shadow_y:           cfg.clipboard_history_button_shadow_y,
        shadow_blur:        cfg.clipboard_history_button_shadow_blur
    })
}





// ============ CLIPBOARD ACCESS ============
async fn collect_output(mut child: tokio::process::Child, max: usize) -> Option<Vec<u8>>
{
    let stdout = child.stdout.take()?;
    let mut out = Vec::new();
    stdout.take((max as u64).saturating_add(1)).read_to_end(&mut out).await.ok()?;
    if out.len() > max { return None; }
    child.wait().await.ok()?.success().then_some(out)
}



/// Runs a command and returns its output. None on failure, timeout, or output over `max` bytes
async fn read_output(parts: &[String], max: usize) -> Option<Vec<u8>>
{
    let (program, args) = parts.split_first()?;
    let child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .ok()?;
    tokio::time::timeout(COMMAND_TIMEOUT, collect_output(child, max)).await.ok()?
}



/// True when the offered types include plain text and nothing marks the content as secret
fn may_record(types: &str, sensitive: &[String]) -> bool
{
    let secret = types.lines().any(|t| sensitive.iter().any(|s| s.eq_ignore_ascii_case(t.trim())));
    let plain  = types.lines().map(str::trim).any(|t| t.starts_with("text/plain") || PLAIN_TEXT_TYPES.contains(&t));
    !secret && plain
}



async fn types_allow_recording(cfg: &ClipboardWatchConfig) -> bool
{
    if cfg.list_types_command.is_empty() { return true; }
    // If the types cannot be read, the content could be a password, so it is skipped
    read_output(&cfg.list_types_command, 64 * 1024).await
        .is_some_and(|out| may_record(&String::from_utf8_lossy(&out), &cfg.sensitive_types))
}



async fn read_clipboard(cfg: &ClipboardWatchConfig) -> Option<String>
{
    if !types_allow_recording(cfg).await { return None; }
    let bytes = read_output(&cfg.paste_command, cfg.max_entry_bytes).await?;
    // The clipboard may have changed to a secret while it was being read
    if !types_allow_recording(cfg).await { return None; }
    String::from_utf8(bytes).ok()
}



fn start_watcher(parts: &[String]) -> std::io::Result<tokio::process::Child>
{
    let Some((program, args)) = parts.split_first() else
    {
        return Err(std::io::Error::other("clipboard_history_watch_command is empty"));
    };
    let mut watcher = Command::new(program);
    watcher.args(args).stdin(Stdio::null()).stdout(Stdio::piped()).kill_on_drop(true);
    // Stop the watcher when icebar is killed, so no orphan keeps reading the clipboard
    // SAFETY: prctl is async-signal-safe and touches no memory of the parent
    unsafe
    {
        watcher.pre_exec(||
        {
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM as libc::c_ulong);
            Ok(())
        });
    }
    watcher.spawn()
}



pub fn clipboard_history_subscription(cfg: &ClipboardWatchConfig) -> Pin<Box<dyn futures::Stream<Item = Message> + Send>>
{
    let cfg = cfg.clone();
    Box::pin(async_stream::stream!
    {
        let mut delay = 5;
        loop
        {
            match start_watcher(&cfg.watch_command)
            {
                Ok(mut child) =>
                {
                    if let Some(stdout) = child.stdout.take()
                    {
                        let mut lines = BufReader::new(stdout).lines();
                        while let Ok(Some(_)) = lines.next_line().await
                        {
                            delay = 5;
                            if let Some(text) = read_clipboard(&cfg).await
                            {
                                yield Message::ClipboardChanged(text);
                            }
                        }
                    }
                    eprintln!("[icebar] clipboard history: watcher stopped (does your compositor support data-control?), retrying in {delay}s");
                }
                Err(e) => eprintln!("[icebar] clipboard history: cannot start the watcher (is wl-clipboard installed?): {e}")
            }
            tokio::time::sleep(Duration::from_secs(delay)).await;
            delay = (delay * 2).min(300);
        }
    })
}



/// Puts text back on the clipboard
pub async fn copy_to_clipboard(parts: Vec<String>, text: String)
{
    let Some((program, args)) = parts.split_first() else { return; };
    // wl-copy leaves a background process serving the data, so its output must not be piped
    let child = Command::new(program).args(args).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
    match child
    {
        Ok(mut child) =>
        {
            if let Some(mut stdin) = child.stdin.take()
                && let Err(e) = stdin.write_all(text.as_bytes()).await
            {
                eprintln!("[icebar] clipboard history: failed to copy: {e}");
            }
            let _ = tokio::time::timeout(COMMAND_TIMEOUT, child.wait()).await;
        }
        Err(e) => eprintln!("[icebar] clipboard history: cannot run the copy command: {e}")
    }
}





// ============ TESTS ============
#[cfg(test)]
mod tests
{
    use super::*;

    fn texts(data: &ClipboardHistoryData) -> Vec<&str> { data.visible().iter().map(|e| e.text.as_str()).collect() }

    #[test]
    fn copying_again_moves_to_top_and_keeps_pin()
    {
        let mut data = ClipboardHistoryData::default();
        data.add("a".into(), 10, 0);
        data.add("b".into(), 10, 0);
        data.toggle_pin(1);
        assert!(data.add("a".into(), 10, 0));
        assert_eq!(data.entries.len(), 2);
        assert_eq!(data.entries[0].text, "a");
        assert!(data.entries[0].pinned);
    }

    #[test]
    fn blank_and_repeated_text_is_ignored()
    {
        let mut data = ClipboardHistoryData::default();
        assert!(!data.add("  \n".into(), 10, 0));
        assert!(data.add("a".into(), 10, 0));
        assert!(!data.add("a".into(), 10, 0));
    }

    #[test]
    fn pins_survive_trimming_and_clearing()
    {
        let mut data = ClipboardHistoryData::default();
        data.add("keep".into(), 2, 0);
        data.toggle_pin(1);
        for text in ["a", "b", "c"] { data.add(text.into(), 2, 0); }
        assert_eq!(texts(&data), ["keep", "c", "b"]);
        data.clear_unpinned();
        assert_eq!(texts(&data), ["keep"]);
    }

    #[test]
    fn search_ignores_case()
    {
        let mut data = ClipboardHistoryData::default();
        data.add("Hello".into(), 10, 0);
        data.add("world".into(), 10, 0);
        data.search = "HEL".into();
        assert_eq!(texts(&data), ["Hello"]);
    }

    #[test]
    fn secrets_and_non_text_are_not_recorded()
    {
        let sensitive = ClipboardHistoryConfig::default().clipboard_history_sensitive_types;
        assert!(may_record("text/plain;charset=utf-8\nUTF8_STRING", &sensitive));
        assert!(!may_record("text/plain\nx-kde-passwordManagerHint", &sensitive));
        assert!(!may_record("image/png\ntext/html", &sensitive));
    }

    #[test]
    fn save_and_load_round_trip_with_private_permissions()
    {
        use std::os::unix::fs::PermissionsExt;

        let dir  = tempfile::tempdir().unwrap();
        let path = dir.path().join("sub/clipboard.json");
        let mut data = ClipboardHistoryData::default();
        data.add("saved".into(), 10, 0);
        data.save(&path).unwrap();
        assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);

        let mut loaded = ClipboardHistoryData::default();
        loaded.load(&path, 10);
        assert_eq!(loaded.entries[0].text, "saved");
    }

    #[tokio::test]
    async fn command_output_is_limited()
    {
        let echo = command(&["printf", "hello"]);
        assert_eq!(read_output(&echo, 5).await, Some(b"hello".to_vec()));
        assert_eq!(read_output(&echo, 4).await, None);
    }
}
