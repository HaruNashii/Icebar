// ============ IMPORTS ============
use chrono::TimeZone;
use iced::{Alignment, Border, border::Radius, Element, Length, Padding, Size, Task, widget::{button, column, container, mouse_area, opaque, responsive, row, scrollable, stack, text, Space}};
use iced_layershell::reexport::{Anchor, Layer, NewLayerShellSettings, KeyboardInteractivity};
use serde::{Deserialize, Serialize};
use std::fmt::Write;





// ============ CRATES ============
use crate::helpers::{color::{ColorType, Gradient, hex_color}, string::convert_text_to_rich_text, style::match_color_or_gradient};
use crate::modules::notification_history::{HistoryEntry, URGENCY_CRITICAL};
use crate::windows::media_player_window::{MediaWindowButtonStyle, MediaWindowScrollbarConfig};
use crate::{AppData, WindowInfo};
use crate::ron::BarPosition;
use crate::update::Message;





// ============ ENUM/STRUCT, ETC ============
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub enum HeaderElement
{
    Title,
    Count,
    ClearAll,
    Close,
    Fill
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub enum EntryElement
{
    AppName,
    Summary,
    Body,
    Time,
    Delete,
    Fill
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct NotificationHistoryWindowConfig
{
    pub window_size:             [u32; 2],
    pub window_padding:          u16,
    pub background_color:        ColorType,
    pub background_gradient:     Option<Gradient>,
    pub background_border_color: ColorType,
    pub background_border_size:  f32,
    pub background_border_radius: [f32; 4],
    pub section_spacing:         u16,
    pub header_order:            Vec<HeaderElement>,
    pub header_spacing:          u16,
    pub title_text:              String,
    pub title_text_size:         u32,
    pub title_text_color:        ColorType,
    pub count_format:            String,
    pub count_text_size:         u32,
    pub count_text_color:        ColorType,
    pub empty_text:              String,
    pub empty_text_size:         u32,
    pub empty_text_color:        ColorType,
    pub clear_label:             String,
    pub close_label:             String,
    pub delete_label:            String,
    pub button_text_size:        u32,
    pub button_padding:          u16,
    pub button_style:            MediaWindowButtonStyle,
    pub delete_button_style:     MediaWindowButtonStyle,
    /// Each inner list is one line of a notification card
    pub entry_rows:              Vec<Vec<EntryElement>>,
    pub entry_spacing:           u16,
    pub entry_row_spacing:       u16,
    pub entry_element_spacing:   u16,
    pub entry_padding:           u16,
    pub entry_color:             ColorType,
    pub entry_gradient:          Option<Gradient>,
    pub entry_border_color:      ColorType,
    pub entry_unread_border_color:   ColorType,
    pub entry_critical_border_color: ColorType,
    pub entry_border_size:       f32,
    pub entry_border_radius:     [f32; 4],
    pub app_name_text_size:      u32,
    pub app_name_text_color:     ColorType,
    pub summary_text_size:       u32,
    pub summary_text_color:      ColorType,
    pub body_text_size:          u32,
    pub body_text_color:         ColorType,
    pub time_format:             String,
    pub time_text_size:          u32,
    pub time_text_color:         ColorType,
    pub scrollbar:               MediaWindowScrollbarConfig
}

impl Default for NotificationHistoryWindowConfig
{
    fn default() -> Self
    {
        let button_style = MediaWindowButtonStyle::default();
        let delete_button_style = MediaWindowButtonStyle
        {
            color:      ColorType::RGBA([0, 0, 0, 0]),
            text_color: hex_color("a1a1a1"),
            ..MediaWindowButtonStyle::default()
        };

        Self
        {
            window_size:              [380, 480],
            window_padding:           14,
            background_color:         hex_color("1c1c1c"),
            background_gradient:      None,
            background_border_color:  hex_color("3d3d3d"),
            background_border_size:   1.0,
            background_border_radius: [12., 12., 12., 12.],
            section_spacing:          12,
            header_order:             vec![HeaderElement::Title, HeaderElement::Fill, HeaderElement::ClearAll, HeaderElement::Close],
            header_spacing:           8,
            title_text:               "Notifications".into(),
            title_text_size:          16,
            title_text_color:         hex_color("ffffff"),
            count_format:             "{count}".into(),
            count_text_size:          12,
            count_text_color:         hex_color("a1a1a1"),
            empty_text:               "No notifications".into(),
            empty_text_size:          13,
            empty_text_color:         hex_color("a1a1a1"),
            clear_label:              "Clear all".into(),
            close_label:              "✕".into(),
            delete_label:             "✕".into(),
            button_text_size:         12,
            button_padding:           5,
            button_style,
            delete_button_style,
            entry_rows: vec!
            [
                vec![EntryElement::AppName, EntryElement::Fill, EntryElement::Time, EntryElement::Delete],
                vec![EntryElement::Summary],
                vec![EntryElement::Body]
            ],
            entry_spacing:               8,
            entry_row_spacing:           4,
            entry_element_spacing:       8,
            entry_padding:               10,
            entry_color:                 hex_color("2b2b2b"),
            entry_gradient:              None,
            entry_border_color:          hex_color("3d3d3d"),
            entry_unread_border_color:   hex_color("78aeed"),
            entry_critical_border_color: hex_color("e06c75"),
            entry_border_size:           1.0,
            entry_border_radius:         [8., 8., 8., 8.],
            app_name_text_size:          11,
            app_name_text_color:         hex_color("78aeed"),
            summary_text_size:           14,
            summary_text_color:          hex_color("ffffff"),
            body_text_size:              12,
            body_text_color:             hex_color("d0d0d0"),
            time_format:                 "%d %b %H:%M".into(),
            time_text_size:              11,
            time_text_color:             hex_color("a1a1a1"),
            scrollbar:                   MediaWindowScrollbarConfig { show: true, ..Default::default() }
        }
    }
}





// ============ FUNCTIONS ============
/// One surface covers the screen outside the bar. It holds both the panel and the click-outside area,
/// so the compositor cannot stack one above the other
pub fn create_notification_history_window(app: &mut AppData) -> Task<Message>
{
    let id = iced::window::Id::unique();
    app.ids.insert(id, WindowInfo::NotificationHistory);
    // Remember where the click happened; later cursor movement must not drag the panel around
    app.modules_data.notification_history_data.open_position = app.context_menu_data.mouse_position;

    let settings = NewLayerShellSettings
    {
        layer:                  Layer::Overlay,
        // Zero size with all four anchors: the compositor fills the free area
        size:                   Some((0, 0)),
        exclusive_zone:         Some(0),
        keyboard_interactivity: KeyboardInteractivity::OnDemand,
        anchor:                 Anchor::Top | Anchor::Bottom | Anchor::Left | Anchor::Right,
        margin:                 Some((0, 0, 0, 0)),
        ..Default::default()
    };

    Task::done(Message::NewLayerShell { settings, id })
}



/// Top-left corner of the panel: next to the bar, centred on the click, kept inside the area
pub(crate) fn panel_position(bar: &BarPosition, click: (i32, i32), area: Size, panel: Size) -> (f32, f32)
{
    let max_x = (area.width  - panel.width).max(0.);
    let max_y = (area.height - panel.height).max(0.);
    let x = (click.0 as f32 - panel.width  / 2.).clamp(0., max_x);
    let y = (click.1 as f32 - panel.height / 2.).clamp(0., max_y);
    match bar
    {
        BarPosition::Up    => (x, 0.),
        BarPosition::Down  => (x, max_y),
        BarPosition::Left  => (0., y),
        BarPosition::Right => (max_x, y)
    }
}



// Same corner order as the rest of icebar (see helpers/style.rs)
pub(crate) fn to_radius(r: [f32; 4]) -> Radius
{
    Radius { top_left: r[0], top_right: r[1], bottom_left: r[2], bottom_right: r[3] }
}



/// An invalid `time_format` gives an empty string instead of a panic
pub fn format_time<Tz: TimeZone>(timestamp: i64, format: &str, zone: &Tz) -> String
where Tz::Offset: std::fmt::Display
{
    let Some(time) = zone.timestamp_opt(timestamp, 0).single() else { return String::new(); };
    let mut out = String::new();
    if write!(out, "{}", time.format(format)).is_err() { out.clear(); }
    out
}



/// Plain text on purpose: notification content must never be read as icebar's color markup
pub(crate) fn plain_text<'a>(app: &'a AppData, content: String, size: u32, color: ColorType) -> iced::widget::Text<'a>
{
    text(content)
        .size(size as f32)
        .color(color.to_iced_color())
        .font(app.default_font)
        .shaping(text::Shaping::Advanced)
}



fn styled_button<'a>(app: &'a AppData, label: &str, style: &MediaWindowButtonStyle, message: Message) -> Element<'a, Message>
{
    let cfg   = &app.ron_config.notification_history_window;
    let style = style.clone();
    button(convert_text_to_rich_text::<Message>(label).size(cfg.button_text_size as f32).font(app.default_font))
        .padding(cfg.button_padding)
        .style(move |_, status| style.to_iced_style(status))
        .on_press(message)
        .into()
}



fn entry_card<'a>(app: &'a AppData, entry: &'a HistoryEntry) -> Element<'a, Message>
{
    let cfg = &app.ron_config.notification_history_window;
    let mut lines: Vec<Element<'a, Message>> = Vec::new();

    for elements in &cfg.entry_rows
    {
        let mut items: Vec<Element<'a, Message>> = Vec::new();
        let mut has_content = false;
        for element in elements
        {
            let item: Element<'a, Message> = match element
            {
                EntryElement::AppName if !entry.app_name.is_empty() =>
                    plain_text(app, entry.app_name.clone(), cfg.app_name_text_size, cfg.app_name_text_color).into(),
                EntryElement::Summary if !entry.summary.is_empty() =>
                    plain_text(app, entry.summary.clone(), cfg.summary_text_size, cfg.summary_text_color)
                        .width(Length::Fill).wrapping(text::Wrapping::WordOrGlyph).into(),
                EntryElement::Body if !entry.body.is_empty() =>
                    plain_text(app, entry.body.clone(), cfg.body_text_size, cfg.body_text_color)
                        .width(Length::Fill).wrapping(text::Wrapping::WordOrGlyph).into(),
                EntryElement::Time =>
                    plain_text(app, format_time(entry.timestamp, &cfg.time_format, &chrono::Local), cfg.time_text_size, cfg.time_text_color).into(),
                EntryElement::Delete =>
                    styled_button(app, &cfg.delete_label, &cfg.delete_button_style, Message::RemoveNotification(entry.id)),
                EntryElement::Fill =>
                {
                    items.push(Space::new().width(Length::Fill).into());
                    continue;
                }
                _ => continue
            };
            has_content = true;
            items.push(item);
        }
        if has_content
        {
            lines.push(row(items).spacing(cfg.entry_element_spacing as f32).align_y(Alignment::Center).width(Length::Fill).into());
        }
    }

    let border_color = if entry.urgency >= URGENCY_CRITICAL { cfg.entry_critical_border_color }
        else if !entry.read                                 { cfg.entry_unread_border_color }
        else                                                { cfg.entry_border_color }
        .to_iced_color();
    let background = match_color_or_gradient(cfg.entry_gradient.as_ref(), cfg.entry_color);
    let (size, radius) = (cfg.entry_border_size, cfg.entry_border_radius);

    container(column(lines).spacing(cfg.entry_row_spacing as f32))
        .padding(cfg.entry_padding)
        .width(Length::Fill)
        .style(move |_| container::Style
        {
            background,
            border:     Border { color: border_color, width: size, radius: to_radius(radius) },
            ..Default::default()
        })
        .into()
}



/// A vertical scrolling list with the configured scrollbar
pub(crate) fn scroll_list<'a>(content: Element<'a, Message>, config: &MediaWindowScrollbarConfig) -> Element<'a, Message>
{
    let bar   = config;
    let (bar_width, bar_margin, scroller_width) = if bar.show { (bar.width, bar.margin, bar.scroller_width) } else { (0, 0, 0) };
    let bar_style = bar.clone();

    scrollable(content)
        .direction(scrollable::Direction::Vertical(
            scrollable::Scrollbar::new()
                .width(bar_width as f32)
                .margin(bar_margin as f32)
                .scroller_width(scroller_width as f32)
                .spacing(if bar.show { 2. } else { 0. })
        ))
        .style(move |theme, status|
        {
            let scroller = match status
            {
                scrollable::Status::Dragged { .. } => bar_style.scroller_dragging_color,
                scrollable::Status::Hovered { .. } => bar_style.scroller_hovered_color,
                _                                  => bar_style.scroller_color
            };
            let mut style = scrollable::default(theme, status);
            let rail = scrollable::Rail
            {
                background: Some(bar_style.rail_color.to_iced_color().into()),
                border:     Border { color: bar_style.rail_border_color.to_iced_color(), width: bar_style.rail_border_width, radius: to_radius(bar_style.border_radius) },
                scroller:   scrollable::Scroller
                {
                    background: scroller.to_iced_color().into(),
                    border:     Border { color: bar_style.scroller_border_color.to_iced_color(), width: bar_style.scroller_border_width, radius: to_radius(bar_style.border_radius) }
                }
            };
            style.vertical_rail = rail;
            style
        })
        .height(Length::Fill)
        .width(Length::Fill)
        .into()
}



pub fn notification_history_window_view<'a>(app: &'a AppData) -> Element<'a, Message>
{
    responsive(move |area|
    {
        let [w, h]  = app.ron_config.notification_history_window.window_size;
        let panel   = Size::new((w as f32).min(area.width), (h as f32).min(area.height));
        let click   = app.modules_data.notification_history_data.open_position;
        let (x, y)  = panel_position(&app.ron_config.general.bar_position, click, area, panel);
        let outside = mouse_area(Space::new().width(Length::Fill).height(Length::Fill))
            .on_press(Message::CloseNotificationHistory);
        let inside  = container(opaque(container(panel_view(app)).width(panel.width).height(panel.height)))
            .padding(Padding { top: y, left: x, right: 0., bottom: 0. });

        stack![outside, inside].width(Length::Fill).height(Length::Fill).into()
    })
    .into()
}



fn panel_view<'a>(app: &'a AppData) -> Element<'a, Message>
{
    let cfg  = &app.ron_config.notification_history_window;
    let data = &app.modules_data.notification_history_data;

    let header: Vec<Element<'a, Message>> = cfg.header_order.iter().map(|element| match element
    {
        HeaderElement::Title    => plain_text(app, cfg.title_text.clone(), cfg.title_text_size, cfg.title_text_color).into(),
        HeaderElement::Count    => plain_text(app, cfg.count_format.replace("{count}", &data.entries.len().to_string()), cfg.count_text_size, cfg.count_text_color).into(),
        HeaderElement::ClearAll => styled_button(app, &cfg.clear_label, &cfg.button_style, Message::ClearNotificationHistory),
        HeaderElement::Close    => styled_button(app, &cfg.close_label, &cfg.button_style, Message::CloseNotificationHistory),
        HeaderElement::Fill     => Space::new().width(Length::Fill).into()
    }).collect();

    let list: Element<'a, Message> = if data.entries.is_empty()
    {
        container(plain_text(app, cfg.empty_text.clone(), cfg.empty_text_size, cfg.empty_text_color))
            .center(Length::Fill)
            .into()
    }
    else
    {
        let cards = data.entries.iter().map(|entry| entry_card(app, entry));
        scroll_list(column(cards).spacing(cfg.entry_spacing as f32).into(), &cfg.scrollbar)
    };

    let background = match_color_or_gradient(cfg.background_gradient.as_ref(), cfg.background_color);
    let border     = Border { color: cfg.background_border_color.to_iced_color(), width: cfg.background_border_size, radius: to_radius(cfg.background_border_radius) };

    container
    (
        column![row(header).spacing(cfg.header_spacing as f32).align_y(Alignment::Center).width(Length::Fill), list]
            .spacing(cfg.section_spacing as f32)
    )
    .padding(cfg.window_padding)
    .width(Length::Fill)
    .height(Length::Fill)
    .style(move |_| container::Style { background, border, ..Default::default() })
    .into()
}





// ============ TESTS ============
#[cfg(test)]
mod tests
{
    use super::*;

    #[test]
    fn time_is_formatted()
    {
        assert_eq!(format_time(0, "%Y-%m-%d %H:%M", &chrono::Utc), "1970-01-01 00:00");
    }

    #[test]
    fn invalid_time_format_does_not_panic()
    {
        assert_eq!(format_time(0, "%Q", &chrono::Utc), "");
    }

    #[test]
    fn panel_stays_next_to_the_bar_and_inside_the_area()
    {
        let area  = Size::new(1000., 600.);
        let panel = Size::new(200., 300.);
        assert_eq!(panel_position(&BarPosition::Up,    (990, 20), area, panel), (800., 0.));
        assert_eq!(panel_position(&BarPosition::Down,  (500, 20), area, panel), (400., 300.));
        assert_eq!(panel_position(&BarPosition::Left,  (20, 10),  area, panel), (0., 0.));
        assert_eq!(panel_position(&BarPosition::Right, (20, 300), area, panel), (800., 150.));
    }
}
