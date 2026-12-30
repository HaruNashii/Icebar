// ============ IMPORTS ============
use iced::{Alignment, Color, font::Weight, widget::{rich_text, span, text::{Rich, Span}}};
use std::collections::HashSet;
use std::sync::Mutex;





// ============ STATIC'S ============
static INTERNED_STRINGS: Mutex<Option<HashSet<&'static str>>> = Mutex::new(None);





// ============ ENUM/STRUCT, ETC ============
struct Segment 
{
    text:  String,
    color: Option<Color>
}

enum Tag<'a>
{
    Color(Color, &'a str),
    Tuning(u32)
}





// ============ FUNCTIONS ============
pub fn normalize_item(item: &str) -> String 
{
    if item.contains('|') 
    {
        item.to_string()
    } 
    else if let Some(slash_pos) = item.find('/') 
    {
        let (svc, path) = item.split_at(slash_pos);
        format!("{}|{}", svc, path)
    } 
    else 
    {
        format!("{}|/StatusNotifierItem", item)
    }
}



pub fn find_field_colon(line: &str) -> Option<usize>
{
    let mut in_string = false;
    let mut escaped = false;
    let mut byte_pos = 0;

    for c in line.chars()
    {
        if escaped { escaped = false; }
        else if c == '\\' { escaped = true; }
        else if c == '"' { in_string = !in_string; }
        else if !in_string && c == ':' { return Some(byte_pos); }
        byte_pos += c.len_utf8();
    }
    None
}



pub fn format_volume(vol: f32, muted: bool, unique_format: Option<String>, formats: &[String; 6], muted_format: &str) -> (String, bool)
{
    if muted { return (muted_format.to_string(), true); }
    if let Some(format_to_send) = unique_format 
    {
        let percent = ((vol * 100.0).round() as u32).to_string();
        return (format_to_send.replace("{}", &percent), false); 
    };
    (apply_format(vol, formats), false)
}
 


pub fn intern_string(s: String) -> &'static str
{
    let mut guard = INTERNED_STRINGS.lock().unwrap_or_else(|p| p.into_inner());
    let set = guard.get_or_insert_with(HashSet::new);

    if let Some(&existing) = set.iter().find(|&&interned| interned == s.as_str())
    {
        return existing;
    }

    let leaked: &'static str = Box::leak(s.into_boxed_str());
    set.insert(leaked);
    leaked
}


pub fn apply_format(vol: f32, formats: &[String; 6]) -> String
{
    let thresholds = 
    [
        (0.000, &formats[0]),
        (0.240, &formats[1]),
        (0.490, &formats[2]),
        (0.900, &formats[3]),
        (1.009, &formats[4]),
        (9999.9, &formats[5]),
    ];
    let fmt = thresholds.iter().find(|&&(max, _)| vol <= max).map(|&(_, f)| f).unwrap_or(&formats[0]);
    let percent = ((vol * 100.0).round() as u32).to_string();
    fmt.replace("{}", &percent)
}



pub fn convert_text_to_rich_text<'a, Message: 'a>(text: &str) -> Rich<'a, (), Message> 
{
    let spans = segments_to_spans(parse_to_segments(text));
    rich_text(spans).align_y(Alignment::Center).align_x(Alignment::Center).center()
}



pub fn convert_text_to_rich_text_ellipsized<'a, Message: 'a>(text: &str, ellipsis: &str, limit: usize) -> Rich<'a, (), Message> 
{
    let segments = parse_to_segments(text);
    let ellipsized = ellipsize_segments(segments, ellipsis, limit);
    rich_text(segments_to_spans(ellipsized))
}



fn parse_to_segments(text: &str) -> Vec<Segment>
{
    let mut segments = Vec::new();
    match try_parse_tag(text)
    {
        Some((before, tag, rest)) =>
        {
            if !before.is_empty()
            {
                segments.push(Segment { text: before.to_string(), color: None });
            }
            match tag
            {
                Tag::Color(color, colored_text) =>
                {
                    segments.push(Segment { text: colored_text.to_string(), color: Some(color) });
                }
                Tag::Tuning(n) =>
                {
                    let hair_spaces = "\u{200A}".repeat(n.min(100) as usize);
                    segments.push(Segment { text: hair_spaces, color: None });
                }
            }
            if !rest.is_empty()
            {
                segments.extend(parse_to_segments(rest));
            }
        }
        None =>
        {
            if !text.is_empty()
            {
                segments.push(Segment { text: text.to_string(), color: None });
            }
        }
    }
    segments
}



fn ellipsize_segments(segments: Vec<Segment>, ellipsis: &str, limit: usize) -> Vec<Segment> 
{
    let total_visible: usize = segments.iter().map(|s| s.text.chars().count()).sum();
    if total_visible <= limit 
    {
        return segments;
    }

    let ellipsis_len = ellipsis.chars().count();

    if ellipsis_len >= limit
    {
        let truncated_ellipsis: String = ellipsis.chars().take(limit).collect();
        let color = segments.first().map(|s| s.color).unwrap_or_default();
        return vec![Segment { text: truncated_ellipsis, color }];
    }

    let mut budget    = limit - ellipsis_len;
    let mut result    = Vec::new();
    let mut truncated = false;

    for seg in segments 
    {
        if budget == 0 
        { 
            break; 
        }

        let char_count = seg.text.chars().count();

        if char_count <= budget 
        {
            budget -= char_count;
            result.push(seg);
        } 
        else 
        {
            let cut: String = seg.text.chars().take(budget).collect();
            result.push(Segment 
            {
                text:  format!("{}{}", cut, ellipsis),
                color: seg.color
            });
            budget    = 0;
            truncated = true;
        }
    }

    if !truncated && !result.is_empty() 
    {
        let last = result.last_mut().unwrap();
        last.text.push_str(ellipsis);
    }

    result
}



fn segments_to_spans(segments: Vec<Segment>) -> Vec<Span<'static>> 
{
    segments.into_iter().map(|seg| make_span_owned(seg.text, seg.color)).collect()
}



fn make_span_owned(text: String, color: Option<Color>) -> Span<'static> 
{
    match color 
    {
        Some(c) => span(text).color(c),
        None    => span(text)
    }
}


fn try_parse_tag<'a>(text: &'a str) -> Option<(&'a str, Tag<'a>, &'a str)>
{
    let bracket_start = text.find('[')?;
    let before        = &text[..bracket_start];
    let inside        = text[bracket_start + 1..].trim_start();

    if let Some(inside) = inside.strip_prefix("Tuning")
    {
        let inside = inside.trim_start().strip_prefix('=')?.trim_start();
        let (num_str, rest) = inside.split_once(']')?;
        let n = num_str.trim().parse::<u32>().ok()?;
        return Some((before, Tag::Tuning(n), rest));
    }

    let inside        = inside.strip_prefix("Color")?.trim_start();
    let inside        = inside.strip_prefix('=')?.trim_start();
    let (value, inside) = split_color_value(inside)?;
    let color         = parse_color_value(value)?;
    let inside        = inside.strip_prefix(',')?.trim_start();
    let inside        = inside.strip_prefix("String")?.trim_start();
    let inside        = inside.strip_prefix('=')?.trim_start();
    let (colored_text, rest) = split_tag_text(inside)?;
    Some((before, Tag::Color(color, colored_text), rest))
}



// Cuts the color value off the front of "<value>, String=...]".
// The value ends at the first comma that is not inside parentheses or brackets, so
// "(1, 2, 3)" and "RGB((1, 2, 3))" are kept whole. Returns (value, text starting at that comma).
fn split_color_value(s: &str) -> Option<(&str, &str)>
{
    let mut depth = 0i32;
    for (i, ch) in s.char_indices()
    {
        match ch
        {
            '(' | '[' => depth += 1,
            ')' | ']' if depth == 0 => return None,
            ')' | ']' => depth -= 1,
            ',' if depth == 0 => return Some((s[..i].trim_end(), &s[i..])),
            _ => {}
        }
    }
    None
}



// Cuts the text of a tag off the front of "<text>]rest".
// Text in double quotes ("Example") is taken as written, including spaces and ']' inside the quotes.
fn split_tag_text(s: &str) -> Option<(&str, &str)>
{
    if let Some(quoted) = s.strip_prefix('"') && let Some(end) = quoted.find('"') && let Some(rest) = quoted[end + 1..].trim_start().strip_prefix(']')
    {
        return Some((&quoted[..end], rest));
    }
    let (text, rest) = s.split_once(']')?;
    Some((text.trim_end(), rest))
}



fn strip_quotes(s: &str) -> &str
{
    let s = s.trim();
    for quote in ['"', '\'']
    {
        if let Some(inner) = s.strip_prefix(quote).and_then(|x| x.strip_suffix(quote))
        {
            return inner;
        }
    }
    s
}



// Removes one pair of surrounding ( ) or [ ]
fn unwrap_group(s: &str) -> &str
{
    let s = s.trim();
    for (open, close) in [('(', ')'), ('[', ']')]
    {
        if let Some(inner) = s.strip_prefix(open).and_then(|x| x.strip_suffix(close))
        {
            return inner;
        }
    }
    s
}



// Reads the color of a [Color=..., String=...] tag. Accepted, with or without surrounding quotes:
//   (R, G, B)               same as RGB((R, G, B))
//   RGB((R, G, B))          values 0-255
//   RGBA((R, G, B, A))      alpha 0-100, like in the config
//   HEX("RRGGBB")           also "RRGGBBAA", "#RRGGBB" and without the inner quotes
// The names are not case sensitive, and [ ] can be used instead of ( ) around the numbers.
fn parse_color_value(value: &str) -> Option<Color>
{
    let value = strip_quotes(value).trim();

    if let Some(numbers) = value.strip_prefix('(')
    {
        return parse_color(numbers.strip_suffix(')')?);
    }

    let (name, args) = value.split_once('(')?;
    let args = args.trim_end().strip_suffix(')')?.trim();
    match name.trim().to_ascii_lowercase().as_str()
    {
        "rgb"  => parse_color(unwrap_group(args)),
        "rgba" => parse_rgba(unwrap_group(args)),
        "hex"  => crate::helpers::color::hex_str_to_iced_color(strip_quotes(args)),
        _      => None
    }
}



fn parse_rgba(rgba_str: &str) -> Option<Color>
{
    let values: Vec<f32> = rgba_str.split(',').map(|v| v.trim().parse::<f32>()).collect::<Result<_, _>>().ok()?;
    match values.as_slice()
    {
        [r, g, b, a] => Some(Color::from_rgba8(*r as u8, *g as u8, *b as u8, a.clamp(0., 100.) / 100.)),
        _ => None
    }
}



fn parse_color(rgb_str: &str) -> Option<Color> 
{
    let values: Vec<f32> = rgb_str.split(',').map(|v| v.trim().parse::<f32>()).collect::<Result<_, _>>().ok()?;
    match values.as_slice() 
    {
        [r, g, b] => Some(Color::from_rgb8(*r as u8, *g as u8, *b as u8)),
        _=> None
    }
}



pub fn weight_from_str(s: &str) -> Weight 
{
    match s.to_lowercase().as_str() 
    {
        "thin"                              => Weight::Thin,
        "extra_light" | "extralight" | "ultralight" => Weight::ExtraLight,
        "light"                             => Weight::Light,
        "normal" | "regular"               => Weight::Normal,
        "medium"                            => Weight::Medium,
        "semibold" | "semi_bold"           => Weight::Semibold,
        "bold"                              => Weight::Bold,
        "extra_bold" | "extrabold" | "ultrabold" => Weight::ExtraBold,
        "black" | "heavy"                  => Weight::Black,
        _                                  => Weight::Normal
    }
}



pub fn ellipsize(ellipsis: &String, text: &str, limit: usize) -> String 
{
    if text.chars().count() <= limit 
    {
        text.to_owned()
    } 
    else 
    {
        format!("{}{}", text.chars().take(limit).collect::<String>(), ellipsis)
    }
}





// ============ TESTS ============
#[cfg(test)]
mod tests
{
    use super::*;
    use iced::Color;
 
 
    #[test]
    fn parse_color_valid_rgb()
    {
        let color = parse_color("255, 0, 128").unwrap();
        assert_eq!(color, Color::from_rgb8(255, 0, 128));
    }
 
    #[test]
    fn parse_color_with_extra_spaces()
    {
        let color = parse_color("  10 ,  20 ,  30 ").unwrap();
        assert_eq!(color, Color::from_rgb8(10, 20, 30));
    }
 
    #[test]
    fn parse_color_too_few_components_returns_none()
    {
        assert!(parse_color("255, 0").is_none());
    }
 
    #[test]
    fn parse_color_too_many_components_returns_none()
    {
        assert!(parse_color("255, 0, 0, 255").is_none());
    }
 
    #[test]
    fn parse_color_non_numeric_returns_none()
    {
        assert!(parse_color("red, green, blue").is_none());
    }
 
    #[test]
    fn parse_color_empty_returns_none()
    {
        assert!(parse_color("").is_none());
    }
 
 
    #[test]
    fn try_parse_tag_basic_unquoted()
    {
        let (before, tag, rest) = try_parse_tag("[Color=(0, 255, 0),String=world] rest").unwrap();
        assert_eq!(before, "");
        assert_eq!(rest, " rest");
        match tag
        {
            Tag::Color(color, text) =>
            {
                assert_eq!(color, Color::from_rgb8(0, 255, 0));
                assert_eq!(text, "world");
            }
            _ => panic!("expected Color tag")
        }
    }
 
    #[test]
    fn try_parse_tag_with_text_before_tag()
    {
        let (before, tag, rest) = try_parse_tag("prefix [Color=(0, 0, 255),String=blue] after").unwrap();
        assert_eq!(before, "prefix ");
        assert_eq!(rest, " after");
        match tag
        {
            Tag::Color(_, text) => assert_eq!(text, "blue"),
            _ => panic!("expected Color tag")
        }
    }
 
    #[test]
    fn try_parse_tag_with_spaces_inside_brackets()
    {
        let (_, tag, _) = try_parse_tag("[ Color = ( 255 , 128 , 0 ) , String =spaced ] after").unwrap();
        match tag
        {
            Tag::Color(color, text) =>
            {
                assert_eq!(color, Color::from_rgb8(255, 128, 0));
                assert_eq!(text, "spaced");
            }
            _ => panic!("expected Color tag")
        }
    }
 
    #[test]
    fn try_parse_tag_preserves_leading_spaces_in_rest()
    {
        let (_, _, rest) = try_parse_tag("[Color=(255,255,255),String=abc]   three spaces").unwrap();
        assert_eq!(rest, "   three spaces");
    }
 
    #[test]
    fn try_parse_tag_no_tag_returns_none()
    {
        assert!(try_parse_tag("just plain text").is_none());
    }
 
    #[test]
    fn try_parse_tag_malformed_no_closing_bracket_returns_none()
    {
        assert!(try_parse_tag("[Color=(255,0,0),String=abc").is_none());
    }
 
    #[test]
    fn try_parse_tag_bad_color_returns_none()
    {
        assert!(try_parse_tag("[Color=(red,green,blue),String=abc]").is_none());
    }

    #[test]
    fn try_parse_tag_only_colored_text_no_rest()
    {
        let (_, tag, rest) = try_parse_tag("[Color=(10,20,30),String=only]").unwrap();
        assert_eq!(rest, "");
        match tag
        {
            Tag::Color(color, text) =>
            {
                assert_eq!(color, Color::from_rgb8(10, 20, 30));
                assert_eq!(text, "only");
            }
            _ => panic!("expected Color tag")
        }
    }
 
    #[test]
    fn try_parse_tag_empty_colored_string()
    {
        let (_, tag, rest) = try_parse_tag("[Color=(1,2,3),String=] tail").unwrap();
        assert_eq!(rest, " tail");
        match tag
        {
            Tag::Color(_, text) => assert_eq!(text, ""),
            _ => panic!("expected Color tag")
        }
    }
 
    #[test]
    fn try_parse_tag_wrong_keyword_returns_none()
    {
        assert!(try_parse_tag("[colour=(255,0,0),String=abc]").is_none());
    }
 
    #[test]
    fn try_parse_tag_missing_comma_between_rgb_and_string_returns_none()
    {
        assert!(try_parse_tag("[Color=(255,0,0) String=abc]").is_none());
    }


    // ---- ColorType syntax inside [Color=..., String=...] ----

    fn tag_color(input: &str) -> Option<(Color, String)>
    {
        match try_parse_tag(input)
        {
            Some((_, Tag::Color(c, text), _)) => Some((c, text.to_string())),
            _ => None
        }
    }

    #[test]
    fn tag_rgb_color_type()
    {
        let (c, t) = tag_color("[Color=RGB((120, 174, 237)), String=hi]").unwrap();
        assert_eq!(c, Color::from_rgb8(120, 174, 237));
        assert_eq!(t, "hi");
    }

    #[test]
    fn tag_rgb_color_type_with_square_brackets_inside()
    {
        let (c, _) = tag_color("[Color=RGB([1, 2, 3]), String=x]").unwrap();
        assert_eq!(c, Color::from_rgb8(1, 2, 3));
    }

    #[test]
    fn tag_rgb_color_type_lowercase_name()
    {
        let (c, _) = tag_color("[Color=rgb((9, 8, 7)), String=x]").unwrap();
        assert_eq!(c, Color::from_rgb8(9, 8, 7));
    }

    #[test]
    fn tag_rgba_color_type_alpha_is_percent()
    {
        let (c, _) = tag_color("[Color=RGBA((255, 0, 0, 50)), String=x]").unwrap();
        assert_eq!(c, Color::from_rgba8(255, 0, 0, 0.5));
    }

    #[test]
    fn tag_rgba_alpha_is_clamped()
    {
        let (c, _) = tag_color("[Color=RGBA((255, 0, 0, 500)), String=x]").unwrap();
        assert_eq!(c, Color::from_rgba8(255, 0, 0, 1.0));
    }

    #[test]
    fn tag_rgba_needs_four_numbers()
    {
        assert!(tag_color("[Color=RGBA((255, 0, 0)), String=x]").is_none());
    }

    #[test]
    fn tag_rgb_color_type_needs_three_numbers()
    {
        assert!(tag_color("[Color=RGB((255, 0, 0, 5)), String=x]").is_none());
    }

    #[test]
    fn tag_hex_with_quotes()
    {
        let (c, _) = tag_color("[Color=HEX(\"1a2b3c\"), String=x]").unwrap();
        assert_eq!(c, Color::from_rgb8(0x1a, 0x2b, 0x3c));
    }

    #[test]
    fn tag_hex_with_hash_and_without_quotes()
    {
        let (c, _) = tag_color("[Color=HEX(#ff0000), String=x]").unwrap();
        assert_eq!(c, Color::from_rgb8(255, 0, 0));
    }

    #[test]
    fn tag_hex_8_digits_has_alpha()
    {
        let (c, _) = tag_color("[Color=HEX(\"ff000080\"), String=x]").unwrap();
        assert_eq!(c, Color::from_rgba8(255, 0, 0, 128. / 255.));
    }

    #[test]
    fn tag_hex_invalid_returns_none()
    {
        assert!(tag_color("[Color=HEX(\"nothex\"), String=x]").is_none());
        assert!(tag_color("[Color=HEX(\"12345\"), String=x]").is_none());
        assert!(tag_color("[Color=HEX(\"ééé\"), String=x]").is_none());
    }

    #[test]
    fn tag_unknown_color_type_returns_none()
    {
        assert!(tag_color("[Color=HSL((1, 2, 3)), String=x]").is_none());
    }

    #[test]
    fn tag_color_type_missing_comma_returns_none()
    {
        assert!(tag_color("[Color=RGB((1, 2, 3)) String=x]").is_none());
    }

    #[test]
    fn tag_color_type_unbalanced_parenthesis_returns_none()
    {
        assert!(tag_color("[Color=RGB((1, 2, 3), String=x]").is_none());
    }

    // ---- quoted values ----

    #[test]
    fn tag_quoted_rgb_tuple_is_read_as_rgb()
    {
        let (c, t) = tag_color("[Color=\"(1, 2, 3)\", String=\"Example\"]").unwrap();
        assert_eq!(c, Color::from_rgb8(1, 2, 3));
        assert_eq!(t, "Example");
    }

    #[test]
    fn tag_quoted_color_type_is_read()
    {
        let (c, _) = tag_color("[Color=\"RGB((4, 5, 6))\", String=x]").unwrap();
        assert_eq!(c, Color::from_rgb8(4, 5, 6));
        let (c, _) = tag_color("[Color=\"HEX(#0a0b0c)\", String=x]").unwrap();
        assert_eq!(c, Color::from_rgb8(10, 11, 12));
    }

    #[test]
    fn tag_single_quoted_color_is_read()
    {
        let (c, _) = tag_color("[Color='(7, 8, 9)', String=x]").unwrap();
        assert_eq!(c, Color::from_rgb8(7, 8, 9));
    }

    #[test]
    fn tag_quoted_text_keeps_inner_spaces_and_closing_bracket()
    {
        let (_, t) = tag_color("[Color=(1, 2, 3), String=\" a]b \"]").unwrap();
        assert_eq!(t, " a]b ");
    }

    #[test]
    fn tag_quoted_text_followed_by_rest()
    {
        let (_, tag, rest) = try_parse_tag("[Color=(1, 2, 3), String=\"Example\"] 50%").unwrap();
        assert!(matches!(tag, Tag::Color(_, "Example")));
        assert_eq!(rest, " 50%");
    }

    #[test]
    fn tag_unclosed_quote_falls_back_to_plain_text()
    {
        let (_, t) = tag_color("[Color=(1, 2, 3), String=\"abc]").unwrap();
        assert_eq!(t, "\"abc");
    }

    #[test]
    fn tag_old_syntax_still_works()
    {
        let (c, t) = tag_color("[Color=(120, 174, 237), String=󰥔]").unwrap();
        assert_eq!(c, Color::from_rgb8(120, 174, 237));
        assert_eq!(t, "󰥔");
    }

    #[test]
    fn two_tags_with_different_color_types_are_both_parsed()
    {
        let segments = parse_to_segments("[Color=RGB((255,0,0)), String=a][Color=\"(0,255,0)\", String=\"b\"][Color=HEX(\"0000ff\"), String=c]");
        assert_eq!(segments.len(), 3);
        assert_eq!(segments[0].color, Some(Color::from_rgb8(255, 0, 0)));
        assert_eq!(segments[1].color, Some(Color::from_rgb8(0, 255, 0)));
        assert_eq!(segments[1].text, "b");
        assert_eq!(segments[2].color, Some(Color::from_rgb8(0, 0, 255)));
    }

    #[test]
    fn full_pipeline_new_syntax_does_not_panic()
    {
        let _ = convert_text_to_rich_text::<()>("[Color=RGBA((1,2,3,40)), String=\"x\"] [Color=HEX(\"ffffff\"), String=y]");
    }

    #[test]
    fn try_parse_tag_tuning_basic()
    {
        let (before, tag, rest) = try_parse_tag("text[Tuning=3]after").unwrap();
        assert_eq!(before, "text");
        assert_eq!(rest, "after");
        match tag
        {
            Tag::Tuning(n) => assert_eq!(n, 3),
            _ => panic!("expected Tuning tag")
        }
    }

    #[test]
    fn try_parse_tag_tuning_zero()
    {
        let (_, tag, _) = try_parse_tag("[Tuning=0]").unwrap();
        match tag
        {
            Tag::Tuning(n) => assert_eq!(n, 0),
            _ => panic!("expected Tuning tag")
        }
    }

    #[test]
    fn try_parse_tag_tuning_no_closing_bracket_returns_none()
    {
        assert!(try_parse_tag("[Tuning=3").is_none());
    }

    #[test]
    fn try_parse_tag_tuning_non_numeric_returns_none()
    {
        assert!(try_parse_tag("[Tuning=abc]").is_none());
    }

    #[test]
    fn tuning_produces_correct_number_of_hair_spaces()
    {
        let segments = parse_to_segments("[Tuning=4]");
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].text.chars().count(), 4);
        assert!(segments[0].text.chars().all(|c| c == '\u{200A}'));
    }

    #[test]
    fn tuning_zero_produces_empty_segment()
    {
        let segments = parse_to_segments("[Tuning=0]");
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].text, "");
    }

 
    #[test]
    fn two_consecutive_color_tags_both_parsed()
    {
        let input = "[Color=(255,0,0),String=red][Color=(0,255,0),String=green]";

        let (before1, tag1, rest1) = try_parse_tag(input).unwrap();
        assert_eq!(before1, "");
        match tag1
        {
            Tag::Color(c, t) => { assert_eq!(c, Color::from_rgb8(255, 0, 0)); assert_eq!(t, "red"); }
            _ => panic!("expected Color tag")
        }

        let (before2, tag2, rest2) = try_parse_tag(rest1).unwrap();
        assert_eq!(before2, "");
        assert_eq!(rest2, "");
        match tag2
        {
            Tag::Color(c, t) => { assert_eq!(c, Color::from_rgb8(0, 255, 0)); assert_eq!(t, "green"); }
            _ => panic!("expected Color tag")
        }
    }

 
    #[test]
    fn ellipsize_short_text_unchanged()
    {
        let result = ellipsize(&"...".to_string(), "hello", 10);
        assert_eq!(result, "hello");
    }
 
    #[test]
    fn ellipsize_exact_limit_unchanged()
    {
        let result = ellipsize(&"...".to_string(), "hello", 5);
        assert_eq!(result, "hello");
    }
 
    #[test]
    fn ellipsize_over_limit_truncates_and_appends()
    {
        let result = ellipsize(&"...".to_string(), "hello world", 5);
        assert_eq!(result, "hello...");
    }
 
    #[test]
    fn ellipsize_custom_ellipsis()
    {
        let result = ellipsize(&"~".to_string(), "abcdef", 3);
        assert_eq!(result, "abc~");
    }
 
    #[test]
    fn ellipsize_empty_text()
    {
        let result = ellipsize(&"...".to_string(), "", 5);
        assert_eq!(result, "");
    }
 
    #[test]
    fn ellipsize_unicode_counts_chars_not_bytes()
    {
        let result = ellipsize(&"...".to_string(), "héllo", 5);
        assert_eq!(result, "héllo");
    }

    #[test]
    fn ellipsize_limit_zero_appends_ellipsis_immediately()
    {
        let result = ellipsize(&"...".to_string(), "hello", 0);
        assert_eq!(result, "...");
    }
 
    #[test]
    fn ellipsize_empty_ellipsis_string()
    {
        let result = ellipsize(&String::new(), "abcdef", 3);
        assert_eq!(result, "abc");
    }
 
 
    #[test]
    fn weight_from_str_known_values()
    {
        use iced::font::Weight;
        assert_eq!(weight_from_str("bold"),       Weight::Bold);
        assert_eq!(weight_from_str("thin"),       Weight::Thin);
        assert_eq!(weight_from_str("light"),      Weight::Light);
        assert_eq!(weight_from_str("medium"),     Weight::Medium);
        assert_eq!(weight_from_str("semibold"),   Weight::Semibold);
        assert_eq!(weight_from_str("semi_bold"),  Weight::Semibold);
        assert_eq!(weight_from_str("extrabold"),  Weight::ExtraBold);
        assert_eq!(weight_from_str("black"),      Weight::Black);
        assert_eq!(weight_from_str("heavy"),      Weight::Black);
        assert_eq!(weight_from_str("normal"),     Weight::Normal);
        assert_eq!(weight_from_str("regular"),    Weight::Normal);
    }
 
    #[test]
    fn weight_from_str_case_insensitive()
    {
        use iced::font::Weight;
        assert_eq!(weight_from_str("BOLD"),   Weight::Bold);
        assert_eq!(weight_from_str("Bold"),   Weight::Bold);
        assert_eq!(weight_from_str("THIN"),   Weight::Thin);
    }
 
    #[test]
    fn weight_from_str_unknown_falls_back_to_normal()
    {
        use iced::font::Weight;
        assert_eq!(weight_from_str("garbage"), Weight::Normal);
        assert_eq!(weight_from_str(""),         Weight::Normal);
    }

 
    #[test]
    fn full_pipeline_plain_text_does_not_panic()
    {
        let _ = convert_text_to_rich_text::<()>("plain text no tags");
    }
     
    #[test]
    fn full_pipeline_single_color_tag_does_not_panic()
    {
        let _ = convert_text_to_rich_text::<()>("[Color=(255,0,0),String=red] rest");
    }

    #[test]
    fn full_pipeline_tuning_tag_does_not_panic()
    {
        let _ = convert_text_to_rich_text::<()>("text[Tuning=3]more text");
    }
     
    #[test]
    fn full_pipeline_multiple_tags_does_not_panic()
    {
        let _ = convert_text_to_rich_text::<()>("[Color=(255,0,0),String=red][Tuning=2][Color=(0,255,0),String=green]");
    }
     
    #[test]
    fn full_pipeline_malformed_tag_falls_back_to_plain()
    {
        let _ = convert_text_to_rich_text::<()>("[Color=(bad),String=abc] rest");
    }
     
    #[test]
    fn full_pipeline_empty_string_does_not_panic()
    {
        let _ = convert_text_to_rich_text::<()>("");
    }
     
    #[test]
    fn full_pipeline_deeply_nested_tags_does_not_panic()
    {
        let mut input = String::new();
        for i in 0..20
        {
            input.push_str(&format!("[Color=({i},{i},{i}),String=tag{i}][Tuning=1]"));
        }
        let _ = convert_text_to_rich_text::<()>(&input);
    }

    // ============ normalize_item ============

    #[test]
    fn normalize_item_with_pipe_returns_unchanged()
    {
        assert_eq!(normalize_item("org.kde.StatusNotifier|/path"), "org.kde.StatusNotifier|/path");
    }

    #[test]
    fn normalize_item_with_slash_but_no_pipe_adds_pipe()
    {
        let result = normalize_item("org.kde.StatusNotifier/StatusNotifierItem");
        assert_eq!(result, "org.kde.StatusNotifier|/StatusNotifierItem");
    }

    #[test]
    fn normalize_item_without_slash_or_pipe_appends_default_path()
    {
        let result = normalize_item("org.kde.StatusNotifier");
        assert_eq!(result, "org.kde.StatusNotifier|/StatusNotifierItem");
    }

    #[test]
    fn normalize_item_empty_string_appends_default_path()
    {
        let result = normalize_item("");
        assert_eq!(result, "|/StatusNotifierItem");
    }

    #[test]
    fn normalize_item_slash_at_start_treated_as_slash()
    {
        let result = normalize_item("/something");
        assert_eq!(result, "|/something");
    }

    #[test]
    fn normalize_item_multiple_pipes_keeps_as_is()
    {
        let result = normalize_item("a|b|c");
        assert_eq!(result, "a|b|c");
    }

    #[test]
    fn normalize_item_slash_and_pipe_both_present_returns_unchanged()
    {
        let result = normalize_item("a/b|c");
        assert_eq!(result, "a/b|c");
    }

    // ============ find_field_colon ============

    #[test]
    fn find_field_colon_simple_key_value_returns_colon_position()
    {
        let result = find_field_colon("key: value");
        assert_eq!(result, Some(3));
    }

    #[test]
    fn find_field_colon_no_colon_returns_none()
    {
        assert!(find_field_colon("no colon here").is_none());
    }

    #[test]
    fn find_field_colon_colon_inside_string_is_ignored()
    {
        let result = find_field_colon(r#""key:inner": value"#);
        assert!(result.is_some());
        let pos = result.unwrap();
        let (_, after) = r#""key:inner": value"#.split_at(pos);
        assert!(after.starts_with(':'));
    }

    #[test]
    fn find_field_colon_escaped_quote_inside_string_does_not_break_state()
    {
        let result = find_field_colon(r#""es\"caped": val"#);
        assert!(result.is_some());
    }

    #[test]
    fn find_field_colon_empty_string_returns_none()
    {
        assert!(find_field_colon("").is_none());
    }

    #[test]
    fn find_field_colon_colon_at_start_returns_zero()
    {
        assert_eq!(find_field_colon(":value"), Some(0));
    }

    #[test]
    fn find_field_colon_multiple_colons_returns_first_outside_string()
    {
        let result = find_field_colon("a:b:c");
        assert_eq!(result, Some(1));
    }

    #[test]
    fn find_field_colon_all_inside_string_returns_none()
    {
        let result = find_field_colon(r#""a:b:c""#);
        assert!(result.is_none());
    }

    // ============ format_volume ============

    #[test]
    fn format_volume_muted_returns_muted_format_and_true()
    {
        let formats = std::array::from_fn(|_| "{}%".to_string());
        let (text, muted) = format_volume(0.5, true, None, &formats, "MUTED");
        assert_eq!(text, "MUTED");
        assert!(muted);
    }

    #[test]
    fn format_volume_not_muted_uses_apply_format()
    {
        let formats = std::array::from_fn(|_| "vol:{}".to_string());
        let (text, muted) = format_volume(0.5, false, None, &formats, "MUTED");
        assert!(!muted);
        assert!(text.contains("50"));
    }

    #[test]
    fn format_volume_unique_format_overrides_formats_array()
    {
        let formats = std::array::from_fn(|_| "WRONG".to_string());
        let (text, muted) = format_volume(0.75, false, Some("UNIQUE:{}".to_string()), &formats, "MUTED");
        assert_eq!(text, "UNIQUE:75");
        assert!(!muted);
    }

    #[test]
    fn format_volume_muted_with_unique_format_still_returns_muted()
    {
        let formats = std::array::from_fn(|_| "x".to_string());
        let (text, is_muted) = format_volume(0.5, true, Some("UNIQUE:{}".to_string()), &formats, "SILENT");
        assert_eq!(text, "SILENT");
        assert!(is_muted);
    }

    #[test]
    fn format_volume_zero_volume_not_muted_returns_correct_percent()
    {
        let mut formats: [String; 6] = std::array::from_fn(|_| "?".to_string());
        formats[0] = "{}%".to_string();
        let (text, _) = format_volume(0.0, false, None, &formats, "MUTED");
        assert_eq!(text, "0%");
    }

    #[test]
    fn format_volume_100_percent_volume()
    {
        let mut formats: [String; 6] = std::array::from_fn(|_| "?".to_string());
        formats[4] = "{}%".to_string();
        let (text, _) = format_volume(1.0, false, None, &formats, "MUTED");
        assert_eq!(text, "100%");
    }

    // ============ apply_format ============

    #[test]
    fn apply_format_0_percent_uses_first_bucket()
    {
        let mut formats: [String; 6] = std::array::from_fn(|_| "?".to_string());
        formats[0] = "zero:{}".to_string();
        assert_eq!(apply_format(0.0, &formats), "zero:0");
    }

    #[test]
    fn apply_format_24_percent_uses_second_bucket()
    {
        let mut formats: [String; 6] = std::array::from_fn(|_| "?".to_string());
        formats[1] = "low:{}".to_string();
        assert_eq!(apply_format(0.24, &formats), "low:24");
    }

    #[test]
    fn apply_format_50_percent_uses_third_bucket()
    {
        let mut formats: [String; 6] = std::array::from_fn(|_| "?".to_string());
        formats[2] = "mid:{}".to_string();
        assert_eq!(apply_format(0.49, &formats), "mid:49");
    }

    #[test]
    fn apply_format_90_percent_uses_fourth_bucket()
    {
        let mut formats: [String; 6] = std::array::from_fn(|_| "?".to_string());
        formats[3] = "high:{}".to_string();
        assert_eq!(apply_format(0.9, &formats), "high:90");
    }

    #[test]
    fn apply_format_100_percent_uses_fifth_bucket()
    {
        let mut formats: [String; 6] = std::array::from_fn(|_| "?".to_string());
        formats[4] = "full:{}".to_string();
        assert_eq!(apply_format(1.0, &formats), "full:100");
    }

    #[test]
    fn apply_format_over_100_percent_uses_sixth_bucket()
    {
        let mut formats: [String; 6] = std::array::from_fn(|_| "?".to_string());
        formats[5] = "over:{}".to_string();
        assert_eq!(apply_format(1.5, &formats), "over:150");
    }

    #[test]
    fn apply_format_placeholder_replaced_with_integer_percent()
    {
        let formats: [String; 6] = std::array::from_fn(|_| "{} percent".to_string());
        let result = apply_format(0.5, &formats);
        assert_eq!(result, "50 percent");
    }

    #[test]
    fn apply_format_no_placeholder_returns_format_string_unchanged()
    {
        let formats: [String; 6] = std::array::from_fn(|_| "NO_PLACEHOLDER".to_string());
        assert_eq!(apply_format(0.5, &formats), "NO_PLACEHOLDER");
    }

    #[test]
    fn apply_format_rounding_0_995_rounds_to_100()
    {
        let formats: [String; 6] = std::array::from_fn(|_| "{}".to_string());
        let result = apply_format(0.995, &formats);
        assert_eq!(result, "100");
    }

    // ============ intern_string ============

    #[test]
    fn intern_string_same_value_returns_same_pointer()
    {
        let a = intern_string("hello_intern_test".to_string());
        let b = intern_string("hello_intern_test".to_string());
        assert_eq!(a, b);
        assert!(std::ptr::eq(a, b));
    }

    #[test]
    fn intern_string_different_values_differ()
    {
        let a = intern_string("intern_a_unique_xyz".to_string());
        let b = intern_string("intern_b_unique_xyz".to_string());
        assert_ne!(a, b);
    }

    #[test]
    fn intern_string_empty_string_is_internable()
    {
        let a = intern_string(String::new());
        let b = intern_string(String::new());
        assert!(std::ptr::eq(a, b));
    }

    #[test]
    fn intern_string_result_is_static_str()
    {
        let s: &'static str = intern_string("static_lifetime_test".to_string());
        assert_eq!(s, "static_lifetime_test");
    }
}
