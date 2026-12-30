// ============ IMPORTS ============
use iced::{Alignment, Element, Length, Theme, widget::{image, text, Space, button, column, container, mouse_area, row}};
use iced_gif::gif;





// ============ CRATES ============
use crate::{helpers::{misc::{create_button_container, create_button_container_without_hover_message, ButtonStyles}, string::{convert_text_to_rich_text, convert_text_to_rich_text_ellipsized}, style::{apply_separator, bar_style, orient_text}}, modules::{cpu::define_cpu_style, cpu_temp::define_cpu_temp_style, battery::define_battery_style, focused_window::{define_focused_window_style, define_focused_window_text}, ram::define_ram_style, volume::define_volume_text}};
use crate::modules::{image::{PreloadedImage, define_image_style}, disk::define_disk_style, clock::define_clock_style, custom_modules::{define_custom_module_style, define_custom_module_text}, data::Modules, group_of_modules::group_container_style, media_player::{create_media_button, define_button_data, define_media_player_buttons_text, define_media_player_metadata_style, define_media_player_metadata_text}, network::{define_network_style, define_network_text}, power_profile::{define_power_profile_rich_text, define_power_profile_style}, tray::{define_tray_icon, define_tray_style}, volume::{define_volume_input_style, define_volume_output_style}, workspaces::{build_workspace_style, define_workspaces_size, define_workspaces_style, define_workspaces_text}};
use crate::ron::{ActionOnClick, BarPosition};
use crate::windows::context_menu::context_menu_view;
use crate::update::Message;
use crate::{windows::warning::warning_view, MAIN_ID, AppData, WindowInfo, id_info};
use crate::windows::calendar::calendar_view;
use crate::windows::notification_history_window::notification_history_window_view;
use crate::modules::notification_history::{define_notification_history_style, define_notification_history_text};
use crate::modules::clipboard_history::{define_clipboard_history_style, define_clipboard_history_text};
use crate::windows::clipboard_history_window::clipboard_history_window_view;
use crate::windows::volume_mixer::{volume_mixer_view, MixerKind};
use crate::windows::media_player_window::media_player_window_view;





// ============ ENUM/STRUCT, ETC ============
#[derive(Default, Clone, Copy)]
pub enum Axis 
{
    #[default] Horizontal,
    Vertical
}





// ============ FUNCTIONS ============
pub fn view(app: &AppData, id: iced::window::Id) -> Element<'_, Message>
{
    match id_info(app, id)
    {
        Some(WindowInfo::ContextMenuBackdrop) =>
        {
            return container(
                mouse_area(
                    container(
                        Space::new()
                            .width(Length::Fill)
                            .height(Length::Fill)
                    )
                    .width(Length::Fill)
                    .height(Length::Fill)
                )
                .on_press(Message::CloseContextMenu)
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .into();
        }

        Some(WindowInfo::ContextMenu) =>
            return context_menu_view(&app.context_menu_data, &app.ron_config),

        Some(WindowInfo::Calendar) =>
            return calendar_view(app),

        Some(WindowInfo::VolumeOutputMixer) =>
            return volume_mixer_view(app, MixerKind::Output),

        Some(WindowInfo::VolumeInputMixer) =>
            return volume_mixer_view(app, MixerKind::Input),

        Some(WindowInfo::MediaPlayerWindow) =>
            return media_player_window_view(app),

        Some(WindowInfo::NotificationHistory) =>
            return notification_history_window_view(app),

        Some(WindowInfo::ClipboardHistory) =>
            return clipboard_history_window_view(app),

        Some(WindowInfo::Warning) if app.config_parsed_failed =>
        {
            return warning_view(&app.warning_err);
        }

        _ => {}
    };

    MAIN_ID.get_or_init(|| id);
    main_bar_view(app)
}

fn main_bar_view(app: &AppData) -> Element<'_, Message>
{
    let axis = match app.ron_config.general.bar_position 
    {
        BarPosition::Left | BarPosition::Right => Axis::Vertical,
        _ => Axis::Horizontal
    };

    let start  = build_modules(&app.ron_config.general.left_modules, app, axis);
    let center = build_modules(&app.ron_config.general.center_modules, app, axis);
    let end    = build_modules(&app.ron_config.general.right_modules, app, axis);
    let content = axis_layout(app.ron_config.general.bar_side_spaces_size, axis, start, center, end);
    let fixed_bar_size_y = if app.ron_config.general.bar_size[1] == 0 { app.monitor_size.1 } else { app.ron_config.general.bar_size[1] };
    let fixed_bar_size_x = if app.ron_config.general.bar_size[0] == 0 { app.monitor_size.0 } else { app.ron_config.general.bar_size[0] };

    container
    (
        mouse_area
        (
            container(content).height(Length::Fixed(fixed_bar_size_y as f32)).width(Length::Fixed(fixed_bar_size_x as f32)).style(bar_style(app))
        )
        .on_enter(Message::BarEnter)
        .on_exit(Message::BarLeave)
    ).width(Length::Fill).height(Length::Fill).center(Length::Fill).into()
}



fn build_modules<'a>(list_of_modules: &'a Vec<Modules>, app: &'a AppData, axis: Axis) -> Element<'a, Message>
{
    build_modules_with_spacing(list_of_modules, app, axis, app.ron_config.general.spacing_between_all_modules)
}

fn build_modules_with_spacing<'a>(list_of_modules: &'a Vec<Modules>, app: &'a AppData, axis: Axis, spacing: u32) -> Element<'a, Message> 
{
    let mut children = Vec::new();
    for item in list_of_modules
    {
        let element: Element<_> = match item
        {   
            Modules::Tray =>
            {
                let children: Vec<Element<_>> = app.modules_data.tray_icons.iter().map(|(icon, combined)|
                {
                    let button_content = define_tray_icon(app, icon);
                    let tray_styles = ButtonStyles::from_fn(app, define_tray_style);
                    button(button_content).style(move |_: &Theme, status: button::Status|
                    {
                        match status
                        {
                            button::Status::Hovered => tray_styles.hovered,
                            button::Status::Pressed => tray_styles.pressed,
                            _                       => tray_styles.active,
                        }
                    }).padding(app.ron_config.tray.tray_button_size).on_press(Message::TrayIconClicked(combined.clone())).into()
                }).collect();
             
                let inner: Element<_> = match axis
                {
                    Axis::Horizontal => row(children).spacing(app.ron_config.tray.tray_spacing).align_y(Alignment::Center).into(),
                    Axis::Vertical   => column(children).spacing(app.ron_config.tray.tray_spacing).align_x(Alignment::Center).into()
                };
             
                apply_separator
                (
                    inner,
                    app.ron_config.tray.tray_side_separator,
                    app.ron_config.tray.tray_side_separator_color.to_iced_color(),
                    app.ron_config.tray.tray_side_separator_width,
                    app.ron_config.tray.tray_side_separator_height
                )
            },
             
             
            Modules::HyprWorkspaces | Modules::SwayWorkspaces | Modules::NiriWorkspaces | Modules::PlasmaWorkspaces | Modules::CosmicWorkspaces =>
            {
                let workspace_buttons = app.modules_data.workspace_data.visible_workspaces.iter().map(|i|
                {
                    let workspace_id = *i;
                    let non_color_workspace_text = define_workspaces_text(app, workspace_id);
                    let size = define_workspaces_size(app, workspace_id);
                    let ws = build_workspace_style(app, workspace_id);
                    let workspace_text = convert_text_to_rich_text(&non_color_workspace_text);
                    button(workspace_text.wrapping(iced::widget::text::Wrapping::Word).font(app.default_font).size(app.ron_config.workspace.workspace_text_size).center())
                    .padding(app.ron_config.workspace.workspace_padding)
                    .style(move |_: &Theme, status: button::Status| define_workspaces_style(ws.clone(), status))
                    .width(size.0)
                    .height(size.1)
                    .on_press(Message::WorkspaceButtonPressed(workspace_id))
                    .into()
                });
             
                let inner: Element<_> = match axis
                {
                    Axis::Horizontal => mouse_area(row(workspace_buttons).align_y(Alignment::Center).spacing(app.ron_config.workspace.workspace_spacing))
                        .on_enter(Message::IsHoveringWorkspace(true))
                        .on_exit(Message::IsHoveringWorkspace(false))
                        .into(),
                    Axis::Vertical => mouse_area(column(workspace_buttons).align_x(Alignment::Center).spacing(app.ron_config.workspace.workspace_spacing))
                        .on_enter(Message::IsHoveringWorkspace(true))
                        .on_exit(Message::IsHoveringWorkspace(false))
                        .into()
                };
             
                apply_separator
                (
                    inner,
                    app.ron_config.workspace.workspace_side_separator,
                    app.ron_config.workspace.workspace_side_separator_color.to_iced_color(),
                    app.ron_config.workspace.workspace_side_separator_width,
                    app.ron_config.workspace.workspace_side_separator_height
                )
            },
             
             
            Modules::MediaPlayerMetaData =>
            {
                if app.ron_config.media_player_metadata.dont_show_metadata_if_empty && app.modules_data.media_player_data.metadata.is_empty()
                {
                    continue;
                }
             
                let text_to_send = define_media_player_metadata_text(app);
                let left_click_metadata_message: Message  = match &app.ron_config.media_player_metadata.action_on_left_click_media_player_metadata  { ActionOnClick::ToggleAltClockAndCycleClockTimezones => Message::ToggleAltClockAndCycleClockTimeZones, ActionOnClick::CycleClockTimezones => Message::CycleClockTimeZones, ActionOnClick::Nothing => Message::Nothing, ActionOnClick::DefaultAction => Message::ShowMediaPlayerWindow, ActionOnClick::ShowCalendar => Message::ShowCalendar, ActionOnClick::ShowNotificationHistory => Message::ShowNotificationHistory, ActionOnClick::ShowClipboardHistory => Message::ShowClipboardHistory, ActionOnClick::ShowVolumeOutputMixer => Message::ShowVolumeOutputMixer, ActionOnClick::ShowVolumeInputMixer => Message::ShowVolumeInputMixer, ActionOnClick::ShowMediaPlayerWindow => Message::ShowMediaPlayerWindow, ActionOnClick::CustomAction(custom_action) => Message::CreateCustomModuleCommand((None, custom_action.to_vec(), "Media Player Custom Action".to_string(), true, false)) };
                let right_click_metadata_message: Message = match &app.ron_config.media_player_metadata.action_on_right_click_media_player_metadata { ActionOnClick::ToggleAltClockAndCycleClockTimezones => Message::ToggleAltClockAndCycleClockTimeZones, ActionOnClick::CycleClockTimezones => Message::CycleClockTimeZones, ActionOnClick::Nothing => Message::Nothing, ActionOnClick::DefaultAction => Message::ShowMediaPlayerWindow, ActionOnClick::ShowCalendar => Message::ShowCalendar, ActionOnClick::ShowNotificationHistory => Message::ShowNotificationHistory, ActionOnClick::ShowClipboardHistory => Message::ShowClipboardHistory, ActionOnClick::ShowVolumeOutputMixer => Message::ShowVolumeOutputMixer, ActionOnClick::ShowVolumeInputMixer => Message::ShowVolumeInputMixer, ActionOnClick::ShowMediaPlayerWindow => Message::ShowMediaPlayerWindow, ActionOnClick::CustomAction(custom_action) => Message::CreateCustomModuleCommand((None, custom_action.to_vec(), "Media Player Custom Action".to_string(), false, false)) };
                let colored_formated_metadata = convert_text_to_rich_text_ellipsized::<Message>(&text_to_send, &app.ron_config.general.ellipsis_text, app.ron_config.media_player_metadata.media_player_metadata_text_limit_len);
                let inner = create_button_container(app, app.ron_config.media_player_metadata.media_player_metadata_padding, (colored_formated_metadata, app.ron_config.media_player_metadata.media_player_metadata_text_size), (Message::IsHoveringMediaPlayerMetaData(true), Message::IsHoveringMediaPlayerMetaData(false)), left_click_metadata_message, right_click_metadata_message, ButtonStyles::from_fn(app, define_media_player_metadata_style));
             
                apply_separator
                (
                    match axis
                    {
                        Axis::Horizontal => row([inner]).align_y(Alignment::Center).into(),
                        Axis::Vertical   => column([inner]).align_x(Alignment::Center).into()
                    },
                    app.ron_config.media_player_metadata.media_player_metadata_side_separator,
                    app.ron_config.media_player_metadata.media_player_metadata_side_separator_color.to_iced_color(),
                    app.ron_config.media_player_metadata.media_player_metadata_side_separator_width,
                    app.ron_config.media_player_metadata.media_player_metadata_side_separator_height
                )
            },
             
             
            Modules::MediaPlayerButtons =>
            {
                if app.ron_config.media_player_metadata.dont_show_metadata_if_empty && app.modules_data.media_player_data.metadata.is_empty()
                {
                    continue;
                }
             
                let (previous_text, play_pause_text, next_text) = define_media_player_buttons_text(app);
                let button_data = define_button_data(previous_text, play_pause_text, next_text);
                let padding = app.ron_config.media_player_button.media_player_button_padding;
                let media_buttons: Vec<Element<Message>> = button_data.into_iter().map(|(label, message)| { create_media_button(app, padding, label, message) }).collect();
             
                let inner: Element<_> = match axis
                {
                    Axis::Horizontal => row(media_buttons).spacing(app.ron_config.media_player_button.media_player_button_spacing).align_y(Alignment::Center).into(),
                    Axis::Vertical   => column(media_buttons).spacing(app.ron_config.media_player_button.media_player_button_spacing).align_x(Alignment::Center).into()
                };
             
                apply_separator
                (
                    inner,
                    app.ron_config.media_player_button.media_player_buttons_side_separator,
                    app.ron_config.media_player_button.media_player_buttons_side_separator_color.to_iced_color(),
                    app.ron_config.media_player_button.media_player_buttons_side_separator_width,
                    app.ron_config.media_player_button.media_player_buttons_side_separator_height
                )
            },
             
             
            Modules::FocusedWindowHypr | Modules::FocusedWindowNiri | Modules::FocusedWindowSway | Modules::FocusedWindowCosmic =>
            {
                let text_to_send = &define_focused_window_text(app);
                if app.ron_config.focused_window.dont_show_focused_window_if_empty && text_to_send.is_empty() { continue; };
                let text_data =
                (
                    convert_text_to_rich_text_ellipsized
                    (
                        text_to_send,
                        &app.ron_config.general.ellipsis_text,
                        app.ron_config.focused_window.focused_window_text_limit_len
                    ),
                    app.ron_config.focused_window.focused_window_text_size
                );
                let left_click: Message  = match &app.ron_config.focused_window.action_on_left_click_focused_window  { ActionOnClick::ToggleAltClockAndCycleClockTimezones => Message::ToggleAltClockAndCycleClockTimeZones, ActionOnClick::CycleClockTimezones => Message::CycleClockTimeZones, ActionOnClick::Nothing => Message::Nothing, ActionOnClick::DefaultAction => Message::Nothing, ActionOnClick::ShowCalendar => Message::ShowCalendar, ActionOnClick::ShowNotificationHistory => Message::ShowNotificationHistory, ActionOnClick::ShowClipboardHistory => Message::ShowClipboardHistory, ActionOnClick::ShowVolumeOutputMixer => Message::ShowVolumeOutputMixer, ActionOnClick::ShowVolumeInputMixer => Message::ShowVolumeInputMixer, ActionOnClick::ShowMediaPlayerWindow => Message::ShowMediaPlayerWindow, ActionOnClick::CustomAction(a) => Message::CreateCustomModuleCommand((None, a.to_vec(), "FocusedWindow Custom Action".to_string(), true,  false)) };
                let right_click: Message = match &app.ron_config.focused_window.action_on_right_click_focused_window { ActionOnClick::ToggleAltClockAndCycleClockTimezones => Message::ToggleAltClockAndCycleClockTimeZones, ActionOnClick::CycleClockTimezones => Message::CycleClockTimeZones, ActionOnClick::Nothing => Message::Nothing, ActionOnClick::DefaultAction => Message::Nothing, ActionOnClick::ShowCalendar => Message::ShowCalendar, ActionOnClick::ShowNotificationHistory => Message::ShowNotificationHistory, ActionOnClick::ShowClipboardHistory => Message::ShowClipboardHistory, ActionOnClick::ShowVolumeOutputMixer => Message::ShowVolumeOutputMixer, ActionOnClick::ShowVolumeInputMixer => Message::ShowVolumeInputMixer, ActionOnClick::ShowMediaPlayerWindow => Message::ShowMediaPlayerWindow, ActionOnClick::CustomAction(a) => Message::CreateCustomModuleCommand((None, a.to_vec(), "FocusedWindow Custom Action".to_string(), false, false)) };
                let inner = create_button_container_without_hover_message(app, app.ron_config.focused_window.focused_window_padding, text_data, left_click, right_click, ButtonStyles::from_fn(app, define_focused_window_style));
             
                apply_separator
                (
                    inner,
                    app.ron_config.focused_window.focused_window_side_separator,
                    app.ron_config.focused_window.focused_window_side_separator_color.to_iced_color(),
                    app.ron_config.focused_window.focused_window_side_separator_width,
                    app.ron_config.focused_window.focused_window_side_separator_height
                )
            },


            Modules::Disk =>
            {
                let text_data = (convert_text_to_rich_text::<Message>(&app.modules_data.disk_text), app.ron_config.disk.disk_text_size);
                let left_click: Message  = match &app.ron_config.disk.action_on_left_click_disk  { ActionOnClick::ToggleAltClockAndCycleClockTimezones => Message::ToggleAltClockAndCycleClockTimeZones, ActionOnClick::CycleClockTimezones => Message::CycleClockTimeZones, ActionOnClick::Nothing => Message::Nothing, ActionOnClick::DefaultAction => Message::Nothing, ActionOnClick::ShowCalendar => Message::ShowCalendar, ActionOnClick::ShowNotificationHistory => Message::ShowNotificationHistory, ActionOnClick::ShowClipboardHistory => Message::ShowClipboardHistory, ActionOnClick::ShowVolumeOutputMixer => Message::ShowVolumeOutputMixer, ActionOnClick::ShowVolumeInputMixer => Message::ShowVolumeInputMixer, ActionOnClick::ShowMediaPlayerWindow => Message::ShowMediaPlayerWindow, ActionOnClick::CustomAction(a) => Message::CreateCustomModuleCommand((None, a.to_vec(), "Disk Custom Action".to_string(), true,  false)) };
                let right_click: Message = match &app.ron_config.disk.action_on_right_click_disk { ActionOnClick::ToggleAltClockAndCycleClockTimezones => Message::ToggleAltClockAndCycleClockTimeZones, ActionOnClick::CycleClockTimezones => Message::CycleClockTimeZones, ActionOnClick::Nothing => Message::Nothing, ActionOnClick::DefaultAction => Message::Nothing, ActionOnClick::ShowCalendar => Message::ShowCalendar, ActionOnClick::ShowNotificationHistory => Message::ShowNotificationHistory, ActionOnClick::ShowClipboardHistory => Message::ShowClipboardHistory, ActionOnClick::ShowVolumeOutputMixer => Message::ShowVolumeOutputMixer, ActionOnClick::ShowVolumeInputMixer => Message::ShowVolumeInputMixer, ActionOnClick::ShowMediaPlayerWindow => Message::ShowMediaPlayerWindow, ActionOnClick::CustomAction(a) => Message::CreateCustomModuleCommand((None, a.to_vec(), "Disk Custom Action".to_string(), false, false)) };
                let inner = create_button_container_without_hover_message(app, app.ron_config.disk.disk_padding, text_data, left_click, right_click, ButtonStyles::from_fn(app, define_disk_style));
             
                apply_separator
                (
                    inner,
                    app.ron_config.disk.disk_side_separator,
                    app.ron_config.disk.disk_side_separator_color.to_iced_color(),
                    app.ron_config.disk.disk_side_separator_width,
                    app.ron_config.disk.disk_side_separator_height
                )
            },


            Modules::PowerProfile =>
            {
                let rich = convert_text_to_rich_text::<Message>(&define_power_profile_rich_text(app));
                let left_click: Message  = match &app.ron_config.power_profile.action_on_left_click_power_profile  { ActionOnClick::DefaultAction => Message::CyclePowerProfile, ActionOnClick::Nothing => Message::Nothing, ActionOnClick::ToggleAltClockAndCycleClockTimezones => Message::ToggleAltClockAndCycleClockTimeZones, ActionOnClick::CycleClockTimezones => Message::CycleClockTimeZones, ActionOnClick::ShowCalendar => Message::ShowCalendar, ActionOnClick::ShowNotificationHistory => Message::ShowNotificationHistory, ActionOnClick::ShowClipboardHistory => Message::ShowClipboardHistory, ActionOnClick::ShowVolumeOutputMixer => Message::ShowVolumeOutputMixer, ActionOnClick::ShowVolumeInputMixer => Message::ShowVolumeInputMixer, ActionOnClick::ShowMediaPlayerWindow => Message::ShowMediaPlayerWindow, ActionOnClick::CustomAction(a) => Message::CreateCustomModuleCommand((None, a.to_vec(), "PowerProfile Custom Action".to_string(), true,  false)) };
                let right_click: Message = match &app.ron_config.power_profile.action_on_right_click_power_profile { ActionOnClick::DefaultAction => Message::CyclePowerProfile, ActionOnClick::Nothing => Message::Nothing, ActionOnClick::ToggleAltClockAndCycleClockTimezones => Message::ToggleAltClockAndCycleClockTimeZones, ActionOnClick::CycleClockTimezones => Message::CycleClockTimeZones, ActionOnClick::ShowCalendar => Message::ShowCalendar, ActionOnClick::ShowNotificationHistory => Message::ShowNotificationHistory, ActionOnClick::ShowClipboardHistory => Message::ShowClipboardHistory, ActionOnClick::ShowVolumeOutputMixer => Message::ShowVolumeOutputMixer, ActionOnClick::ShowVolumeInputMixer => Message::ShowVolumeInputMixer, ActionOnClick::ShowMediaPlayerWindow => Message::ShowMediaPlayerWindow, ActionOnClick::CustomAction(a) => Message::CreateCustomModuleCommand((None, a.to_vec(), "PowerProfile Custom Action".to_string(), false, false)) };
                let inner = create_button_container_without_hover_message(app, app.ron_config.power_profile.power_profile_padding, (rich, app.ron_config.power_profile.power_profile_text_size), left_click, right_click, ButtonStyles::from_fn(app, define_power_profile_style));

                apply_separator
                (
                    inner,
                    app.ron_config.power_profile.power_profile_side_separator,
                    app.ron_config.power_profile.power_profile_side_separator_color.to_iced_color(),
                    app.ron_config.power_profile.power_profile_side_separator_width,
                    app.ron_config.power_profile.power_profile_side_separator_height
                )
            },
             
             
            Modules::NotificationHistory =>
            {
                let cfg  = &app.ron_config.notification_history;
                let rich = convert_text_to_rich_text::<Message>(&define_notification_history_text(app));
                let left_click: Message = match &app.ron_config.notification_history.action_on_left_click_notification_history
                {
                    ActionOnClick::DefaultAction => Message::ShowNotificationHistory,
                    ActionOnClick::Nothing => Message::Nothing,
                    ActionOnClick::CycleClockTimezones => Message::CycleClockTimeZones,
                    ActionOnClick::ToggleAltClockAndCycleClockTimezones => Message::ToggleAltClockAndCycleClockTimeZones,
                    ActionOnClick::ShowCalendar => Message::ShowCalendar,
                    ActionOnClick::ShowVolumeOutputMixer => Message::ShowVolumeOutputMixer,
                    ActionOnClick::ShowVolumeInputMixer => Message::ShowVolumeInputMixer,
                    ActionOnClick::ShowMediaPlayerWindow => Message::ShowMediaPlayerWindow,
                    ActionOnClick::ShowNotificationHistory => Message::ShowNotificationHistory, ActionOnClick::ShowClipboardHistory => Message::ShowClipboardHistory,
                    ActionOnClick::CustomAction(a) => Message::CreateCustomModuleCommand((None, a.to_vec(), "Notification History Custom Action".to_string(), true, false))
                };
                let right_click: Message = match &app.ron_config.notification_history.action_on_right_click_notification_history
                {
                    ActionOnClick::DefaultAction => Message::MarkNotificationsRead,
                    ActionOnClick::Nothing => Message::Nothing,
                    ActionOnClick::CycleClockTimezones => Message::CycleClockTimeZones,
                    ActionOnClick::ToggleAltClockAndCycleClockTimezones => Message::ToggleAltClockAndCycleClockTimeZones,
                    ActionOnClick::ShowCalendar => Message::ShowCalendar,
                    ActionOnClick::ShowVolumeOutputMixer => Message::ShowVolumeOutputMixer,
                    ActionOnClick::ShowVolumeInputMixer => Message::ShowVolumeInputMixer,
                    ActionOnClick::ShowMediaPlayerWindow => Message::ShowMediaPlayerWindow,
                    ActionOnClick::ShowNotificationHistory => Message::ShowNotificationHistory, ActionOnClick::ShowClipboardHistory => Message::ShowClipboardHistory,
                    ActionOnClick::CustomAction(a) => Message::CreateCustomModuleCommand((None, a.to_vec(), "Notification History Custom Action".to_string(), false, false))
                };
                let inner = create_button_container_without_hover_message(app, cfg.notification_history_padding, (rich, cfg.notification_history_text_size), left_click, right_click, ButtonStyles::from_fn(app, define_notification_history_style));

                apply_separator
                (
                    inner,
                    cfg.notification_history_side_separator,
                    cfg.notification_history_side_separator_color.to_iced_color(),
                    cfg.notification_history_side_separator_width,
                    cfg.notification_history_side_separator_height
                )
            },


            Modules::ClipboardHistory =>
            {
                let cfg  = &app.ron_config.clipboard_history;
                let rich = convert_text_to_rich_text::<Message>(&define_clipboard_history_text(app));
                let left_click: Message = match &app.ron_config.clipboard_history.action_on_left_click_clipboard_history
                {
                    ActionOnClick::DefaultAction => Message::ShowClipboardHistory,
                    ActionOnClick::Nothing => Message::Nothing,
                    ActionOnClick::CycleClockTimezones => Message::CycleClockTimeZones,
                    ActionOnClick::ToggleAltClockAndCycleClockTimezones => Message::ToggleAltClockAndCycleClockTimeZones,
                    ActionOnClick::ShowCalendar => Message::ShowCalendar,
                    ActionOnClick::ShowVolumeOutputMixer => Message::ShowVolumeOutputMixer,
                    ActionOnClick::ShowVolumeInputMixer => Message::ShowVolumeInputMixer,
                    ActionOnClick::ShowMediaPlayerWindow => Message::ShowMediaPlayerWindow,
                    ActionOnClick::ShowNotificationHistory => Message::ShowNotificationHistory, ActionOnClick::ShowClipboardHistory => Message::ShowClipboardHistory,
                    ActionOnClick::CustomAction(a) => Message::CreateCustomModuleCommand((None, a.to_vec(), "Clipboard History Custom Action".to_string(), true, false))
                };
                let right_click: Message = match &app.ron_config.clipboard_history.action_on_right_click_clipboard_history
                {
                    ActionOnClick::DefaultAction => Message::Nothing,
                    ActionOnClick::Nothing => Message::Nothing,
                    ActionOnClick::CycleClockTimezones => Message::CycleClockTimeZones,
                    ActionOnClick::ToggleAltClockAndCycleClockTimezones => Message::ToggleAltClockAndCycleClockTimeZones,
                    ActionOnClick::ShowCalendar => Message::ShowCalendar,
                    ActionOnClick::ShowVolumeOutputMixer => Message::ShowVolumeOutputMixer,
                    ActionOnClick::ShowVolumeInputMixer => Message::ShowVolumeInputMixer,
                    ActionOnClick::ShowMediaPlayerWindow => Message::ShowMediaPlayerWindow,
                    ActionOnClick::ShowNotificationHistory => Message::ShowNotificationHistory, ActionOnClick::ShowClipboardHistory => Message::ShowClipboardHistory,
                    ActionOnClick::CustomAction(a) => Message::CreateCustomModuleCommand((None, a.to_vec(), "Clipboard History Custom Action".to_string(), false, false))
                };
                let inner = create_button_container_without_hover_message(app, cfg.clipboard_history_padding, (rich, cfg.clipboard_history_text_size), left_click, right_click, ButtonStyles::from_fn(app, define_clipboard_history_style));

                apply_separator
                (
                    inner,
                    cfg.clipboard_history_side_separator,
                    cfg.clipboard_history_side_separator_color.to_iced_color(),
                    cfg.clipboard_history_side_separator_width,
                    cfg.clipboard_history_side_separator_height
                )
            },


            Modules::Ram =>
            {
                let text_data = (convert_text_to_rich_text::<Message>(&app.modules_data.ram_text), app.ron_config.ram.ram_text_size);
                let left_click: Message  = match &app.ron_config.ram.action_on_left_click_ram  { ActionOnClick::ToggleAltClockAndCycleClockTimezones => Message::ToggleAltClockAndCycleClockTimeZones, ActionOnClick::CycleClockTimezones => Message::CycleClockTimeZones, ActionOnClick::Nothing => Message::Nothing, ActionOnClick::DefaultAction => Message::Nothing, ActionOnClick::ShowCalendar => Message::ShowCalendar, ActionOnClick::ShowNotificationHistory => Message::ShowNotificationHistory, ActionOnClick::ShowClipboardHistory => Message::ShowClipboardHistory, ActionOnClick::ShowVolumeOutputMixer => Message::ShowVolumeOutputMixer, ActionOnClick::ShowVolumeInputMixer => Message::ShowVolumeInputMixer, ActionOnClick::ShowMediaPlayerWindow => Message::ShowMediaPlayerWindow, ActionOnClick::CustomAction(a) => Message::CreateCustomModuleCommand((None, a.to_vec(), "Ram Custom Action".to_string(), true,  false)) };
                let right_click: Message = match &app.ron_config.ram.action_on_right_click_ram { ActionOnClick::ToggleAltClockAndCycleClockTimezones => Message::ToggleAltClockAndCycleClockTimeZones, ActionOnClick::CycleClockTimezones => Message::CycleClockTimeZones, ActionOnClick::Nothing => Message::Nothing, ActionOnClick::DefaultAction => Message::Nothing, ActionOnClick::ShowCalendar => Message::ShowCalendar, ActionOnClick::ShowNotificationHistory => Message::ShowNotificationHistory, ActionOnClick::ShowClipboardHistory => Message::ShowClipboardHistory, ActionOnClick::ShowVolumeOutputMixer => Message::ShowVolumeOutputMixer, ActionOnClick::ShowVolumeInputMixer => Message::ShowVolumeInputMixer, ActionOnClick::ShowMediaPlayerWindow => Message::ShowMediaPlayerWindow, ActionOnClick::CustomAction(a) => Message::CreateCustomModuleCommand((None, a.to_vec(), "Ram Custom Action".to_string(), false, false)) };
                let inner = create_button_container_without_hover_message(app, app.ron_config.ram.ram_padding, text_data, left_click, right_click, ButtonStyles::from_fn(app, define_ram_style));
             
                apply_separator
                (
                    inner,
                    app.ron_config.ram.ram_side_separator,
                    app.ron_config.ram.ram_side_separator_color.to_iced_color(),
                    app.ron_config.ram.ram_side_separator_width,
                    app.ron_config.ram.ram_side_separator_height
                )
            },
             
             
            Modules::Cpu =>
            {
                let text_to_send = app.modules_data.cpu_text.clone();
                let left_click_metadata_message: Message  = match &app.ron_config.cpu.action_on_left_click_cpu  { ActionOnClick::ToggleAltClockAndCycleClockTimezones => Message::ToggleAltClockAndCycleClockTimeZones, ActionOnClick::CycleClockTimezones => Message::CycleClockTimeZones, ActionOnClick::Nothing => Message::Nothing, ActionOnClick::DefaultAction => Message::Nothing, ActionOnClick::ShowCalendar => Message::ShowCalendar, ActionOnClick::ShowNotificationHistory => Message::ShowNotificationHistory, ActionOnClick::ShowClipboardHistory => Message::ShowClipboardHistory, ActionOnClick::ShowVolumeOutputMixer => Message::ShowVolumeOutputMixer, ActionOnClick::ShowVolumeInputMixer => Message::ShowVolumeInputMixer, ActionOnClick::ShowMediaPlayerWindow => Message::ShowMediaPlayerWindow, ActionOnClick::CustomAction(custom_action) => Message::CreateCustomModuleCommand((None, custom_action.to_vec(), "Cpu Custom Action".to_string(), true, false)) };
                let right_click_metadata_message: Message = match &app.ron_config.cpu.action_on_right_click_cpu { ActionOnClick::ToggleAltClockAndCycleClockTimezones => Message::ToggleAltClockAndCycleClockTimeZones, ActionOnClick::CycleClockTimezones => Message::CycleClockTimeZones, ActionOnClick::Nothing => Message::Nothing, ActionOnClick::DefaultAction => Message::Nothing, ActionOnClick::ShowCalendar => Message::ShowCalendar, ActionOnClick::ShowNotificationHistory => Message::ShowNotificationHistory, ActionOnClick::ShowClipboardHistory => Message::ShowClipboardHistory, ActionOnClick::ShowVolumeOutputMixer => Message::ShowVolumeOutputMixer, ActionOnClick::ShowVolumeInputMixer => Message::ShowVolumeInputMixer, ActionOnClick::ShowMediaPlayerWindow => Message::ShowMediaPlayerWindow, ActionOnClick::CustomAction(custom_action) => Message::CreateCustomModuleCommand((None, custom_action.to_vec(), "Cpu Custom Action".to_string(), false, false)) };
                let colored_formated_metadata = convert_text_to_rich_text::<Message>(&text_to_send);
                let inner = create_button_container_without_hover_message(app, app.ron_config.cpu.cpu_padding, (colored_formated_metadata, app.ron_config.cpu.cpu_text_size), left_click_metadata_message, right_click_metadata_message, ButtonStyles::from_fn(app, define_cpu_style));
             
                apply_separator
                (
                    match axis
                    {
                        Axis::Horizontal => row([inner]).align_y(Alignment::Center).into(),
                        Axis::Vertical   => column([inner]).align_x(Alignment::Center).into()
                    },
                    app.ron_config.cpu.cpu_side_separator,
                    app.ron_config.cpu.cpu_side_separator_color.to_iced_color(),
                    app.ron_config.cpu.cpu_side_separator_width,
                    app.ron_config.cpu.cpu_side_separator_height
                )
            },
             
             
            Modules::CpuTemp =>
            {
                let left_click_metadata_message: Message  = match &app.ron_config.cpu_temp.action_on_left_click_cpu_temp  { ActionOnClick::ToggleAltClockAndCycleClockTimezones => Message::ToggleAltClockAndCycleClockTimeZones, ActionOnClick::CycleClockTimezones => Message::CycleClockTimeZones, ActionOnClick::Nothing => Message::Nothing, ActionOnClick::DefaultAction => Message::Nothing, ActionOnClick::ShowCalendar => Message::ShowCalendar, ActionOnClick::ShowNotificationHistory => Message::ShowNotificationHistory, ActionOnClick::ShowClipboardHistory => Message::ShowClipboardHistory, ActionOnClick::ShowVolumeOutputMixer => Message::ShowVolumeOutputMixer, ActionOnClick::ShowVolumeInputMixer => Message::ShowVolumeInputMixer, ActionOnClick::ShowMediaPlayerWindow => Message::ShowMediaPlayerWindow, ActionOnClick::CustomAction(custom_action) => Message::CreateCustomModuleCommand((None, custom_action.to_vec(), "Cpu Temp Custom Action".to_string(), true, false)) };
                let right_click_metadata_message: Message = match &app.ron_config.cpu_temp.action_on_right_click_cpu_temp { ActionOnClick::ToggleAltClockAndCycleClockTimezones => Message::ToggleAltClockAndCycleClockTimeZones, ActionOnClick::CycleClockTimezones => Message::CycleClockTimeZones, ActionOnClick::Nothing => Message::Nothing, ActionOnClick::DefaultAction => Message::Nothing, ActionOnClick::ShowCalendar => Message::ShowCalendar, ActionOnClick::ShowNotificationHistory => Message::ShowNotificationHistory, ActionOnClick::ShowClipboardHistory => Message::ShowClipboardHistory, ActionOnClick::ShowVolumeOutputMixer => Message::ShowVolumeOutputMixer, ActionOnClick::ShowVolumeInputMixer => Message::ShowVolumeInputMixer, ActionOnClick::ShowMediaPlayerWindow => Message::ShowMediaPlayerWindow, ActionOnClick::CustomAction(custom_action) => Message::CreateCustomModuleCommand((None, custom_action.to_vec(), "Cpu Temp Custom Action".to_string(), false, false)) };
                let text_to_send = app.modules_data.cpu_temp_text.clone();
                let colored_cpu_temp = convert_text_to_rich_text::<Message>(&text_to_send);
                let inner = create_button_container_without_hover_message(app, app.ron_config.cpu_temp.cpu_temp_padding, (colored_cpu_temp, app.ron_config.cpu_temp.cpu_temp_text_size), left_click_metadata_message, right_click_metadata_message, ButtonStyles::from_fn(app, define_cpu_temp_style));
             
                apply_separator
                (
                    match axis
                    {
                        Axis::Horizontal => row([inner]).align_y(Alignment::Center).into(),
                        Axis::Vertical   => column([inner]).align_x(Alignment::Center).into()
                    },
                    app.ron_config.cpu_temp.cpu_temp_side_separator,
                    app.ron_config.cpu_temp.cpu_temp_side_separator_color.to_iced_color(),
                    app.ron_config.cpu_temp.cpu_temp_side_separator_width,
                    app.ron_config.cpu_temp.cpu_temp_side_separator_height
                )
            },
             
             
            Modules::Battery =>
            {
                let left_click_metadata_message: Message  = match &app.ron_config.battery.action_on_left_click_battery  { ActionOnClick::ToggleAltClockAndCycleClockTimezones => Message::ToggleAltClockAndCycleClockTimeZones, ActionOnClick::CycleClockTimezones => Message::CycleClockTimeZones, ActionOnClick::Nothing => Message::Nothing, ActionOnClick::DefaultAction => Message::ToggleAltBattery, ActionOnClick::ShowCalendar => Message::ShowCalendar, ActionOnClick::ShowNotificationHistory => Message::ShowNotificationHistory, ActionOnClick::ShowClipboardHistory => Message::ShowClipboardHistory, ActionOnClick::ShowVolumeOutputMixer => Message::ShowVolumeOutputMixer, ActionOnClick::ShowVolumeInputMixer => Message::ShowVolumeInputMixer, ActionOnClick::ShowMediaPlayerWindow => Message::ShowMediaPlayerWindow, ActionOnClick::CustomAction(custom_action) => Message::CreateCustomModuleCommand((None, custom_action.to_vec(), "Battery Custom Action".to_string(), true, false)) };
                let right_click_metadata_message: Message = match &app.ron_config.battery.action_on_right_click_battery { ActionOnClick::ToggleAltClockAndCycleClockTimezones => Message::ToggleAltClockAndCycleClockTimeZones, ActionOnClick::CycleClockTimezones => Message::CycleClockTimeZones, ActionOnClick::Nothing => Message::Nothing, ActionOnClick::DefaultAction => Message::Nothing, ActionOnClick::ShowCalendar => Message::ShowCalendar, ActionOnClick::ShowNotificationHistory => Message::ShowNotificationHistory, ActionOnClick::ShowClipboardHistory => Message::ShowClipboardHistory, ActionOnClick::ShowVolumeOutputMixer => Message::ShowVolumeOutputMixer, ActionOnClick::ShowVolumeInputMixer => Message::ShowVolumeInputMixer, ActionOnClick::ShowMediaPlayerWindow => Message::ShowMediaPlayerWindow, ActionOnClick::CustomAction(custom_action) => Message::CreateCustomModuleCommand((None, custom_action.to_vec(), "Battery Custom Action".to_string(), false, false)) };
                let data = &app.modules_data.battery_data;
                // No battery (and no placeholder text configured): draw nothing.
                let Some(current) = &data.current else { continue };
                let text_to_send = if data.show_alt { &current.alt_text } else { &current.text };
                let colored_battery = convert_text_to_rich_text::<Message>(text_to_send);
                let inner = create_button_container_without_hover_message(app, app.ron_config.battery.battery_padding, (colored_battery, app.ron_config.battery.battery_text_size), left_click_metadata_message, right_click_metadata_message, ButtonStyles::from_fn(app, define_battery_style));
             
                apply_separator
                (
                    match axis
                    {
                        Axis::Horizontal => row([inner]).align_y(Alignment::Center).into(),
                        Axis::Vertical   => column([inner]).align_x(Alignment::Center).into()
                    },
                    app.ron_config.battery.battery_side_separator,
                    app.ron_config.battery.battery_side_separator_color.to_iced_color(),
                    app.ron_config.battery.battery_side_separator_width,
                    app.ron_config.battery.battery_side_separator_height
                )
            },
             
             
            Modules::Network =>
            {
                let left_click_message: Message  = match &app.ron_config.network.action_on_left_click_network  { ActionOnClick::Nothing => Message::Nothing, ActionOnClick::DefaultAction => Message::ToggleAltNetwork, ActionOnClick::CycleClockTimezones => Message::CycleClockTimeZones, ActionOnClick::ToggleAltClockAndCycleClockTimezones => Message::ToggleAltClockAndCycleClockTimeZones, ActionOnClick::ShowCalendar => Message::ShowCalendar, ActionOnClick::ShowNotificationHistory => Message::ShowNotificationHistory, ActionOnClick::ShowClipboardHistory => Message::ShowClipboardHistory, ActionOnClick::ShowVolumeOutputMixer => Message::ShowVolumeOutputMixer, ActionOnClick::ShowVolumeInputMixer => Message::ShowVolumeInputMixer, ActionOnClick::ShowMediaPlayerWindow => Message::ShowMediaPlayerWindow, ActionOnClick::CustomAction(custom_action) => Message::CreateCustomModuleCommand((None, custom_action.to_vec(), "Network Custom Action".to_string(), true, false)) };
                let right_click_message: Message = match &app.ron_config.network.action_on_right_click_network { ActionOnClick::Nothing => Message::Nothing, ActionOnClick::DefaultAction => Message::Nothing, ActionOnClick::CycleClockTimezones => Message::CycleClockTimeZones, ActionOnClick::ToggleAltClockAndCycleClockTimezones => Message::ToggleAltClockAndCycleClockTimeZones, ActionOnClick::ShowCalendar => Message::ShowCalendar, ActionOnClick::ShowNotificationHistory => Message::ShowNotificationHistory, ActionOnClick::ShowClipboardHistory => Message::ShowClipboardHistory, ActionOnClick::ShowVolumeOutputMixer => Message::ShowVolumeOutputMixer, ActionOnClick::ShowVolumeInputMixer => Message::ShowVolumeInputMixer, ActionOnClick::ShowMediaPlayerWindow => Message::ShowMediaPlayerWindow, ActionOnClick::CustomAction(custom_action) => Message::CreateCustomModuleCommand((None, custom_action.to_vec(), "Network Custom Action".to_string(), false, false)) };
             
                let (text_size, padding, side_separator, side_separator_color, side_separator_width, side_separator_height) = if app.modules_data.network_data.is_showing_alt_network_module
                {
                    let _sep_color_alt_network_side_separator_color = app.ron_config.alt_network.alt_network_side_separator_color.to_iced_color();
                    (app.ron_config.alt_network.alt_network_text_size, app.ron_config.alt_network.alt_network_padding, app.ron_config.alt_network.alt_network_side_separator, _sep_color_alt_network_side_separator_color, app.ron_config.alt_network.alt_network_side_separator_width, app.ron_config.alt_network.alt_network_side_separator_height)
                }
                else
                {
                    let _sep_color_network_side_separator_color = app.ron_config.network.network_side_separator_color.to_iced_color();
                    (app.ron_config.network.network_text_size, app.ron_config.network.network_padding, app.ron_config.network.network_side_separator, _sep_color_network_side_separator_color, app.ron_config.network.network_side_separator_width, app.ron_config.network.network_side_separator_height)
                };
             
                let text_to_send = define_network_text(app);
                let colored_network_string = convert_text_to_rich_text::<Message>(&text_to_send);
                let inner = create_button_container_without_hover_message(app, padding, (colored_network_string, text_size), left_click_message, right_click_message, ButtonStyles::from_fn(app, define_network_style));
             
                apply_separator
                (
                    match axis
                    {
                        Axis::Horizontal => row([inner]).align_y(Alignment::Center).into(),
                        Axis::Vertical   => column([inner]).align_x(Alignment::Center).into()
                    },
                    side_separator,
                    side_separator_color,
                    side_separator_width,
                    side_separator_height
                )
            },
             
             
            Modules::VolumeOutput =>
            {
                let left_click_message: Message  = match &app.ron_config.volume_output.action_on_left_click_volume_output  { ActionOnClick::Nothing => Message::Nothing, ActionOnClick::DefaultAction => Message::MuteAudioPressedOutput, ActionOnClick::CycleClockTimezones => Message::CycleClockTimeZones, ActionOnClick::ToggleAltClockAndCycleClockTimezones => Message::ToggleAltClockAndCycleClockTimeZones, ActionOnClick::ShowCalendar => Message::ShowCalendar, ActionOnClick::ShowNotificationHistory => Message::ShowNotificationHistory, ActionOnClick::ShowClipboardHistory => Message::ShowClipboardHistory, ActionOnClick::ShowVolumeOutputMixer => Message::ShowVolumeOutputMixer, ActionOnClick::ShowVolumeInputMixer => Message::ShowVolumeInputMixer, ActionOnClick::ShowMediaPlayerWindow => Message::ShowMediaPlayerWindow, ActionOnClick::CustomAction(custom_action) => Message::CreateCustomModuleCommand((None, custom_action.to_vec(), "Volume Output Custom Action".to_string(), true, false)) };
                let right_click_message: Message = match &app.ron_config.volume_output.action_on_right_click_volume_output { ActionOnClick::Nothing => Message::Nothing, ActionOnClick::DefaultAction => Message::Nothing, ActionOnClick::CycleClockTimezones => Message::CycleClockTimeZones, ActionOnClick::ToggleAltClockAndCycleClockTimezones => Message::ToggleAltClockAndCycleClockTimeZones, ActionOnClick::ShowCalendar => Message::ShowCalendar, ActionOnClick::ShowNotificationHistory => Message::ShowNotificationHistory, ActionOnClick::ShowClipboardHistory => Message::ShowClipboardHistory, ActionOnClick::ShowVolumeOutputMixer => Message::ShowVolumeOutputMixer, ActionOnClick::ShowVolumeInputMixer => Message::ShowVolumeInputMixer, ActionOnClick::ShowMediaPlayerWindow => Message::ShowMediaPlayerWindow, ActionOnClick::CustomAction(custom_action) => Message::CreateCustomModuleCommand((None, custom_action.to_vec(), "Volume Output Custom Action".to_string(), false, false)) };
             
                let (text_orientation, text_size, padding, side_separator, side_separator_color, side_separator_width, side_separator_height) = if app.modules_data.volume_data.volume_output_is_muted
                {
                    let _sep_color_muted_volume_output_side_separator_color = app.ron_config.muted_volume_output.muted_volume_output_side_separator_color.to_iced_color();
                    (
                        &app.ron_config.muted_volume_output.muted_volume_output_text_orientation, &app.ron_config.muted_volume_output.muted_volume_output_text_size, app.ron_config.muted_volume_output.muted_volume_output_padding,
                        &app.ron_config.muted_volume_output.muted_volume_output_side_separator, _sep_color_muted_volume_output_side_separator_color, &app.ron_config.muted_volume_output.muted_volume_output_side_separator_width, &app.ron_config.muted_volume_output.muted_volume_output_side_separator_height
                    )
                }
                else
                {
                    let _sep_color_volume_output_side_separator_color = app.ron_config.volume_output.volume_output_side_separator_color.to_iced_color();
                    (
                        &app.ron_config.volume_output.volume_output_text_orientation, &app.ron_config.volume_output.volume_output_text_size, app.ron_config.volume_output.volume_output_padding,
                        &app.ron_config.volume_output.volume_output_side_separator, _sep_color_volume_output_side_separator_color, &app.ron_config.volume_output.volume_output_side_separator_width, &app.ron_config.volume_output.volume_output_side_separator_height
                    )
                };
             
                let text_to_send = define_volume_text(&app.modules_data.volume_data.output_volume_level, text_orientation);
                let colored_volume_output_string = convert_text_to_rich_text::<Message>(&text_to_send);
                let inner = create_button_container(app, padding, (colored_volume_output_string, *text_size), (Message::IsHoveringVolumeOutput(true), Message::IsHoveringVolumeOutput(false)), left_click_message, right_click_message, ButtonStyles::from_fn(app, define_volume_output_style));
             
                apply_separator
                (
                    match axis
                    {
                        Axis::Horizontal => row([inner]).align_y(Alignment::Center).into(),
                        Axis::Vertical   => column([inner]).align_x(Alignment::Center).into()
                    },
                    *side_separator,
                    side_separator_color,
                    *side_separator_width,
                    *side_separator_height
                )
            },
             
             
            Modules::VolumeInput =>
            {
                let left_click_message: Message  = match &app.ron_config.volume_input.action_on_left_click_volume_input  { ActionOnClick::Nothing => Message::Nothing, ActionOnClick::DefaultAction => Message::MuteAudioPressedInput, ActionOnClick::CycleClockTimezones => Message::CycleClockTimeZones, ActionOnClick::ToggleAltClockAndCycleClockTimezones => Message::ToggleAltClockAndCycleClockTimeZones, ActionOnClick::ShowCalendar => Message::ShowCalendar, ActionOnClick::ShowNotificationHistory => Message::ShowNotificationHistory, ActionOnClick::ShowClipboardHistory => Message::ShowClipboardHistory, ActionOnClick::ShowVolumeOutputMixer => Message::ShowVolumeOutputMixer, ActionOnClick::ShowVolumeInputMixer => Message::ShowVolumeInputMixer, ActionOnClick::ShowMediaPlayerWindow => Message::ShowMediaPlayerWindow, ActionOnClick::CustomAction(custom_action) => Message::CreateCustomModuleCommand((None, custom_action.to_vec(), "Volume Input Custom Action".to_string(), true, false)) };
                let right_click_message: Message = match &app.ron_config.volume_input.action_on_right_click_volume_input { ActionOnClick::Nothing => Message::Nothing, ActionOnClick::DefaultAction => Message::Nothing, ActionOnClick::CycleClockTimezones => Message::CycleClockTimeZones, ActionOnClick::ToggleAltClockAndCycleClockTimezones => Message::ToggleAltClockAndCycleClockTimeZones, ActionOnClick::ShowCalendar => Message::ShowCalendar, ActionOnClick::ShowNotificationHistory => Message::ShowNotificationHistory, ActionOnClick::ShowClipboardHistory => Message::ShowClipboardHistory, ActionOnClick::ShowVolumeOutputMixer => Message::ShowVolumeOutputMixer, ActionOnClick::ShowVolumeInputMixer => Message::ShowVolumeInputMixer, ActionOnClick::ShowMediaPlayerWindow => Message::ShowMediaPlayerWindow, ActionOnClick::CustomAction(custom_action) => Message::CreateCustomModuleCommand((None, custom_action.to_vec(), "Volume Input Custom Action".to_string(), false, false)) };
             
                let (text_orientation, text_size, padding, side_separator, side_separator_color, side_separator_width, side_separator_height) = if app.modules_data.volume_data.volume_input_is_muted
                {
                    let _sep_color_muted_volume_input_side_separator_color = app.ron_config.muted_volume_input.muted_volume_input_side_separator_color.to_iced_color();
                    (
                        &app.ron_config.muted_volume_input.muted_volume_input_text_orientation, &app.ron_config.muted_volume_input.muted_volume_input_text_size, app.ron_config.muted_volume_input.muted_volume_input_padding,
                        &app.ron_config.muted_volume_input.muted_volume_input_side_separator, _sep_color_muted_volume_input_side_separator_color, &app.ron_config.muted_volume_input.muted_volume_input_side_separator_width, &app.ron_config.muted_volume_input.muted_volume_input_side_separator_height
                    )
                }
                else
                {
                    let _sep_color_volume_input_side_separator_color = app.ron_config.volume_input.volume_input_side_separator_color.to_iced_color();
                    (
                        &app.ron_config.volume_input.volume_input_text_orientation, &app.ron_config.volume_input.volume_input_text_size, app.ron_config.volume_input.volume_input_padding,
                        &app.ron_config.volume_input.volume_input_side_separator, _sep_color_volume_input_side_separator_color, &app.ron_config.volume_input.volume_input_side_separator_width, &app.ron_config.volume_input.volume_input_side_separator_height
                    )
                };
             
                let text_to_send = define_volume_text(&app.modules_data.volume_data.input_volume_level, text_orientation);
                let colored_volume_input_string = convert_text_to_rich_text::<Message>(&text_to_send);
                let inner = create_button_container(app, padding, (colored_volume_input_string, *text_size), (Message::IsHoveringVolumeInput(true), Message::IsHoveringVolumeInput(false)), left_click_message, right_click_message, ButtonStyles::from_fn(app, define_volume_input_style));
             
                apply_separator
                (
                    match axis
                    {
                        Axis::Horizontal => row([inner]).align_y(Alignment::Center).into(),
                        Axis::Vertical   => column([inner]).align_x(Alignment::Center).into()
                    },
                    *side_separator,
                    side_separator_color,
                    *side_separator_width,
                    *side_separator_height
                )
            },


            Modules::Clock => 
            {
                let left_click_message: Message = match &app.ron_config.clock.action_on_left_click_clock
                {
                    ActionOnClick::Nothing => Message::Nothing,
                    ActionOnClick::DefaultAction => Message::ToggleAltClock,
                    ActionOnClick::CycleClockTimezones => Message::CycleClockTimeZones,
                    ActionOnClick::ToggleAltClockAndCycleClockTimezones => Message::ToggleAltClockAndCycleClockTimeZones,
                    ActionOnClick::ShowCalendar => Message::ShowCalendar, ActionOnClick::ShowNotificationHistory => Message::ShowNotificationHistory, ActionOnClick::ShowClipboardHistory => Message::ShowClipboardHistory,
                    ActionOnClick::ShowVolumeOutputMixer => Message::ShowVolumeOutputMixer,
                    ActionOnClick::ShowVolumeInputMixer  => Message::ShowVolumeInputMixer,
                    ActionOnClick::ShowMediaPlayerWindow => Message::ShowMediaPlayerWindow,
                    ActionOnClick::CustomAction(custom_action) => Message::CreateCustomModuleCommand((None, custom_action.to_vec(), "Clock Custom Action".to_string(), true, false))
                };
                let right_click_message: Message = match &app.ron_config.clock.action_on_right_click_clock
                {
                    ActionOnClick::Nothing => Message::Nothing,
                    ActionOnClick::DefaultAction => Message::ToggleAltClock,
                    ActionOnClick::CycleClockTimezones => Message::CycleClockTimeZones,
                    ActionOnClick::ToggleAltClockAndCycleClockTimezones => Message::ToggleAltClockAndCycleClockTimeZones,
                    ActionOnClick::ShowCalendar => Message::ShowCalendar, ActionOnClick::ShowNotificationHistory => Message::ShowNotificationHistory, ActionOnClick::ShowClipboardHistory => Message::ShowClipboardHistory,
                    ActionOnClick::ShowVolumeOutputMixer => Message::ShowVolumeOutputMixer,
                    ActionOnClick::ShowVolumeInputMixer  => Message::ShowVolumeInputMixer,
                    ActionOnClick::ShowMediaPlayerWindow => Message::ShowMediaPlayerWindow,
                    ActionOnClick::CustomAction(custom_action) => Message::CreateCustomModuleCommand((None, custom_action.to_vec(), "Clock Custom Action".to_string(), false, false))
                };

                let (text_orientation, text_size, padding, separator_flags, separator_color, separator_width, separator_height) = if app.modules_data.clock_data.is_showing_alt_clock
                {
                    let _sep_color_alt_clock_side_separator_color = app.ron_config.clock.alt_clock_side_separator_color.to_iced_color();
                    (
                        &app.ron_config.clock.alt_clock_text_orientation, 
                        app.ron_config.clock.alt_clock_text_size, 
                        app.ron_config.clock.alt_clock_padding, 

                        app.ron_config.clock.alt_clock_side_separator,
                        _sep_color_alt_clock_side_separator_color,
                        app.ron_config.clock.alt_clock_side_separator_width,
                        app.ron_config.clock.alt_clock_side_separator_height
                    )
                }
                else
                {
                    let _sep_color_clock_side_separator_color = app.ron_config.clock.clock_side_separator_color.to_iced_color();
                    (
                        &app.ron_config.clock.clock_text_orientation, 
                        app.ron_config.clock.clock_text_size, 
                        app.ron_config.clock.clock_padding, 

                        app.ron_config.clock.clock_side_separator,
                        _sep_color_clock_side_separator_color,
                        app.ron_config.clock.clock_side_separator_width,
                        app.ron_config.clock.clock_side_separator_height
                    )
                };
                let text_string = orient_text(&app.modules_data.clock_data.current_time, text_orientation);
                let colored_clock_string = convert_text_to_rich_text::<Message>(&text_string);
                let inner = create_button_container_without_hover_message(app, padding, (colored_clock_string, text_size), left_click_message, right_click_message, ButtonStyles::from_fn(app, define_clock_style));

                apply_separator
                (
                    match axis
                    {
                        Axis::Horizontal => row([inner]).align_y(Alignment::Center).into(),
                        Axis::Vertical   => column([inner]).align_x(Alignment::Center).into()
                    },
                    separator_flags,
                    separator_color,
                    separator_width,
                    separator_height
                )
            }


            Modules::Image(borrowed_index) => 
            {
                let index = *borrowed_index;
                if index >= app.ron_config.image.images.len() { continue; }
                let received_image = &app.ron_config.image.images[index];
                let element: Element<'_, Message> = match &app.modules_data.image_data.preloaded_images_handle[index]
                {
                    Some((PreloadedImage::Static(handle), _)) => image(handle).content_fit(received_image.content_fit.into()).width(received_image.width).height(received_image.height).into(),
                    Some((PreloadedImage::Gif(frames), _)) => gif(frames.as_ref()).width(received_image.width).height(received_image.height).into(),
                    None => text("Warning!!!: Parsed Image Doesn't Exists!!!").height(Length::Fill).width(Length::Fill).size(15).center().into()
                };

                let image_container = container
                (
                        button
                        (
                            mouse_area
                            (
                                element
                            )
                            .on_right_press(Message::CreateCustomModuleCommand((Some(index), received_image.command_to_exec_on_right_click.clone(), "Image Command".to_string(), false, false)))
                        )
                        .width(Length::Shrink)
                        .height(Length::Shrink)
                        .padding(received_image.padding)
                        .on_press(Message::CreateCustomModuleCommand((Some(index), received_image.command_to_exec_on_left_click.clone(), "Image Command".to_string(), true, false)))
                        .style({
                            let s_active  = define_image_style(received_image, button::Status::Active);
                            let s_hovered = define_image_style(received_image, button::Status::Hovered);
                            let s_pressed = define_image_style(received_image, button::Status::Pressed);
                            move |_: &Theme, status: button::Status| match status {
                                button::Status::Hovered => s_hovered,
                                button::Status::Pressed => s_pressed,
                                _                       => s_active,
                            }
                        })  
                ).width(Length::Shrink).height(Length::Shrink).align_y(Alignment::Center);
                
                apply_separator
                (
                    match axis 
                    {
                        Axis::Horizontal => row![image_container].align_y(Alignment::Center).into(),
                        Axis::Vertical => column![image_container].align_x(Alignment::Center).into()
                    },
                    received_image.side_separator,
                    received_image.separator_color.to_iced_color(), 
                    received_image.separator_width,
                    received_image.separator_height
                )
            }



            Modules::CustomModule(borrowed_index) => 
            {
                let index = *borrowed_index;
                if index >= app.ron_config.custom_module.custom_modules.len() { continue; }
                let custom_module = &app.ron_config.custom_module.custom_modules[index];
                let text_to_render = define_custom_module_text(index, custom_module, app);
                if custom_module.dont_show_if_any_output_is_empty && text_to_render.is_empty()
                {
                    continue
                };
                let text_to_send = orient_text(&text_to_render, &custom_module.text_orientation);
                let colored_custom_module_string = convert_text_to_rich_text::<Message>(&text_to_send);

                let element = container
                (
                        button
                        (
                            mouse_area
                            (
                                colored_custom_module_string
                                .align_y(Alignment::Center)
                                .wrapping(iced::widget::text::Wrapping::Word)
                                .font(app.default_font)
                                .size(custom_module.text_size)
                                .center()
                            )
                            .on_right_press(Message::CreateCustomModuleCommand((Some(index), custom_module.command_to_exec_on_right_click.clone(), custom_module.name.clone(), false, custom_module.use_output_as_text || custom_module.use_continous_output_as_text)))
                        )
                        .on_press(Message::CreateCustomModuleCommand((Some(index), custom_module.command_to_exec_on_left_click.clone(), custom_module.name.clone(), true, custom_module.use_output_as_text || custom_module.use_continous_output_as_text)))
                        .style({
                            let s_active  = define_custom_module_style(custom_module, button::Status::Active);
                            let s_hovered = define_custom_module_style(custom_module, button::Status::Hovered);
                            let s_pressed = define_custom_module_style(custom_module, button::Status::Pressed);
                            move |_: &Theme, status: button::Status| match status {
                                button::Status::Hovered => s_hovered,
                                button::Status::Pressed => s_pressed,
                                _                       => s_active,
                            }
                        })  
                ).padding(custom_module.padding).align_y(Alignment::Center);
                
                apply_separator
                (
                    match axis 
                    {
                        Axis::Horizontal => row![element].align_y(Alignment::Center).into(),
                        Axis::Vertical => column![element].align_x(Alignment::Center).into()
                    },
                    custom_module.side_separator,
                    custom_module.separator_color.to_iced_color(), 
                    custom_module.separator_width,
                    custom_module.separator_height
                )
            }



            Modules::Group(borrowed_index) =>
            {
                let index = *borrowed_index;
                if index >= app.ron_config.group_of_modules.groups.len() { continue; }
                let group = &app.ron_config.group_of_modules.groups[index];
                let inner_elements = build_modules_with_spacing(&group.modules, app, axis, group.spacing_inside);

                let group_style = group_container_style(group);
                let group_element: Element<_> = container(inner_elements)
                    .padding(group.padding)
                    .align_y(Alignment::Center)
                    .style(group_style)
                    .into();

                match axis
                {
                    Axis::Horizontal => row![group_element].align_y(Alignment::Center).into(),
                    Axis::Vertical   => column![group_element].align_x(Alignment::Center).into()
                }
            }
        };
        children.push(element);
    }

    match axis 
    {
        Axis::Horizontal => row(children).align_y(Alignment::Center).spacing(spacing).into(),
        Axis::Vertical => column(children).align_x(Alignment::Center).spacing(spacing).into()
    }
}



fn axis_layout<'a>(padding: u32, axis: Axis, start: Element<'a, Message>, center: Element<'a, Message>, end: Element<'a, Message>) -> Element<'a, Message> 
{
    match axis 
    {
        Axis::Horizontal => 
        {
            row!
            [
                Space::new().width(padding),
                container(start).width(Length::Fill).height(Length::Fill).align_x(iced::alignment::Horizontal::Left).align_y(iced::alignment::Vertical::Center),
                container(center).width(Length::Shrink).height(Length::Fill).align_x(iced::alignment::Horizontal::Center).align_y(iced::alignment::Vertical::Center),
                container(end).width(Length::Fill).height(Length::Fill).align_x(iced::alignment::Horizontal::Right).align_y(iced::alignment::Vertical::Center),
                Space::new().width(padding),
            ].width(Length::Fill).height(Length::Fill).into()
        }

        Axis::Vertical => 
        {
            column!
            [
                Space::new().height(padding),
                container(start).height(Length::Fill).align_x(iced::alignment::Horizontal::Center).align_y(iced::alignment::Vertical::Top),
                container(center).height(Length::Shrink).align_x(iced::alignment::Horizontal::Center).align_y(iced::alignment::Vertical::Center),
                container(end).height(Length::Fill).align_x(iced::alignment::Horizontal::Center).align_y(iced::alignment::Vertical::Bottom),
                Space::new().height(padding),
            ].width(Length::Fill).height(Length::Fill).align_x(iced::alignment::Horizontal::Center).into()
        }
    }
}
