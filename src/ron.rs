// ============ IMPORTS ============
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, fs, path::PathBuf};





// ============ CRATES ============
use crate::helpers::
{
    string::find_field_colon,
    config_links::resolve_links,
    color::{ColorType, Gradient},
    ron_general::apply_general_settings,
    style::{SideOption, TextOrientation}
};
use crate::modules::
{
    clock::ClockConfig,
    cpu::CpuConfig,
    cpu_temp::CpuTempConfig,
    battery::BatteryConfig,
    ram::RamConfig,
    disk::DiskConfig,
    focused_window::FocusedWindowConfig,
    tray::TrayConfig,
    power_profile::PowerProfileConfig,
    notification_history::NotificationHistoryConfig,
    clipboard_history::ClipboardHistoryConfig,
    network::{NetworkConfig, AltNetworkConfig},
    volume::{VolumeOutputConfig, MutedVolumeOutputConfig, VolumeInputConfig, MutedVolumeInputConfig},
    media_player::{MediaPlayerMetadataConfig, MediaPlayerButtonConfig},
    workspaces::WorkspaceConfig,
    image::ImageConfig,
    custom_modules::CustomModuleConfig,
    data::Modules,
    group_of_modules::GroupOfModulesGroupsConfig
};
use crate::windows::
{
    context_menu::ContextMenuConfig,
    calendar::CalendarWindowConfig,
    volume_mixer::VolumeMixerConfig,
    media_player_window::MediaPlayerWindowConfig,
    notification_history_window::NotificationHistoryWindowConfig,
    clipboard_history_window::ClipboardHistoryWindowConfig,
};





// ============ TYPE ============
type RonReturn = (BarConfig, Option<(String, u32)>, HashSet<Modules>, (bool, String));





// ============ STRUCTS/ENUM'S ============
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub enum BarPosition
{
    Up,
    Down,
    Left, 
    Right
}


#[derive(Default, Clone, Debug, PartialEq, Deserialize, Serialize)]
pub enum ActionOnClick 
{
    #[default] Nothing,
    DefaultAction,
    CustomAction(Vec<String>),
    CycleClockTimezones,
    ToggleAltClockAndCycleClockTimezones,
    ShowCalendar,
    ShowVolumeOutputMixer,
    ShowVolumeInputMixer,
    ShowMediaPlayerWindow,
    ShowNotificationHistory,
    ShowClipboardHistory,
}





// ============ GENERAL CONFIG ============
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct GeneralConfig
{
    pub display:                          Option<String>,
    pub bar_position:                     BarPosition,
    pub floating_space:                   i32,
    pub increased_exclusive_bar_zone:     i32,
    pub bar_check_reload_interval_ms:     Option<u64>,
    pub bar_side_spaces_size:             u32,
    pub bar_size:                         [u32; 2],
    pub bar_border_radius:                [f32; 4],
    pub bar_border_size:                  f32,
    pub bar_border_color:                 ColorType,
    pub bar_background_color:             ColorType,
    pub font_family:                      String,
    pub font_style:                       String,
    pub spacing_between_all_modules:      u32,
    pub ellipsis_text:                    String,
    pub force_static_position_context_menu: Option<(i32, i32)>,
    pub left_modules:                     Vec<Modules>,
    pub center_modules:                   Vec<Modules>,
    pub right_modules:                    Vec<Modules>,
    pub apply_general_to_custom_modules:  bool
}

impl Default for GeneralConfig
{
    fn default() -> Self
    {
        Self
        {
            bar_position:                       BarPosition::Up,
            bar_check_reload_interval_ms:       Some(500),
            bar_size:                           [0, 40],
            bar_border_radius:                  [0., 0., 0., 0.],
            bar_border_size:                    1.0,
            bar_border_color:                   ColorType::RGB([26, 26, 26]),
            bar_background_color:               ColorType::RGB([36, 36, 36]),
            font_family:                        "JetBrains".into(),
            font_style:                         "Bold".into(),
            center_modules:                     vec![Modules::Clock],
            ellipsis_text:                      "...".to_string(),
            left_modules: Vec::new(),
            right_modules: Vec::new(),
            bar_side_spaces_size: 8,
            force_static_position_context_menu: None,
            increased_exclusive_bar_zone: 0,
            spacing_between_all_modules: 0,
            floating_space: 0,
            display: None,
            apply_general_to_custom_modules: false
        }
    }
}

#[derive(Default, Clone, Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct GeneralStyleConfig
{
    pub general_padding:                        Option<u16>,
    pub general_text_size:                      Option<u32>,
    pub general_text_color:                     Option<ColorType>,
    pub general_text_orientation:               Option<TextOrientation>,
    pub general_button_color:                   Option<ColorType>,
    pub general_button_hovered_color:           Option<ColorType>,
    pub general_button_hovered_text_color:      Option<ColorType>,
    pub general_button_pressed_text_color:      Option<ColorType>,
    pub general_button_pressed_color:           Option<ColorType>,
    pub general_button_gradient_color:          Option<Gradient>,
    pub general_button_pressed_gradient_color:  Option<Gradient>,
    pub general_button_hovered_gradient_color:  Option<Gradient>,

    pub general_button_shadow_color:            Option<ColorType>,
    pub general_button_shadow_x:                Option<f32>,
    pub general_button_shadow_y:                Option<f32>,
    pub general_button_shadow_blur:             Option<f32>,

    pub general_border_color:                   Option<ColorType>,
    pub general_border_size:                    Option<f32>,
    pub general_border_radius:                  Option<[f32; 4]>,
    pub general_side_separator:                 Option<SideOption>,
    pub general_side_separator_color:           Option<ColorType>,
    pub general_side_separator_width:           Option<f32>,
    pub general_side_separator_height:          Option<f32>,
    pub general_alt_side_separator:             Option<SideOption>,
    pub general_alt_side_separator_color:       Option<ColorType>,
    pub general_alt_side_separator_width:       Option<f32>,
    pub general_alt_side_separator_height:      Option<f32>,
    pub general_alt_padding:                    Option<u16>,
    pub general_alt_text_size:                  Option<u32>,
    pub general_alt_text_color:                 Option<ColorType>,
    pub general_alt_text_orientation:           Option<TextOrientation>,
    pub general_alt_button_color:               Option<ColorType>,
    pub general_alt_button_hovered_color:       Option<ColorType>,
    pub general_alt_button_pressed_text_color:  Option<ColorType>,
    pub general_alt_button_hovered_text_color:  Option<ColorType>,
    pub general_alt_button_pressed_color:       Option<ColorType>,
    pub general_alt_border_color:               Option<ColorType>,
    pub general_alt_border_size:                Option<f32>,
    pub general_alt_border_radius:              Option<[f32; 4]>,
    pub general_alt_button_gradient_color:      Option<Gradient>,
    pub general_alt_button_pressed_gradient_color: Option<Gradient>,
    pub general_alt_button_hovered_gradient_color: Option<Gradient>,
    pub general_alt_button_shadow_color:            Option<ColorType>,
    pub general_alt_button_shadow_x:                Option<f32>,
    pub general_alt_button_shadow_y:                Option<f32>,
    pub general_alt_button_shadow_blur:             Option<f32>
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct AutoHideConfig
{
    pub hide_delay_ms:  u64,
    pub show_delay_ms:  u64,
    pub peek_size:      i32
}

impl Default for AutoHideConfig
{
    fn default() -> Self
    {
        Self
        {
            hide_delay_ms:  500,
            show_delay_ms:  0,
            peek_size:      2
        }
    }
}

#[derive(Default, Clone, Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct BarConfig
{
    pub general:                GeneralConfig,
    pub general_style:          GeneralStyleConfig,
    pub clock:                  ClockConfig,
    pub volume_output:          VolumeOutputConfig,
    pub muted_volume_output:    MutedVolumeOutputConfig,
    pub volume_input:           VolumeInputConfig,
    pub muted_volume_input:     MutedVolumeInputConfig,
    pub network:                NetworkConfig,
    pub alt_network:            AltNetworkConfig,
    pub workspace:              WorkspaceConfig,
    pub tray:                   TrayConfig,
    pub power_profile:          PowerProfileConfig,
    pub media_player_metadata:  MediaPlayerMetadataConfig,
    pub media_player_button:    MediaPlayerButtonConfig,
    pub cpu:                    CpuConfig,
    pub cpu_temp:               CpuTempConfig,
    pub battery:                BatteryConfig,
    pub ram:                    RamConfig,
    pub disk:                   DiskConfig,
    pub focused_window:         FocusedWindowConfig,
    pub context_menu:           ContextMenuConfig,
    pub image:                  ImageConfig,
    pub custom_module:          CustomModuleConfig,
    pub group_of_modules:       GroupOfModulesGroupsConfig,
    pub calendar_window:        CalendarWindowConfig,
    pub volume_output_mixer:    VolumeMixerConfig,
    pub volume_input_mixer:     VolumeMixerConfig,
    pub media_player_window:    MediaPlayerWindowConfig,
    pub notification_history:   NotificationHistoryConfig,
    pub notification_history_window: NotificationHistoryWindowConfig,
    pub clipboard_history:      ClipboardHistoryConfig,
    pub clipboard_history_window: ClipboardHistoryWindowConfig,
    pub auto_hide:              Option<AutoHideConfig>,

    // Files pulled in by "link_config", kept so they can be watched for changes
    #[serde(skip)]
    pub linked_files:           Vec<PathBuf>
}





// ============ FUNCTIONS ============
pub fn read_ron_config(different_config_path: Option<String>) -> RonReturn
{
    println!("\n=== READING CONFIG FILE ===");
    let path = if let Some(user_config_path) = different_config_path
    {
        let path_string = if user_config_path.ends_with(".ron")
        {
            user_config_path
        }
        else
        {
            if user_config_path.ends_with("/")
            {
                format!("{user_config_path}config.ron")
            }
            else
            {
                format!("{user_config_path}/config.ron")
            }
        };
        let mut path = PathBuf::new();
        path.push(path_string);
        path
    }
    else
    {
        let home_path = match home::home_dir()
        {
            Some(home_dir) => home_dir,
            None => 
            {
                let mut modules_hashmap = HashSet::new();
                modules_hashmap.insert(Modules::Clock);
                return (BarConfig::default(), None, modules_hashmap, (true, "Warning!!!: Failed to get Home directory".to_string()))
            }
        };
        home_path.join(".config/icebar/config.ron")
    };

    let mut config_failed = false;
    let mut warning_logs = String::new();

    let mut bar_config: BarConfig = match fs::read_to_string(&path)
    {
        Err(err) =>
        {
            config_failed = true;
            warning_logs = format!("WARNING: Failed to read config file: {err}\nWARNING: Using default config.");
            eprintln!("{warning_logs}");
            BarConfig::default()
        }
        Ok(content) =>
        {
            let (content, linked_files) = match resolve_links(&path, &content, &sanitize_config)
            {
                Some(linked) =>
                {
                    if !linked.errors.is_empty()
                    {
                        config_failed = true;
                        warning_logs = linked.errors.iter().map(|e| format!("WARNING: {e}")).collect::<Vec<_>>().join("\n");
                        eprintln!("{warning_logs}");
                    }
                    (linked.content, linked.files)
                }
                None => (content, Vec::new())
            };

            let mut config = match ron::from_str::<BarConfig>(&content)
            {
                Ok(cfg) =>
                {
                    println!("Config loaded successfully.");
                    cfg
                }
                Err(err) =>
                {
                    config_failed = true;
                    warning_logs = format!("WARNING: Config parse failed: {err}\nWARNING: Attempting field-by-field fallback...");
                    eprintln!("{warning_logs}");
                    parse_with_fallback(&content)
                }
            };
            config.linked_files = linked_files;
            config
        }
    };

    apply_general_settings(&mut bar_config);

    let current_time_zone = if let Some(ref time_zone) = bar_config.clock.clock_timezones && !time_zone.is_empty()
    {
        Some((time_zone[0].clone(), 0))
    }
    else
    {
        None
    };

    let mut active_modules: HashSet<Modules> = HashSet::new();
    let all_possible_default_modules = [Modules::PlasmaWorkspaces, Modules::Disk, Modules::FocusedWindowSway, Modules::FocusedWindowHypr, Modules::FocusedWindowNiri, Modules::FocusedWindowCosmic, Modules::CpuTemp, Modules::Battery, Modules::Ram, Modules::Cpu, Modules::NiriWorkspaces, Modules::CosmicWorkspaces, Modules::MediaPlayerMetaData, Modules::MediaPlayerButtons, Modules::Network, Modules::HyprWorkspaces, Modules::SwayWorkspaces, Modules::VolumeOutput, Modules::VolumeInput, Modules::Clock, Modules::Tray, Modules::NotificationHistory, Modules::ClipboardHistory];
    let all_possible_position = [&bar_config.general.left_modules, &bar_config.general.center_modules, &bar_config.general.right_modules];
    for position in all_possible_position
    {
        for item in position
        {
            if let Modules::Image(_) = item
            {
                active_modules.insert(item.to_owned());
            }
            if let Modules::CustomModule(_) = item
            {
                active_modules.insert(item.to_owned());
            }
            if let Modules::Group(group_index) = item
            {
                active_modules.insert(item.to_owned());
                if let Some(group) = bar_config.group_of_modules.groups.get(*group_index)
                {
                    for inner_item in &group.modules
                    {
                        if let Modules::Image(_) = inner_item
                        {
                            active_modules.insert(inner_item.to_owned());
                        }
                        if let Modules::CustomModule(_) = inner_item
                        {
                            active_modules.insert(inner_item.to_owned());
                        }
                        for module in &all_possible_default_modules
                        {
                            if *inner_item == *module
                            {
                                active_modules.insert(module.to_owned());
                            }
                        }
                    }
                }
            }
            for module in &all_possible_default_modules
            {
                if *item == *module
                {
                    active_modules.insert(module.to_owned());
                }
            }
        }
    }

    println!("Active modules: {:?}", active_modules);

    (bar_config, current_time_zone, active_modules, (config_failed, warning_logs))
}



fn sanitize_config(content: &str) -> Result<String, (String, String)>
{
    match ron::from_str::<BarConfig>(content)
    {
        Ok(_)    => Ok(content.to_string()),
        Err(err) => Err((recover_content(content), format!("Config parse failed: {err}")))
    }
}



// Keeps only the fields that can be parsed on their own
fn recover_content(content: &str) -> String
{
    let body = extract_outer_body(content);
    let top_level = collect_fields(&body);

    let mut good_fields: Vec<String> = Vec::new();

    for (field_name, raw_value) in top_level
    {
        let snippet = format!("({}: {})", field_name, raw_value);
        if ron::from_str::<BarConfig>(&snippet).is_ok()
        {
            good_fields.push(format!("{}: {}", field_name, raw_value));
            continue;
        }

        if let Some(inner_body) = extract_struct_body(&raw_value)
        {
            let inner_fields = collect_fields(&inner_body);
            let recovered = recover_struct(&field_name, inner_fields);
            if let Some(recovered_field) = recovered
            {
                good_fields.push(recovered_field);
                continue;
            }
        }

        eprintln!("WARNING: Skipping field '{}': could not recover any valid value", field_name);
    }

    // One field per line, as collect_fields() is line based
    format!("(\n{}\n)", good_fields.join(",\n"))
}



fn parse_with_fallback(content: &str) -> BarConfig
{
    let clean_ron = recover_content(content);
    match ron::from_str::<BarConfig>(&clean_ron)
    {
        Ok(cfg) =>
        {
            println!("Partial config loaded with fallback defaults for bad fields.");
            cfg
        }
        Err(e) =>
        {
            eprintln!("WARNING: Partial config still failed: {e}");
            eprintln!("WARNING: Using full defaults.");
            BarConfig::default()
        }
    }
}



fn recover_struct(field_name: &str, inner_fields: Vec<(String, String)>) -> Option<String>
{
    let mut candidates: Vec<String> = inner_fields
        .iter()
        .map(|(k, v)| format!("{}: {}", k, v))
        .collect();

    loop
    {
        let attempt = format!("{}: ({})", field_name, candidates.join(", "));
        let snippet  = format!("({})", attempt);

        if ron::from_str::<BarConfig>(&snippet).is_ok()
        {
            if candidates.len() < inner_fields.len()
            {
                eprintln!(
                    "WARNING: Recovered '{}' after dropping {} bad inner field(s).",
                    field_name,
                    inner_fields.len() - candidates.len()
                );
            }
            return Some(attempt);
        }

        let mut dropped = false;
        for i in 0..candidates.len()
        {
            let mut without = candidates.clone();
            without.remove(i);
            let try_snippet = format!("({}: ({}))", field_name, without.join(", "));
            if ron::from_str::<BarConfig>(&try_snippet).is_ok() || without.is_empty()
            {
                let bad_key = inner_fields
                    .iter()
                    .find(|(k, v)| candidates[i] == format!("{}: {}", k, v))
                    .map(|(k, _)| k.as_str())
                    .unwrap_or("?");
                eprintln!("WARNING: Skipping field '{}.{}': invalid value", field_name, bad_key);
                candidates.remove(i);
                dropped = true;
                break;
            }
        }

        if !dropped
        {
            eprintln!("WARNING: Could not recover any fields from '{}'", field_name);
            return None;
        }

        if candidates.is_empty()
        {
            let attempt = format!("{}: ()", field_name);
            let snippet  = format!("({})", attempt);
            if ron::from_str::<BarConfig>(&snippet).is_ok()
            {
                return Some(attempt);
            }
            return None;
        }
    }
}



fn extract_outer_body(content: &str) -> String
{
    let start = 
    {
        let mut found = None;
        let mut byte_pos = 0usize;
        for line in content.lines()
        {
            let trimmed = line.trim();
            if !trimmed.starts_with("//") && let Some(rel) = line.find('(')
            {
                    found = Some(byte_pos + rel);
                    break;
            }
            byte_pos += line.len() + 1;
        }
        found.unwrap_or(0)
    };
    let mut depth = 0i32;
    let mut in_str = false;
    let mut escaped = false;
    let mut end = content.len();

    for (i, c) in content[start..].char_indices()
    {
        if escaped               { escaped = false; continue; }
        if c == '\\'             { escaped = true;  continue; }
        if c == '"'              { in_str = !in_str; continue; }
        if in_str                { continue; }
        match c
        {
            '(' => depth += 1,
            ')' =>
            {
                depth -= 1;
                if depth == 0 { end = start + i; break; }
            }
            _ => {}
        }
    }

    content[start + 1..end].to_string()
}



fn extract_struct_body(raw: &str) -> Option<String>
{
    let trimmed = raw.trim();
    if !trimmed.starts_with('(') { return None; }
    Some(extract_outer_body(trimmed))
}



fn collect_fields(body: &str) -> Vec<(String, String)>
{
    let mut fields: Vec<(String, String)> = Vec::new();
    let mut current_field: Option<String> = None;
    let mut current_value = String::new();
    let mut depth: i32 = 0;
    let mut in_string = false;
    let mut escaped = false;

    for line in body.lines()
    {
        let trimmed = line.trim();

        if current_field.is_none()
        {
            if trimmed.is_empty() || trimmed.starts_with("//") { continue; }

            let Some(colon_pos) = find_field_colon(trimmed) else { continue };
            let field_name = trimmed[..colon_pos].trim().to_string();
            let value_part = trimmed[colon_pos + 1..].trim().trim_end_matches(',').to_string();
            depth = count_depth_change_stateful(&value_part, &mut in_string, &mut escaped);

            if depth <= 0 && !value_part.is_empty() && !in_string
            {
                fields.push((field_name, value_part));
            }
            else
            {
                current_field = Some(field_name);
                current_value = value_part;
            }
        }
        else
        {
            let code_part = strip_line_comment(trimmed, &in_string);
            depth += count_depth_change_stateful(code_part, &mut in_string, &mut escaped);
            if !current_value.is_empty() { current_value.push(' '); }
            current_value.push_str(code_part);

            if depth <= 0 && !in_string
            {
                let field_name = current_field.take().unwrap_or_default();
                let final_value = current_value.trim().trim_end_matches(',').to_string();
                fields.push((field_name, final_value));
                current_value.clear();
                in_string = false;
                escaped = false;
            }
        }
    }

    fields
}



fn strip_line_comment<'a>(line: &'a str, in_string: &bool) -> &'a str
{
    if *in_string { return line; }
    let mut in_str = false;
    let mut escaped = false;
    let mut prev_slash = false;
    let mut prev_slash_pos = 0usize;

    for (byte_pos, c) in line.char_indices()
    {
        if escaped               { escaped = false; prev_slash = false; continue; }
        if c == '\\'             { escaped = true;  prev_slash = false; continue; }
        if c == '"'              { in_str = !in_str; prev_slash = false; continue; }
        if in_str                { prev_slash = false; continue; }
        if c == '/' && prev_slash { return &line[..prev_slash_pos]; }
        prev_slash = c == '/';
        if prev_slash { prev_slash_pos = byte_pos; }
    }
    line
}



fn count_depth_change_stateful(s: &str, in_string: &mut bool, escaped: &mut bool) -> i32
{
    let mut depth = 0i32;
    for c in s.chars()
    {
        if *escaped { *escaped = false; continue; }
        if c == '\\' { *escaped = true; continue; }
        if c == '"' { *in_string = !*in_string; continue; }
        if *in_string { continue; }
        match c
        {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
    }
    depth
}





// ============ TESTS ============
#[cfg(test)]
mod tests
{
    use super::*;
 




    #[test]
    fn bar_config_default_has_nonzero_bar_height()
    {
        let config = BarConfig::default();
        assert!(config.general.bar_size[1] > 0, "default bar height should be > 0");
    }
 


    #[test]
    fn bar_config_default_has_nonempty_font_family()
    {
        let config = BarConfig::default();
        assert!(!config.general.font_family.is_empty());
    }
 


    #[test]
    fn bar_config_default_has_nonempty_font_style()
    {
        let config = BarConfig::default();
        assert!(!config.general.font_style.is_empty());
    }
 


    #[test]
    fn bar_config_default_workspace_text_has_ten_entries()
    {
        let config = BarConfig::default();
        assert_eq!(config.workspace.workspace_text.len(), 10);
    }
 


    #[test]
    fn bar_config_default_workspace_selected_text_has_ten_entries()
    {
        let config = BarConfig::default();
        let selected = config.workspace.workspace_selected_text.unwrap();
        assert_eq!(selected.len(), 10);
    }
 


    #[test]
    fn bar_config_default_output_volume_format_has_six_entries()
    {
        let config = BarConfig::default();
        assert_eq!(config.volume_output.output_volume_format.len(), 6);
    }
 


    #[test]
    fn bar_config_default_input_volume_format_has_six_entries()
    {
        let config = BarConfig::default();
        assert_eq!(config.volume_input.input_volume_format.len(), 6);
    }
 


    #[test]
    fn bar_config_default_media_player_buttons_format_has_four_entries()
    {
        let config = BarConfig::default();
        assert_eq!(config.media_player_button.media_player_buttons_format.len(), 4);
    }
 


    #[test]
    fn bar_config_default_network_level_format_has_four_entries()
    {
        let config = BarConfig::default();
        assert_eq!(config.network.network_level_format.len(), 4);
    }
 


    #[test]
    fn bar_config_default_connection_type_icons_has_three_entries()
    {
        let config = BarConfig::default();
        assert_eq!(config.network.network_connection_type_icons.len(), 3);
    }
 


    #[test]
    fn bar_config_default_position_is_up()
    {
        assert_eq!(BarConfig::default().general.bar_position, BarPosition::Up);
    }
 


    #[test]
    fn bar_config_default_clock_timezones_is_none()
    {
        assert!(BarConfig::default().clock.clock_timezones.is_none());
    }
 


    #[test]
    fn bar_config_default_ellipsis_text_is_three_dots()
    {
        assert_eq!(BarConfig::default().general.ellipsis_text, "...");
    }
 


    #[test]
    fn bar_config_default_incremental_steps_are_nonzero()
    {
        let config = BarConfig::default();
        assert!(config.volume_output.incremental_steps_output > 0);
        assert!(config.volume_input.incremental_steps_input > 0);
    }

 

    #[test]
    fn bar_config_default_alt_network_level_format_has_four_entries()
    {
        assert_eq!(BarConfig::default().alt_network.alt_network_level_format.len(), 4);
    }
 


    #[test]
    fn bar_config_default_alt_network_connection_type_icons_has_three_entries()
    {
        assert_eq!(BarConfig::default().alt_network.alt_network_connection_type_icons.len(), 3);
    }
 
 
    
    #[test]
    fn bar_config_default_display_is_none()
    {
        assert!(BarConfig::default().general.display.is_none());
    }
 


    #[test]
    fn bar_config_default_persistent_workspaces_is_none()
    {
        assert!(BarConfig::default().workspace.persistent_workspaces.is_none());
    }
 


    #[test]
    fn bar_config_default_force_static_position_context_menu_is_none()
    {
        assert!(BarConfig::default().general.force_static_position_context_menu.is_none());
    }
 

 
    #[test]
    fn bar_config_default_ellipsis_text_is_nonempty()
    {
        assert!(!BarConfig::default().general.ellipsis_text.is_empty());
    }
 


    #[test]
    fn bar_config_default_network_disconnected_text_is_nonempty()
    {
        assert!(!BarConfig::default().network.network_disconnected_text.is_empty());
    }
 


    #[test]
    fn bar_config_default_clock_format_is_nonempty()
    {
        assert!(!BarConfig::default().clock.clock_format.is_empty());
    }
 


    #[test]
    fn bar_config_default_network_module_format_is_nonempty()
    {
        assert!(!BarConfig::default().network.network_module_format.is_empty());
    }
 
 

    #[test]
    fn bar_config_default_incremental_steps_output_is_positive()
    {
        assert!(BarConfig::default().volume_output.incremental_steps_output > 0);
    }
 


    #[test]
    fn bar_config_default_incremental_steps_input_is_positive()
    {
        assert!(BarConfig::default().volume_input.incremental_steps_input > 0);
    }
 


    #[test]
    fn bar_config_default_context_menu_item_size_is_positive()
    {
        assert!(BarConfig::default().context_menu.context_menu_item_size > 0);
    }
 


    #[test]
    fn bar_config_default_context_menu_size_is_positive()
    {
        assert!(BarConfig::default().context_menu.context_menu_size > 0);
    }
 


    #[test]
    fn bar_config_default_tray_icon_size_is_positive()
    {
        assert!(BarConfig::default().tray.tray_icon_size > 0);
    }
 

 
    #[test]
    fn bar_config_default_custom_modules_is_empty()
    {
        assert!(BarConfig::default().custom_module.custom_modules.is_empty());
    }
 

 
    #[test]
    fn bar_position_same_variants_are_equal()
    {
        assert_eq!(BarPosition::Up,    BarPosition::Up);
        assert_eq!(BarPosition::Down,  BarPosition::Down);
        assert_eq!(BarPosition::Left,  BarPosition::Left);
        assert_eq!(BarPosition::Right, BarPosition::Right);
    }
 
    #[test]
    fn bar_position_different_variants_are_not_equal()
    {
        assert_ne!(BarPosition::Up,   BarPosition::Down);
        assert_ne!(BarPosition::Left, BarPosition::Right);
        assert_ne!(BarPosition::Up,   BarPosition::Left);
    }
}
