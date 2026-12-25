// ============ IMPORTS ============
use iced::widget::button;
use serde::{Deserialize, Serialize};
use std::{collections::{HashMap, VecDeque}, io::Write, path::{Path, PathBuf}, pin::Pin};
use zbus::OwnedVariant;





// ============ CRATES ============
use crate::helpers::color::{ColorType, Gradient};
use crate::helpers::style::{SideOption, TextOrientation, UserStyle, orient_text, set_style, match_color_or_gradient};
use crate::ron::ActionOnClick;
use crate::update::Message;
use crate::AppData;





// ============ CONSTANTS ============
const NOTIFICATIONS_NAME: &str = "org.freedesktop.Notifications";
const MAX_SUMMARY_CHARS:  usize = 300;
const URGENCY_NORMAL:     u8 = 1;
pub const URGENCY_CRITICAL: u8 = 2;





// ============ ENUM/STRUCT ============
/// A notification as it was seen on the bus, before it is stored
#[derive(Debug, Clone, Default)]
pub struct IncomingNotification
{
    pub caller:       String,
    pub serial:       u32,
    pub app_name:     String,
    pub replaces_id:  u32,
    pub summary:      String,
    pub body:         String,
    pub urgency:      u8,
    pub transient:    bool,
    pub replace_tag:  Option<String>
}

#[derive(Debug, Clone)]
pub enum NotificationEvent
{
    Posted(IncomingNotification),
    /// The daemon answered a `Notify` call with the id it gave the notification
    Assigned { caller: String, serial: u32, id: u32 }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HistoryEntry
{
    pub id:          u64,
    pub app_name:    String,
    pub summary:     String,
    pub body:        String,
    pub urgency:     u8,
    pub timestamp:   i64,
    pub read:        bool,
    #[serde(skip)]
    pub dbus_id:     Option<u32>,
    #[serde(skip)]
    pub replace_tag: Option<String>,
    #[serde(skip)]
    pub call:        Option<(String, u32)>
}

#[derive(Debug, Clone, Default)]
pub struct NotificationHistoryData
{
    pub entries:     VecDeque<HistoryEntry>,
    pub next_id:     u64,
    pub window_open: bool,
    pub open_position: (i32, i32),
    pub loaded:      bool
}

impl NotificationHistoryData
{
    pub fn unread_count(&self) -> usize { self.entries.iter().filter(|e| !e.read).count() }

    /// Returns true when the history changed and should be saved
    pub fn apply(&mut self, event: NotificationEvent, cfg: &NotificationHistoryConfig, now: i64) -> bool
    {
        match event
        {
            NotificationEvent::Assigned { caller, serial, id } =>
            {
                if let Some(entry) = self.entries.iter_mut().find(|e| e.call.as_ref().is_some_and(|(c, s)| *c == caller && *s == serial))
                {
                    entry.dbus_id = Some(id);
                    entry.call    = None;
                }
                false
            }

            NotificationEvent::Posted(n) =>
            {
                if cfg.notification_history_ignore_transient && n.transient { return false; }
                if cfg.notification_history_ignored_apps.iter().any(|a| a.eq_ignore_ascii_case(&n.app_name)) { return false; }

                // Volume popups, progress bars and similar update one notification in place
                let replaced = self.entries.iter().position(|e|
                {
                    e.app_name == n.app_name
                        && ((n.replaces_id != 0 && e.dbus_id == Some(n.replaces_id))
                            || (n.replace_tag.is_some() && e.replace_tag == n.replace_tag))
                });
                if let Some(index) = replaced { self.entries.remove(index); }

                self.next_id += 1;
                self.entries.push_front(HistoryEntry
                {
                    id:          self.next_id,
                    app_name:    n.app_name,
                    summary:     truncate_chars(&clean_markup(&n.summary), MAX_SUMMARY_CHARS),
                    body:        truncate_chars(&clean_markup(&n.body), cfg.notification_history_max_body_chars),
                    urgency:     n.urgency,
                    timestamp:   now,
                    read:        self.window_open,
                    dbus_id:     (n.replaces_id != 0).then_some(n.replaces_id),
                    replace_tag: n.replace_tag,
                    call:        Some((n.caller, n.serial))
                });
                self.trim(cfg.notification_history_max_entries);
                true
            }
        }
    }

    pub fn trim(&mut self, max_entries: usize) { self.entries.truncate(max_entries); }

    pub fn remove(&mut self, id: u64) { self.entries.retain(|e| e.id != id); }

    pub fn clear(&mut self) { self.entries.clear(); }

    pub fn mark_all_read(&mut self) { for entry in &mut self.entries { entry.read = true; } }

    pub fn load(&mut self, path: &Path, max_entries: usize)
    {
        self.loaded = true;
        let Ok(content) = std::fs::read_to_string(path) else { return; };
        match serde_json::from_str::<VecDeque<HistoryEntry>>(&content)
        {
            Ok(mut saved) =>
            {
                // Keep anything received before the file was loaded on top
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
                eprintln!("[icebar] notification history: unreadable file ({e}), keeping a copy as .corrupt");
                let _ = std::fs::rename(path, path.with_extension("corrupt"));
            }
        }
    }

    /// Notification text can be private, so the file is readable by its owner only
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





// ============ CONFIG ============
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct NotificationHistoryConfig
{
    pub notification_history_format:                        String,
    pub notification_history_format_unread:                 String,
    pub notification_history_max_entries:                   usize,
    pub notification_history_max_body_chars:                usize,
    pub notification_history_persist:                       bool,
    pub notification_history_file:                          Option<String>,
    pub notification_history_ignored_apps:                  Vec<String>,
    pub notification_history_ignore_transient:              bool,
    pub action_on_left_click_notification_history:          ActionOnClick,
    pub action_on_right_click_notification_history:         ActionOnClick,
    pub notification_history_padding:                       u16,
    pub notification_history_text_size:                     u32,
    pub notification_history_text_color:                    ColorType,
    pub notification_history_text_orientation:              TextOrientation,
    pub notification_history_button_color:                  ColorType,
    pub notification_history_button_hovered_color:          ColorType,
    pub notification_history_button_hovered_text_color:     ColorType,
    pub notification_history_button_pressed_text_color:     ColorType,
    pub notification_history_button_pressed_color:          ColorType,
    pub notification_history_border_color:                  ColorType,
    pub notification_history_border_size:                   f32,
    pub notification_history_border_radius:                 [f32; 4],
    pub notification_history_side_separator:                Option<SideOption>,
    pub notification_history_side_separator_color:          ColorType,
    pub notification_history_side_separator_width:          f32,
    pub notification_history_side_separator_height:         f32,
    pub notification_history_button_gradient_color:         Option<Gradient>,
    pub notification_history_button_hovered_gradient_color: Option<Gradient>,
    pub notification_history_button_pressed_gradient_color: Option<Gradient>,
    pub notification_history_button_shadow_color:           Option<ColorType>,
    pub notification_history_button_shadow_x:               f32,
    pub notification_history_button_shadow_y:               f32,
    pub notification_history_button_shadow_blur:            f32
}

impl Default for NotificationHistoryConfig
{
    fn default() -> Self
    {
        Self
        {
            notification_history_format:                        " 󰂚 {count} ".into(),
            notification_history_format_unread:                 " 󰂞 {unread} ".into(),
            notification_history_max_entries:                   100,
            notification_history_max_body_chars:                500,
            notification_history_persist:                       true,
            notification_history_file:                          None,
            notification_history_ignored_apps:                  Vec::new(),
            notification_history_ignore_transient:              true,
            action_on_left_click_notification_history:          ActionOnClick::DefaultAction,
            action_on_right_click_notification_history:         ActionOnClick::DefaultAction,
            notification_history_padding:                       0,
            notification_history_text_size:                     12,
            notification_history_text_color:                    ColorType::RGB([220, 220, 220]),
            notification_history_text_orientation:              TextOrientation::Horizontal,
            notification_history_button_color:                  ColorType::RGB([40, 40, 50]),
            notification_history_button_hovered_color:          ColorType::RGB([60, 60, 75]),
            notification_history_button_hovered_text_color:     ColorType::RGB([255, 255, 255]),
            notification_history_button_pressed_text_color:     ColorType::RGB([255, 255, 255]),
            notification_history_button_pressed_color:          ColorType::RGB([30, 30, 40]),
            notification_history_border_color:                  ColorType::RGB([80, 80, 100]),
            notification_history_border_size:                   1.0,
            notification_history_border_radius:                 [3.0, 3.0, 3.0, 3.0],
            notification_history_side_separator:                None,
            notification_history_side_separator_color:          ColorType::RGB([75, 75, 75]),
            notification_history_side_separator_width:          1.,
            notification_history_side_separator_height:         16.,
            notification_history_button_gradient_color:         None,
            notification_history_button_hovered_gradient_color: None,
            notification_history_button_pressed_gradient_color: None,
            notification_history_button_shadow_color:           None,
            notification_history_button_shadow_x:               0.0,
            notification_history_button_shadow_y:               0.0,
            notification_history_button_shadow_blur:            0.0
        }
    }
}





// ============ FUNCTIONS ============
pub fn history_file_path(cfg: &NotificationHistoryConfig) -> Option<PathBuf>
{
    if let Some(custom) = &cfg.notification_history_file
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
    Some(state_dir.join("icebar/notification_history.json"))
}



/// Loads the saved history once. Does nothing if the module is not used or persistence is off
pub fn load_history(data: &mut NotificationHistoryData, cfg: &NotificationHistoryConfig)
{
    if data.loaded || !cfg.notification_history_persist { return; }
    if let Some(path) = history_file_path(cfg) { data.load(&path, cfg.notification_history_max_entries); }
}



pub fn save_history(app: &AppData)
{
    let cfg = &app.ron_config.notification_history;
    if !cfg.notification_history_persist { return; }
    if let Some(path) = history_file_path(cfg)
        && let Err(e) = app.modules_data.notification_history_data.save(&path)
    {
        eprintln!("[icebar] notification history: failed to save: {e}");
    }
}



fn truncate_chars(text: &str, max: usize) -> String
{
    match text.char_indices().nth(max)
    {
        Some((end, _)) => format!("{}…", &text[..end]),
        None           => text.to_string()
    }
}



/// Removes the small HTML subset the notification spec allows in bodies
pub fn clean_markup(text: &str) -> String
{
    let mut out  = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('<')
    {
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        let tag_end = rest.find('>').filter(|&end|
        {
            let name = rest[1..end].trim_start_matches('/').split([' ', '/']).next().unwrap_or("");
            ["b", "i", "u", "a", "img", "br"].iter().any(|t| t.eq_ignore_ascii_case(name))
        });
        match tag_end
        {
            Some(end) =>
            {
                if rest[1..end].to_ascii_lowercase().starts_with("br") { out.push('\n'); }
                rest = &rest[end + 1..];
            }
            None =>
            {
                out.push('<');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    // "&amp;" goes last so "&amp;lt;" stays as the literal text "&lt;"
    out.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&")
}



pub fn define_notification_history_text(app: &AppData) -> String
{
    let cfg    = &app.ron_config.notification_history;
    let data   = &app.modules_data.notification_history_data;
    let unread = data.unread_count();
    let format = if unread > 0 { &cfg.notification_history_format_unread } else { &cfg.notification_history_format };
    let text   = format
        .replace("{count}", &data.entries.len().to_string())
        .replace("{unread}", &unread.to_string());
    orient_text(&text, &cfg.notification_history_text_orientation)
}



pub fn define_notification_history_style(app: &AppData, status: button::Status) -> iced::widget::button::Style
{
    let cfg = &app.ron_config.notification_history;
    let normal_background  = match_color_or_gradient(cfg.notification_history_button_gradient_color.as_ref(),         cfg.notification_history_button_color);
    let hovered_background = match_color_or_gradient(cfg.notification_history_button_hovered_gradient_color.as_ref(), cfg.notification_history_button_hovered_color);
    let pressed_background = match_color_or_gradient(cfg.notification_history_button_pressed_gradient_color.as_ref(), cfg.notification_history_button_pressed_color);
    set_style(UserStyle
    {
        status,
        hovered_text:       cfg.notification_history_button_hovered_text_color,
        pressed_text:       cfg.notification_history_button_pressed_text_color,
        normal_text:        cfg.notification_history_text_color,
        border_color:       cfg.notification_history_border_color,
        border_size:        cfg.notification_history_border_size,
        border_radius:      cfg.notification_history_border_radius,
        normal_background,
        hovered_background,
        pressed_background,
        shadow_color:       cfg.notification_history_button_shadow_color,
        shadow_x:           cfg.notification_history_button_shadow_x,
        shadow_y:           cfg.notification_history_button_shadow_y,
        shadow_blur:        cfg.notification_history_button_shadow_blur
    })
}





// ============ DBUS SUBSCRIPTION ============
type NotifyArgs = (String, u32, String, String, String, Vec<String>, HashMap<String, OwnedVariant>, i32);



fn hint_string(hints: &HashMap<String, OwnedVariant>, key: &str) -> Option<String>
{
    hints.get(key).and_then(|v| <&str>::try_from(&**v).ok()).map(str::to_string)
}



/// Turns a message seen by the monitor into an event. `pending` holds calls awaiting a reply
fn parse_message(msg: &zbus::Message, pending: &mut VecDeque<(String, u32)>) -> Option<NotificationEvent>
{
    let header = msg.header();
    match msg.message_type()
    {
        zbus::message::Type::MethodCall =>
        {
            if header.interface()?.as_str() != NOTIFICATIONS_NAME || header.member()?.as_str() != "Notify" { return None; }
            let caller = header.sender()?.to_string();
            let serial = msg.primary_header().serial_num().get();
            let (app_name, replaces_id, _icon, summary, body, _actions, hints, _timeout): NotifyArgs = msg.body().deserialize().ok()?;

            pending.push_back((caller.clone(), serial));
            if pending.len() > 64 { pending.pop_front(); }

            let urgency = hints.get("urgency").and_then(|v| u8::try_from(&**v).ok()).unwrap_or(URGENCY_NORMAL);
            let transient = hints.get("transient").is_some_and(|v|
                bool::try_from(&**v).unwrap_or_else(|_| i32::try_from(&**v).is_ok_and(|n| n != 0)));
            let replace_tag = hint_string(&hints, "x-canonical-private-synchronous")
                .or_else(|| hint_string(&hints, "x-dunst-stack-tag"));

            Some(NotificationEvent::Posted(IncomingNotification { caller, serial, app_name, replaces_id, summary, body, urgency, transient, replace_tag }))
        }

        zbus::message::Type::MethodReturn =>
        {
            let caller = header.destination()?.to_string();
            let serial = header.reply_serial()?.get();
            let index  = pending.iter().position(|(c, s)| *c == caller && *s == serial)?;
            pending.remove(index);
            let id: u32 = msg.body().deserialize().ok()?;
            Some(NotificationEvent::Assigned { caller, serial, id })
        }

        _ => None
    }
}



/// A monitor connection only listens: the running daemon keeps showing notifications as before
async fn connect_monitor() -> zbus::Result<zbus::MessageStream>
{
    let conn  = zbus::Connection::session().await?;
    let proxy = zbus::fdo::MonitoringProxy::new(&conn).await?;
    let rules =
    [
        zbus::MatchRule::builder()
            .msg_type(zbus::message::Type::MethodCall)
            .interface(NOTIFICATIONS_NAME)
            .member("Notify")
            .build()?,
        zbus::MatchRule::builder()
            .msg_type(zbus::message::Type::MethodReturn)
            .sender(NOTIFICATIONS_NAME)
            .build()?
    ];
    // Create the stream first so nothing sent right after BecomeMonitor is missed
    let stream = zbus::MessageStream::from(&conn);
    proxy.become_monitor(&rules, 0).await?;
    Ok(stream)
}



pub fn notification_history_subscription() -> Pin<Box<dyn futures::Stream<Item = Message> + Send>>
{
    Box::pin(async_stream::stream!
    {
        use futures::StreamExt;

        loop
        {
            match connect_monitor().await
            {
                Ok(mut messages) =>
                {
                    let mut pending = VecDeque::new();
                    while let Some(Ok(msg)) = messages.next().await
                    {
                        if let Some(event) = parse_message(&msg, &mut pending)
                        {
                            yield Message::NotificationReceived(event);
                        }
                    }
                    eprintln!("[icebar] notification history: monitor stream ended — reconnecting in 5s");
                }
                Err(e) => eprintln!("[icebar] notification history: cannot monitor the session bus: {e}")
            }
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
        }
    })
}





// ============ TESTS ============
#[cfg(test)]
mod tests
{
    use super::*;

    fn cfg() -> NotificationHistoryConfig { NotificationHistoryConfig::default() }

    fn notification(serial: u32, summary: &str) -> IncomingNotification
    {
        IncomingNotification { caller: ":1.1".into(), serial, app_name: "app".into(), summary: summary.into(), ..Default::default() }
    }

    fn post(data: &mut NotificationHistoryData, n: IncomingNotification) -> bool
    {
        data.apply(NotificationEvent::Posted(n), &cfg(), 0)
    }

    #[test]
    fn newest_entry_is_first()
    {
        let mut data = NotificationHistoryData::default();
        post(&mut data, notification(1, "a"));
        post(&mut data, notification(2, "b"));
        assert_eq!(data.entries[0].summary, "b");
        assert_eq!(data.unread_count(), 2);
    }

    #[test]
    fn replacement_uses_the_id_from_the_daemon_reply()
    {
        let mut data = NotificationHistoryData::default();
        post(&mut data, notification(1, "10%"));
        data.apply(NotificationEvent::Assigned { caller: ":1.1".into(), serial: 1, id: 7 }, &cfg(), 0);
        post(&mut data, IncomingNotification { replaces_id: 7, ..notification(2, "20%") });
        assert_eq!(data.entries.len(), 1);
        assert_eq!(data.entries[0].summary, "20%");
    }

    #[test]
    fn replacement_does_not_cross_apps()
    {
        let mut data = NotificationHistoryData::default();
        post(&mut data, IncomingNotification { replaces_id: 7, ..notification(1, "a") });
        post(&mut data, IncomingNotification { replaces_id: 7, app_name: "other".into(), ..notification(2, "b") });
        assert_eq!(data.entries.len(), 2);
    }

    #[test]
    fn stack_tag_replaces_previous_entry()
    {
        let mut data = NotificationHistoryData::default();
        let tagged = |serial, s| IncomingNotification { replace_tag: Some("volume".into()), ..notification(serial, s) };
        post(&mut data, tagged(1, "10%"));
        post(&mut data, tagged(2, "20%"));
        assert_eq!(data.entries.len(), 1);
    }

    #[test]
    fn transient_and_ignored_apps_are_skipped()
    {
        let mut data = NotificationHistoryData::default();
        assert!(!post(&mut data, IncomingNotification { transient: true, ..notification(1, "a") }));
        let config = NotificationHistoryConfig { notification_history_ignored_apps: vec!["APP".into()], ..cfg() };
        assert!(!data.apply(NotificationEvent::Posted(notification(2, "b")), &config, 0));
        assert!(data.entries.is_empty());
    }

    #[test]
    fn history_is_capped()
    {
        let mut data = NotificationHistoryData::default();
        let config = NotificationHistoryConfig { notification_history_max_entries: 2, ..cfg() };
        for i in 1..=5 { data.apply(NotificationEvent::Posted(notification(i, "x")), &config, 0); }
        assert_eq!(data.entries.len(), 2);
    }

    #[test]
    fn markup_is_removed_but_plain_angle_brackets_stay()
    {
        assert_eq!(clean_markup("<b>Hi</b><br/><a href=\"x\">link</a> &amp; more"), "Hi\nlink & more");
        assert_eq!(clean_markup("1 < 2 > 0"), "1 < 2 > 0");
        assert_eq!(clean_markup("Vec<String> &amp;lt;"), "Vec<String> &lt;");
        assert_eq!(clean_markup("open <"), "open <");
    }

    #[test]
    fn truncation_respects_multibyte_characters()
    {
        assert_eq!(truncate_chars("ééé", 2), "éé…");
        assert_eq!(truncate_chars("éé", 2), "éé");
    }

    #[test]
    fn save_and_load_round_trip_with_private_permissions()
    {
        use std::os::unix::fs::PermissionsExt;

        let dir  = tempfile::tempdir().unwrap();
        let path = dir.path().join("sub/history.json");
        let mut data = NotificationHistoryData::default();
        post(&mut data, notification(1, "saved"));
        data.save(&path).unwrap();
        assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);

        let mut loaded = NotificationHistoryData::default();
        loaded.load(&path, 10);
        assert_eq!(loaded.entries[0].summary, "saved");
        assert_eq!(loaded.entries[0].dbus_id, None);
    }

    #[test]
    fn corrupt_file_is_set_aside()
    {
        let dir  = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.json");
        std::fs::write(&path, "not json").unwrap();
        let mut data = NotificationHistoryData::default();
        data.load(&path, 10);
        assert!(data.entries.is_empty());
        assert!(dir.path().join("history.corrupt").exists());
    }

    #[test]
    fn general_style_applies_to_this_module()
    {
        let mut config: crate::ron::BarConfig = ron::from_str("(general_style: (general_text_size: Some(31)))").unwrap();
        crate::helpers::ron_general::apply_general_settings(&mut config);
        assert_eq!(config.notification_history.notification_history_text_size, 31);
    }
}
