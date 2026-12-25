// ============ IMPORTS ============
use iced::{Alignment, Background, Border, Element, Length, Padding, Size, Task, widget::{button, column, container, mouse_area, opaque, responsive, row, stack, text, text_input, Space}};
use iced_layershell::reexport::{Anchor, Layer, NewLayerShellSettings, KeyboardInteractivity};
use serde::{Deserialize, Serialize};





// ============ CRATES ============
use crate::helpers::{color::{ColorType, Gradient, hex_color}, string::convert_text_to_rich_text, style::match_color_or_gradient};
use crate::modules::clipboard_history::ClipboardEntry;
use crate::windows::media_player_window::{MediaWindowButtonStyle, MediaWindowScrollbarConfig};
use crate::windows::notification_history_window::{format_time, panel_position, plain_text, scroll_list, to_radius};
use crate::{AppData, WindowInfo};
use crate::update::Message;





// ============ ENUM/STRUCT, ETC ============
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub enum ClipboardHeaderElement
{
    Title,
    Count,
    ClearAll,
    Close,
    Fill
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub enum ClipboardEntryElement
{
    Content,
    Time,
    Size,
    Pin,
    Delete,
    Fill
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct ClipboardHistoryWindowConfig
{
    pub window_size:               [u32; 2],
    pub window_padding:            u16,
    pub background_color:          ColorType,
    pub background_gradient:       Option<Gradient>,
    pub background_border_color:   ColorType,
    pub background_border_size:    f32,
    pub background_border_radius:  [f32; 4],
    pub section_spacing:           u16,
    pub header_order:              Vec<ClipboardHeaderElement>,
    pub header_spacing:            u16,
    pub title_text:                String,
    pub title_text_size:           u32,
    pub title_text_color:          ColorType,
    pub count_format:              String,
    pub count_text_size:           u32,
    pub count_text_color:          ColorType,
    pub show_search:               bool,
    pub search_placeholder:        String,
    pub search_text_size:          u32,
    pub search_text_color:         ColorType,
    pub search_placeholder_color:  ColorType,
    pub search_background_color:   ColorType,
    pub search_border_color:       ColorType,
    pub search_selection_color:    ColorType,
    pub search_padding:            u16,
    pub empty_text:                String,
    pub no_match_text:             String,
    pub empty_text_size:           u32,
    pub empty_text_color:          ColorType,
    pub clear_label:               String,
    pub close_label:               String,
    pub pin_label:                 String,
    pub unpin_label:               String,
    pub delete_label:              String,
    pub button_text_size:          u32,
    pub button_padding:            u16,
    pub button_style:              MediaWindowButtonStyle,
    pub entry_button_style:        MediaWindowButtonStyle,
    pub action_button_style:       MediaWindowButtonStyle,
    pub close_on_copy:             bool,
    pub preview_max_chars:         usize,
    pub preview_max_lines:         usize,
    /// Each inner list is one line of a card
    pub entry_rows:                Vec<Vec<ClipboardEntryElement>>,
    pub entry_spacing:             u16,
    pub entry_row_spacing:         u16,
    pub entry_element_spacing:     u16,
    pub entry_padding:             u16,
    pub entry_color:               ColorType,
    pub entry_gradient:            Option<Gradient>,
    pub entry_border_color:        ColorType,
    pub entry_pinned_border_color: ColorType,
    pub entry_border_size:         f32,
    pub entry_border_radius:       [f32; 4],
    pub content_text_size:         u32,
    pub time_format:               String,
    pub size_format:               String,
    pub info_text_size:            u32,
    pub info_text_color:           ColorType,
    pub scrollbar:                 MediaWindowScrollbarConfig
}

impl Default for ClipboardHistoryWindowConfig
{
    fn default() -> Self
    {
        // The text of an entry is itself the button that copies it
        let entry_button_style = MediaWindowButtonStyle
        {
            color:      ColorType::RGBA([0, 0, 0, 0]),
            text_color: hex_color("ffffff"),
            ..MediaWindowButtonStyle::default()
        };
        let action_button_style = MediaWindowButtonStyle
        {
            color:      ColorType::RGBA([0, 0, 0, 0]),
            text_color: hex_color("a1a1a1"),
            ..MediaWindowButtonStyle::default()
        };

        Self
        {
            window_size:               [380, 480],
            window_padding:            14,
            background_color:          hex_color("1c1c1c"),
            background_gradient:       None,
            background_border_color:   hex_color("3d3d3d"),
            background_border_size:    1.0,
            background_border_radius:  [12., 12., 12., 12.],
            section_spacing:           12,
            header_order:              vec![ClipboardHeaderElement::Title, ClipboardHeaderElement::Fill, ClipboardHeaderElement::ClearAll, ClipboardHeaderElement::Close],
            header_spacing:            8,
            title_text:                "Clipboard".into(),
            title_text_size:           16,
            title_text_color:          hex_color("ffffff"),
            count_format:              "{count}".into(),
            count_text_size:           12,
            count_text_color:          hex_color("a1a1a1"),
            show_search:               true,
            search_placeholder:        "Search".into(),
            search_text_size:          13,
            search_text_color:         hex_color("ffffff"),
            search_placeholder_color:  hex_color("a1a1a1"),
            search_background_color:   hex_color("2b2b2b"),
            search_border_color:       hex_color("3d3d3d"),
            search_selection_color:    hex_color("3d5a80"),
            search_padding:            7,
            empty_text:                "Nothing copied yet".into(),
            no_match_text:             "No matches".into(),
            empty_text_size:           13,
            empty_text_color:          hex_color("a1a1a1"),
            clear_label:               "Clear".into(),
            close_label:               "✕".into(),
            pin_label:                 "Pin".into(),
            unpin_label:               "Unpin".into(),
            delete_label:              "✕".into(),
            button_text_size:          12,
            button_padding:            5,
            button_style:              MediaWindowButtonStyle::default(),
            entry_button_style,
            action_button_style,
            close_on_copy:             true,
            preview_max_chars:         200,
            preview_max_lines:         3,
            entry_rows: vec!
            [
                vec![ClipboardEntryElement::Content],
                vec![ClipboardEntryElement::Time, ClipboardEntryElement::Fill, ClipboardEntryElement::Pin, ClipboardEntryElement::Delete]
            ],
            entry_spacing:             8,
            entry_row_spacing:         4,
            entry_element_spacing:     8,
            entry_padding:             8,
            entry_color:               hex_color("2b2b2b"),
            entry_gradient:            None,
            entry_border_color:        hex_color("3d3d3d"),
            entry_pinned_border_color: hex_color("78aeed"),
            entry_border_size:         1.0,
            entry_border_radius:       [8., 8., 8., 8.],
            content_text_size:         13,
            time_format:               "%d %b %H:%M".into(),
            size_format:               "{chars} chars".into(),
            info_text_size:            11,
            info_text_color:           hex_color("a1a1a1"),
            scrollbar:                 MediaWindowScrollbarConfig { show: true, ..Default::default() }
        }
    }
}





// ============ FUNCTIONS ============
/// One surface covers the screen outside the bar. It holds both the panel and the click-outside area
pub fn create_clipboard_history_window(app: &mut AppData) -> Task<Message>
{
    let id = iced::window::Id::unique();
    app.ids.insert(id, WindowInfo::ClipboardHistory);
    app.modules_data.clipboard_history_data.open_position = app.context_menu_data.mouse_position;

    let settings = NewLayerShellSettings
    {
        layer:                  Layer::Overlay,
        size:                   Some((0, 0)),
        exclusive_zone:         Some(0),
        keyboard_interactivity: KeyboardInteractivity::OnDemand,
        anchor:                 Anchor::Top | Anchor::Bottom | Anchor::Left | Anchor::Right,
        margin:                 Some((0, 0, 0, 0)),
        ..Default::default()
    };

    Task::done(Message::NewLayerShell { settings, id })
}



/// Shortens long entries, counting characters so multibyte text is never split
pub fn preview(content: &str, max_chars: usize, max_lines: usize) -> String
{
    let content = content.trim();
    let mut out = content.lines().take(max_lines.max(1)).collect::<Vec<_>>().join("\n");
    let mut shortened = content.lines().count() > max_lines.max(1);
    if let Some((end, _)) = out.char_indices().nth(max_chars)
    {
        out.truncate(end);
        shortened = true;
    }
    if shortened { out.push('…'); }
    out
}



fn styled_button<'a>(app: &'a AppData, label: &str, style: &MediaWindowButtonStyle, message: Message) -> Element<'a, Message>
{
    let cfg   = &app.ron_config.clipboard_history_window;
    let style = style.clone();
    button(convert_text_to_rich_text::<Message>(label).size(cfg.button_text_size as f32).font(app.default_font))
        .padding(cfg.button_padding)
        .style(move |_, status| style.to_iced_style(status))
        .on_press(message)
        .into()
}



fn entry_card<'a>(app: &'a AppData, entry: &'a ClipboardEntry) -> Element<'a, Message>
{
    let cfg = &app.ron_config.clipboard_history_window;
    let mut lines: Vec<Element<'a, Message>> = Vec::new();

    for elements in &cfg.entry_rows
    {
        let items: Vec<Element<'a, Message>> = elements.iter().map(|element| match element
        {
            ClipboardEntryElement::Content =>
            {
                let style = cfg.entry_button_style.clone();
                // Plain text on purpose: copied text must never be read as icebar's color markup
                let content = text(preview(&entry.text, cfg.preview_max_chars, cfg.preview_max_lines))
                    .size(cfg.content_text_size as f32)
                    .font(app.default_font)
                    .shaping(text::Shaping::Advanced)
                    .wrapping(text::Wrapping::WordOrGlyph)
                    .width(Length::Fill);
                button(content)
                    .width(Length::Fill)
                    .padding(cfg.button_padding)
                    .style(move |_, status| style.to_iced_style(status))
                    .on_press(Message::CopyClipboardEntry(entry.id))
                    .into()
            }
            ClipboardEntryElement::Time =>
                plain_text(app, format_time(entry.timestamp, &cfg.time_format, &chrono::Local), cfg.info_text_size, cfg.info_text_color).into(),
            ClipboardEntryElement::Size =>
                plain_text(app, cfg.size_format.replace("{chars}", &entry.text.chars().count().to_string()), cfg.info_text_size, cfg.info_text_color).into(),
            ClipboardEntryElement::Pin =>
                styled_button(app, if entry.pinned { &cfg.unpin_label } else { &cfg.pin_label }, &cfg.action_button_style, Message::ToggleClipboardPin(entry.id)),
            ClipboardEntryElement::Delete =>
                styled_button(app, &cfg.delete_label, &cfg.action_button_style, Message::RemoveClipboardEntry(entry.id)),
            ClipboardEntryElement::Fill => Space::new().width(Length::Fill).into()
        }).collect();

        lines.push(row(items).spacing(cfg.entry_element_spacing as f32).align_y(Alignment::Center).width(Length::Fill).into());
    }

    let border_color = if entry.pinned { cfg.entry_pinned_border_color } else { cfg.entry_border_color }.to_iced_color();
    let background = match_color_or_gradient(cfg.entry_gradient.as_ref(), cfg.entry_color);
    let (size, radius) = (cfg.entry_border_size, cfg.entry_border_radius);

    container(column(lines).spacing(cfg.entry_row_spacing as f32))
        .padding(cfg.entry_padding)
        .width(Length::Fill)
        .style(move |_| container::Style
        {
            background,
            border: Border { color: border_color, width: size, radius: to_radius(radius) },
            ..Default::default()
        })
        .into()
}



pub fn clipboard_history_window_view<'a>(app: &'a AppData) -> Element<'a, Message>
{
    responsive(move |area|
    {
        let [w, h]  = app.ron_config.clipboard_history_window.window_size;
        let panel   = Size::new((w as f32).min(area.width), (h as f32).min(area.height));
        let click   = app.modules_data.clipboard_history_data.open_position;
        let (x, y)  = panel_position(&app.ron_config.general.bar_position, click, area, panel);
        let outside = mouse_area(Space::new().width(Length::Fill).height(Length::Fill))
            .on_press(Message::CloseClipboardHistory);
        let inside  = container(opaque(container(panel_view(app)).width(panel.width).height(panel.height)))
            .padding(Padding { top: y, left: x, right: 0., bottom: 0. });

        stack![outside, inside].width(Length::Fill).height(Length::Fill).into()
    })
    .into()
}



fn search_box<'a>(app: &'a AppData) -> Element<'a, Message>
{
    let cfg = &app.ron_config.clipboard_history_window;
    let background = Background::Color(cfg.search_background_color.to_iced_color());
    let border = Border { color: cfg.search_border_color.to_iced_color(), width: 1.0, radius: to_radius(cfg.entry_border_radius) };
    let placeholder = cfg.search_placeholder_color.to_iced_color();
    let value = cfg.search_text_color.to_iced_color();
    let selection = cfg.search_selection_color.to_iced_color();

    text_input(&cfg.search_placeholder, &app.modules_data.clipboard_history_data.search)
        .on_input(Message::ClipboardSearch)
        .size(cfg.search_text_size as f32)
        .padding(cfg.search_padding)
        .font(app.default_font)
        .style(move |_, _| text_input::Style { background, border, icon: value, placeholder, value, selection })
        .into()
}



fn panel_view<'a>(app: &'a AppData) -> Element<'a, Message>
{
    let cfg  = &app.ron_config.clipboard_history_window;
    let data = &app.modules_data.clipboard_history_data;

    let header: Vec<Element<'a, Message>> = cfg.header_order.iter().map(|element| match element
    {
        ClipboardHeaderElement::Title    => plain_text(app, cfg.title_text.clone(), cfg.title_text_size, cfg.title_text_color).into(),
        ClipboardHeaderElement::Count    => plain_text(app, cfg.count_format.replace("{count}", &data.entries.len().to_string()), cfg.count_text_size, cfg.count_text_color).into(),
        ClipboardHeaderElement::ClearAll => styled_button(app, &cfg.clear_label, &cfg.button_style, Message::ClearClipboardHistory),
        ClipboardHeaderElement::Close    => styled_button(app, &cfg.close_label, &cfg.button_style, Message::CloseClipboardHistory),
        ClipboardHeaderElement::Fill     => Space::new().width(Length::Fill).into()
    }).collect();

    let visible = data.visible();
    let list: Element<'a, Message> = if visible.is_empty()
    {
        let message = if data.entries.is_empty() { &cfg.empty_text } else { &cfg.no_match_text };
        container(plain_text(app, message.clone(), cfg.empty_text_size, cfg.empty_text_color))
            .center(Length::Fill)
            .into()
    }
    else
    {
        let cards = visible.into_iter().map(|entry| entry_card(app, entry));
        scroll_list(column(cards).spacing(cfg.entry_spacing as f32).into(), &cfg.scrollbar)
    };

    let mut sections = column![row(header).spacing(cfg.header_spacing as f32).align_y(Alignment::Center).width(Length::Fill)]
        .spacing(cfg.section_spacing as f32);
    if cfg.show_search { sections = sections.push(search_box(app)); }

    let background = match_color_or_gradient(cfg.background_gradient.as_ref(), cfg.background_color);
    let border     = Border { color: cfg.background_border_color.to_iced_color(), width: cfg.background_border_size, radius: to_radius(cfg.background_border_radius) };

    container(sections.push(list))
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
    fn preview_limits_lines_and_characters()
    {
        assert_eq!(preview("a\nb\nc", 100, 2), "a\nb…");
        assert_eq!(preview("ééé", 2, 3), "éé…");
        assert_eq!(preview("  short  ", 100, 3), "short");
    }
}
