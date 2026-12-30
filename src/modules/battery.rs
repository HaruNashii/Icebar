// ============ IMPORTS ============
use std::path::Path;
use iced::widget::button;
use serde::{Deserialize, Serialize};





// ============ CRATES ============
use crate::helpers::style::{UserStyle, set_style, orient_text, TextOrientation, SideOption};
use crate::helpers::style::match_color_or_gradient;
use crate::helpers::color::{ColorType, Gradient};
use crate::ron::ActionOnClick;
use crate::AppData;





// ============ ENUM/STRUCT, ETC ============
const POWER_SUPPLY_PATH: &str = "/sys/class/power_supply";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BatteryStatus { Charging, Discharging, Full, Plugged, #[default] Unknown }

/// Which set of format/color overrides applies.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BatteryVisual { #[default] Normal, Charging, Full, Warning, Critical }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BatteryReading
{
    pub percent: f32,
    pub status:  BatteryStatus,
    pub watts:   Option<f32>,
    pub minutes: Option<u64>
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatteryText
{
    pub text:     String,
    pub alt_text: String,
    pub visual:   BatteryVisual
}

#[derive(Default, Clone)]
pub struct BatteryData
{
    pub current:  Option<BatteryText>,
    pub show_alt: bool
}





// ============ CONFIG ============
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct BatteryConfig
{
    pub battery_format:                        String,
    pub battery_update_interval:               u64,
    pub action_on_left_click_battery:          ActionOnClick,
    pub action_on_right_click_battery:         ActionOnClick,
    pub battery_padding:                       u16,
    pub battery_text_size:                     u32,
    pub battery_text_color:                    ColorType,
    pub battery_text_orientation:              TextOrientation,
    pub battery_button_color:                  ColorType,
    pub battery_button_hovered_color:          ColorType,
    pub battery_button_hovered_text_color:     ColorType,
    pub battery_button_pressed_text_color:     ColorType,
    pub battery_button_pressed_color:          ColorType,
    pub battery_border_color:                  ColorType,
    pub battery_border_size:                   f32,
    pub battery_border_radius:                 [f32; 4],
    pub battery_side_separator:                Option<SideOption>,
    pub battery_side_separator_color:          ColorType,
    pub battery_side_separator_width:          f32,
    pub battery_side_separator_height:         f32,
    pub battery_button_gradient_color:         Option<Gradient>,
    pub battery_button_hovered_gradient_color: Option<Gradient>,
    pub battery_button_pressed_gradient_color: Option<Gradient>,
    pub battery_button_shadow_color:           Option<ColorType>,
    pub battery_button_shadow_x:               f32,
    pub battery_button_shadow_y:               f32,
    pub battery_button_shadow_blur:            f32,
    pub battery_device:                             Option<String>,
    pub battery_format_alt:                         String,
    pub battery_charging_format:                    Option<String>,
    pub battery_full_format:                        Option<String>,
    pub battery_warning_format:                     Option<String>,
    pub battery_critical_format:                    Option<String>,
    pub battery_no_battery_text:                    Option<String>,
    pub battery_icons:                              Vec<String>,
    pub battery_charging_icons:                     Vec<String>,
    pub battery_warning_level:                      u8,
    pub battery_critical_level:                     u8,
    pub battery_time_format:                        String,
    pub battery_time_unknown_text:                  String,
    pub battery_status_charging_text:               String,
    pub battery_status_discharging_text:            String,
    pub battery_status_full_text:                   String,
    pub battery_status_plugged_text:                String,
    pub battery_status_unknown_text:                String,
    pub battery_charging_text_color:                Option<ColorType>,
    pub battery_charging_button_color:              Option<ColorType>,
    pub battery_full_text_color:                    Option<ColorType>,
    pub battery_full_button_color:                  Option<ColorType>,
    pub battery_warning_text_color:                 Option<ColorType>,
    pub battery_warning_button_color:               Option<ColorType>,
    pub battery_critical_text_color:                Option<ColorType>,
    pub battery_critical_button_color:              Option<ColorType>
}

impl Default for BatteryConfig
{
    fn default() -> Self
    {
        Self
        {
            battery_format:                        "{icon} {percent}%".into(),
            battery_update_interval:               5000,
            action_on_left_click_battery:          ActionOnClick::DefaultAction,
            action_on_right_click_battery:         ActionOnClick::DefaultAction,
            battery_padding:                       0,
            battery_text_size:                     12,
            battery_text_color:                    ColorType::RGB([220, 220, 220]),
            battery_text_orientation:              TextOrientation::Horizontal,
            battery_button_color:                  ColorType::RGB([40, 40, 50]),
            battery_button_hovered_color:          ColorType::RGB([60, 60, 75]),
            battery_button_hovered_text_color:     ColorType::RGB([255, 255, 255]),
            battery_button_pressed_text_color:     ColorType::RGB([255, 255, 255]),
            battery_button_pressed_color:          ColorType::RGB([30, 30, 40]),
            battery_border_color:                  ColorType::RGB([80, 80, 100]),
            battery_border_size:                   1.0,
            battery_border_radius:                 [3.0, 3.0, 3.0, 3.0],
            battery_side_separator:                None,
            battery_side_separator_color:          ColorType::RGB([75, 75, 75]),
            battery_side_separator_width:          1.,
            battery_side_separator_height:         16.,
            battery_button_gradient_color:         None,
            battery_button_hovered_gradient_color: None,
            battery_button_pressed_gradient_color: None,
            battery_button_shadow_color:           None,
            battery_button_shadow_x:               0.0,
            battery_button_shadow_y:               0.0,
            battery_button_shadow_blur:            0.0,
            battery_device:                             None,
            battery_format_alt:                         "{icon} {time}".into(),
            battery_charging_format:                    None,
            battery_full_format:                        None,
            battery_warning_format:                     None,
            battery_critical_format:                    None,
            battery_no_battery_text:                    None,
            battery_icons:                              ["\u{f244}", "\u{f243}", "\u{f242}", "\u{f241}", "\u{f240}"].map(String::from).to_vec(),
            battery_charging_icons:                     Vec::new(),
            battery_warning_level:                      30,
            battery_critical_level:                     15,
            battery_time_format:                        "{h}h {m}m".into(),
            battery_time_unknown_text:                  "--".into(),
            battery_status_charging_text:               "Charging".into(),
            battery_status_discharging_text:            "Discharging".into(),
            battery_status_full_text:                   "Full".into(),
            battery_status_plugged_text:                "Plugged".into(),
            battery_status_unknown_text:                "Unknown".into(),
            battery_charging_text_color:                None,
            battery_charging_button_color:              None,
            battery_full_text_color:                    None,
            battery_full_button_color:                  None,
            battery_warning_text_color:                 None,
            battery_warning_button_color:               None,
            battery_critical_text_color:                None,
            battery_critical_button_color:              None
        }
    }
}





// ============ FUNCTIONS ============
pub fn read_battery(device: Option<&str>) -> Option<BatteryReading>
{
    read_battery_from(Path::new(POWER_SUPPLY_PATH), device)
}



fn read_string(path: &Path) -> Option<String>
{
    std::fs::read_to_string(path).ok().map(|s| s.trim().to_string())
}



fn read_number(path: &Path) -> Option<f64>
{
    read_string(path)?.parse().ok()
}



/// Reads one battery, or every system battery combined when no device is given.
fn read_battery_from(base: &Path, device: Option<&str>) -> Option<BatteryReading>
{
    let paths: Vec<_> = match device
    {
        Some(name) => vec![base.join(name)],
        None => std::fs::read_dir(base).ok()?.flatten().map(|e| e.path())
            // "Device" scope means a mouse, headset, etc.
            .filter(|p| read_string(&p.join("scope")).as_deref() != Some("Device"))
            .collect()
    };

    let (mut now, mut full, mut watts, mut capacity, mut count, mut weighted) = (0.0, 0.0, 0.0, 0.0, 0u32, 0u32);
    let mut statuses = Vec::new();

    for path in paths
    {
        if read_string(&path.join("type")).as_deref() != Some("Battery") { continue; }

        let volts = read_number(&path.join("voltage_now")).map(|v| v / 1e6);
        // Drivers report either energy (µWh) or charge (µAh). Convert both to Wh.
        let energy = |suffix: &str| read_number(&path.join(format!("energy_{suffix}"))).map(|v| v / 1e6)
            .or_else(|| Some(read_number(&path.join(format!("charge_{suffix}")))? / 1e6 * volts?));
        let pair = energy("now").zip(energy("full")).filter(|(_, f)| *f > 0.0);
        let Some(percent) = read_number(&path.join("capacity")).or_else(|| pair.map(|(n, f)| n / f * 100.0)) else { continue };

        if let Some((n, f)) = pair { now += n; full += f; weighted += 1; }
        watts += read_number(&path.join("power_now")).map(|p| p.abs() / 1e6)
            .or_else(|| Some(read_number(&path.join("current_now"))?.abs() / 1e6 * volts?))
            .unwrap_or(0.0);
        capacity += percent;
        count += 1;
        statuses.push(match read_string(&path.join("status")).as_deref()
        {
            Some("Charging")     => BatteryStatus::Charging,
            Some("Discharging")  => BatteryStatus::Discharging,
            Some("Full")         => BatteryStatus::Full,
            Some("Not charging") => BatteryStatus::Plugged,
            _                    => BatteryStatus::Unknown
        });
    }

    if count == 0 { return None; }

    let status = [BatteryStatus::Charging, BatteryStatus::Discharging, BatteryStatus::Plugged, BatteryStatus::Full]
        .into_iter().find(|s| statuses.contains(s)).unwrap_or_default();
    // A single battery keeps the kernel's own percentage; several are weighted by size.
    let percent = if count > 1 && weighted == count { now / full * 100.0 } else { capacity / count as f64 };
    let remaining = match status
    {
        BatteryStatus::Charging    => Some((full - now).max(0.0)),
        BatteryStatus::Discharging => Some(now),
        _                          => None
    };
    let minutes = remaining.filter(|_| watts > 0.1 && weighted == count).map(|wh| (wh / watts * 60.0).round() as u64);

    Some(BatteryReading
    {
        percent: percent.clamp(0.0, 100.0) as f32,
        status,
        watts: (watts > 0.0).then_some(watts as f32),
        minutes
    })
}



pub fn battery_visual(reading: &BatteryReading, warning: u8, critical: u8) -> BatteryVisual
{
    let percent = reading.percent.round();
    match reading.status
    {
        BatteryStatus::Charging => BatteryVisual::Charging,
        BatteryStatus::Full | BatteryStatus::Plugged => BatteryVisual::Full,
        _ if percent <= critical as f32 => BatteryVisual::Critical,
        _ if percent <= warning as f32  => BatteryVisual::Warning,
        _ => BatteryVisual::Normal
    }
}



/// Picks an icon by level: the list is ordered from empty to full.
fn level_icon(icons: &[String], percent: f32) -> &str
{
    if icons.is_empty() { return ""; }
    let index = (percent / 100.0 * icons.len() as f32) as usize;
    &icons[index.min(icons.len() - 1)]
}



pub fn format_battery(reading: &BatteryReading, cfg: &BatteryConfig) -> BatteryText
{
    let visual = battery_visual(reading, cfg.battery_warning_level, cfg.battery_critical_level);
    let state_format = match visual
    {
        BatteryVisual::Normal   => None,
        BatteryVisual::Charging => cfg.battery_charging_format.as_ref(),
        BatteryVisual::Full     => cfg.battery_full_format.as_ref(),
        BatteryVisual::Warning  => cfg.battery_warning_format.as_ref(),
        BatteryVisual::Critical => cfg.battery_critical_format.as_ref()
    };
    let icons = if reading.status == BatteryStatus::Charging && !cfg.battery_charging_icons.is_empty() { &cfg.battery_charging_icons } else { &cfg.battery_icons };
    let status = match reading.status
    {
        BatteryStatus::Charging    => &cfg.battery_status_charging_text,
        BatteryStatus::Discharging => &cfg.battery_status_discharging_text,
        BatteryStatus::Full        => &cfg.battery_status_full_text,
        BatteryStatus::Plugged     => &cfg.battery_status_plugged_text,
        BatteryStatus::Unknown     => &cfg.battery_status_unknown_text
    };
    let time = match reading.minutes
    {
        Some(m) => cfg.battery_time_format.replace("{h}", &(m / 60).to_string()).replace("{m}", &(m % 60).to_string()),
        None    => cfg.battery_time_unknown_text.clone()
    };
    let watts = reading.watts.map_or_else(|| cfg.battery_time_unknown_text.clone(), |w| format!("{w:.1}"));
    let fill = |format: &str| orient_text(&format
        .replace("{icon}", level_icon(icons, reading.percent))
        .replace("{percent}", &format!("{:.0}", reading.percent))
        .replace("{status}", status)
        .replace("{time}", &time)
        .replace("{power}", &watts), &cfg.battery_text_orientation);

    BatteryText
    {
        text:     fill(state_format.unwrap_or(&cfg.battery_format)),
        alt_text: fill(&cfg.battery_format_alt),
        visual
    }
}



pub fn poll_battery(cfg: &BatteryConfig) -> Option<BatteryText>
{
    match read_battery(cfg.battery_device.as_deref())
    {
        Some(reading) => Some(format_battery(&reading, cfg)),
        None => cfg.battery_no_battery_text.as_ref().map(|text|
        {
            let text = orient_text(text, &cfg.battery_text_orientation);
            BatteryText { text: text.clone(), alt_text: text, visual: BatteryVisual::Normal }
        })
    }
}



pub fn define_battery_style(app: &AppData, status: button::Status) -> iced::widget::button::Style
{
    let cfg = &app.ron_config.battery;
    let visual = app.modules_data.battery_data.current.as_ref().map(|b| b.visual).unwrap_or_default();
    let (state_text, state_button) = match visual
    {
        BatteryVisual::Normal   => (None, None),
        BatteryVisual::Charging => (cfg.battery_charging_text_color, cfg.battery_charging_button_color),
        BatteryVisual::Full     => (cfg.battery_full_text_color,     cfg.battery_full_button_color),
        BatteryVisual::Warning  => (cfg.battery_warning_text_color,  cfg.battery_warning_button_color),
        BatteryVisual::Critical => (cfg.battery_critical_text_color, cfg.battery_critical_button_color)
    };
    let normal_background  = match state_button
    {
        Some(color) => match_color_or_gradient(None, color),
        None        => match_color_or_gradient(cfg.battery_button_gradient_color.as_ref(), cfg.battery_button_color)
    };
    let hovered_background = match_color_or_gradient(cfg.battery_button_hovered_gradient_color.as_ref(), cfg.battery_button_hovered_color);
    let pressed_background = match_color_or_gradient(cfg.battery_button_pressed_gradient_color.as_ref(), cfg.battery_button_pressed_color);
    set_style(UserStyle
    {
        status,
        normal_text:        state_text.unwrap_or(cfg.battery_text_color),
        hovered_text:       cfg.battery_button_hovered_text_color,
        pressed_text:       cfg.battery_button_pressed_text_color,
        border_color:       cfg.battery_border_color,
        border_size:        cfg.battery_border_size,
        border_radius:      cfg.battery_border_radius,
        normal_background,
        hovered_background,
        pressed_background,
        shadow_color:       cfg.battery_button_shadow_color,
        shadow_x:           cfg.battery_button_shadow_x,
        shadow_y:           cfg.battery_button_shadow_y,
        shadow_blur:        cfg.battery_button_shadow_blur
    })
}





// ============ TESTS ============
#[cfg(test)]
mod tests
{
    use super::*;

    fn fake(base: &Path, name: &str, files: &[(&str, &str)])
    {
        let dir = base.join(name);
        std::fs::create_dir_all(&dir).unwrap();
        for (file, value) in files { std::fs::write(dir.join(file), value).unwrap(); }
    }

    #[test]
    fn combines_system_batteries_and_skips_peripherals()
    {
        let dir = tempfile::tempdir().unwrap();
        fake(dir.path(), "BAT0", &[("type", "Battery"), ("status", "Discharging"), ("energy_now", "10000000"), ("energy_full", "20000000"), ("power_now", "10000000")]);
        fake(dir.path(), "BAT1", &[("type", "Battery"), ("status", "Unknown"), ("energy_now", "60000000"), ("energy_full", "60000000")]);
        fake(dir.path(), "mouse", &[("type", "Battery"), ("scope", "Device"), ("capacity", "1")]);
        let reading = read_battery_from(dir.path(), None).unwrap();
        assert_eq!(reading.percent, 87.5);
        assert_eq!(reading.status, BatteryStatus::Discharging);
        assert_eq!(reading.minutes, Some(420));
    }

    #[test]
    fn no_battery_returns_none()
    {
        let dir = tempfile::tempdir().unwrap();
        fake(dir.path(), "AC", &[("type", "Mains")]);
        assert!(read_battery_from(dir.path(), None).is_none());
    }

    #[test]
    fn formats_critical_state()
    {
        let cfg = BatteryConfig { battery_critical_format: Some("LOW {percent} {time}".into()), ..Default::default() };
        let reading = BatteryReading { percent: 9.0, status: BatteryStatus::Discharging, watts: None, minutes: Some(65) };
        let out = format_battery(&reading, &cfg);
        assert_eq!(out.text, "LOW 9 1h 5m");
        assert_eq!(out.visual, BatteryVisual::Critical);
    }
}
