// ============ IMPORTS ============
use std::{collections::HashSet, fs, path::{Path, PathBuf}};





// ============ CONSTS ============
const LINK_FIELD: &str = "link_config";





// ============ STRUCTS/ENUM'S ============
enum Section
{
    // A "( key: value, ... )" block, merged option by option
    Fields(Vec<(String, String)>),
    // Anything else (None, Some(..), etc), replaced as a whole
    Value(String)
}

struct ParsedFile
{
    attributes: Vec<String>,
    entries:    Vec<(String, String)>
}

pub struct LinkedConfig
{
    pub content: String,
    pub files:   Vec<PathBuf>,
    pub errors:  Vec<String>
}

pub type SanitizeType<'a> = &'a dyn Fn(&str) -> Result<String, (String, String)>;

struct Loader<'a>
{
    sanitize:   SanitizeType<'a>,
    visiting:   HashSet<PathBuf>,
    loaded:     HashSet<PathBuf>,
    attributes: Vec<String>,
    sections:   Vec<(String, Section)>,
    files:      Vec<PathBuf>,
    errors:     Vec<String>
}





// ============ FUNCTIONS ============
// Returns None when the main file doesn't use "link_config", so it can be loaded as usual.
// "sanitize" returns the content untouched if it's valid, or Err((recovered_content, error)).
pub fn resolve_links(main_path: &Path, main_content: &str, sanitize: SanitizeType) -> Option<LinkedConfig>
{
    let parsed = parse_file(main_content);
    let uses_links = match &parsed
    {
        Some(file) => file.entries.iter().any(|(k, _)| is_link_field(k)),
        // Broken file: still try to honour the links
        None => main_content.lines().any(|l| l.trim_start().starts_with(LINK_FIELD))
    };
    if !uses_links { return None; }

    let mut loader = Loader
    {
        sanitize,
        visiting:   HashSet::new(),
        loaded:     HashSet::new(),
        attributes: Vec::new(),
        sections:   Vec::new(),
        files:      Vec::new(),
        errors:     Vec::new()
    };
    loader.load(main_path, main_content);

    // The main file is not a "linked" file
    loader.files.retain(|f| f != main_path);

    Some(LinkedConfig
    {
        content: build_content(&loader.attributes, &loader.sections),
        files:   loader.files,
        errors:  loader.errors
    })
}



impl Loader<'_>
{
    fn load(&mut self, path: &Path, content: &str)
    {
        let key = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        if self.loaded.contains(&key) { return; }
        if !self.visiting.insert(key.clone())
        {
            self.errors.push(format!("{}: circular link_config, ignoring", path.display()));
            return;
        }

        // Links are read from the original text, so a bad option elsewhere doesn't lose them
        let mut links = parse_file(content).and_then(|f| find_links(&f));

        let clean = match (self.sanitize)(content)
        {
            Ok(clean) => clean,
            Err((recovered, err)) =>
            {
                self.errors.push(format!("{}: {err}", path.display()));
                recovered
            }
        };

        let parsed = parse_file(&clean);
        if links.is_none() { links = parsed.as_ref().and_then(find_links); }

        match links
        {
            Some(Ok(links)) =>
            {
                let base = path.parent().unwrap_or(Path::new(""));
                for link in links
                {
                    let link_path = resolve_path(base, &link);
                    if !self.files.contains(&link_path) { self.files.push(link_path.clone()); }
                    match fs::read_to_string(&link_path)
                    {
                        Ok(linked) => self.load(&link_path, &linked),
                        Err(err)   => self.errors.push(format!("{}: {err}", link_path.display()))
                    }
                }
            }
            Some(Err(err)) => self.errors.push(format!("{}: {err}", path.display())),
            None => {}
        }

        // Merged after its own links, so this file overrides them
        if let Some(file) = parsed { self.merge(file); }

        self.visiting.remove(&key);
        self.loaded.insert(key);
    }



    fn merge(&mut self, file: ParsedFile)
    {
        for attribute in file.attributes
        {
            if !self.attributes.contains(&attribute) { self.attributes.push(attribute); }
        }

        for (name, value) in file.entries
        {
            if is_link_field(&name) { continue; }

            let new = match struct_fields(&value)
            {
                Some(fields) => Section::Fields(fields),
                None => Section::Value(value)
            };

            match self.sections.iter_mut().find(|(n, _)| *n == name)
            {
                Some((_, old)) => match (old, new)
                {
                    (Section::Fields(old_fields), Section::Fields(new_fields)) =>
                    {
                        for (key, value) in new_fields
                        {
                            match old_fields.iter_mut().find(|(k, _)| *k == key)
                            {
                                Some(field) => field.1 = value,
                                None => old_fields.push((key, value))
                            }
                        }
                    }
                    (old, new) => *old = new
                },
                None => self.sections.push((name, new))
            }
        }
    }
}



fn is_link_field(name: &str) -> bool { name == LINK_FIELD }



// Accepts ["a", "b"], ("a", "b") or "a"
fn find_links(file: &ParsedFile) -> Option<Result<Vec<String>, String>>
{
    let (_, value) = file.entries.iter().find(|(k, _)| is_link_field(k))?;
    let inner = value.strip_prefix('[').and_then(|v| v.strip_suffix(']'))
        .or_else(|| value.strip_prefix('(').and_then(|v| v.strip_suffix(')')))
        .unwrap_or(value);

    Some(split_top_level(inner)
        .iter()
        .map(|item| ron::from_str::<String>(item).map_err(|_| format!("invalid path in {LINK_FIELD}: {item}")))
        .collect())
}



fn resolve_path(base: &Path, link: &str) -> PathBuf
{
    if let Some(rest) = link.strip_prefix("~/") && let Some(home_dir) = home::home_dir()
    {
        return home_dir.join(rest);
    }
    // join() keeps absolute links as they are
    base.join(link)
}



fn parse_file(content: &str) -> Option<ParsedFile>
{
    let clean = strip_comments(content);
    let mut rest = clean.trim();
    let mut attributes = Vec::new();

    while rest.starts_with("#!")
    {
        let end = rest.find(']')?;
        attributes.push(rest[..=end].to_string());
        rest = rest[end + 1..].trim_start();
    }

    let open = rest.find('(')?;
    // Only an optional struct name may come before the "("
    if !rest[..open].trim().chars().all(|c| c.is_alphanumeric() || c == '_') { return None; }
    let body = rest[open..].strip_prefix('(')?.strip_suffix(')')?;

    let entries = split_top_level(body)
        .into_iter()
        .map(|entry| match entry.split_once(':')
        {
            Some((name, value)) => (name.trim().to_string(), value.trim().to_string()),
            None => (entry, String::new())
        })
        .filter(|(_, value)| !value.is_empty())
        .collect();

    Some(ParsedFile { attributes, entries })
}



fn struct_fields(value: &str) -> Option<Vec<(String, String)>>
{
    let body = value.strip_prefix('(')?.strip_suffix(')')?;
    split_top_level(body)
        .into_iter()
        .map(|entry|
        {
            let (name, value) = entry.split_once(':')?;
            let name = name.trim();
            if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '_') { return None; }
            Some((name.to_string(), value.trim().to_string()))
        })
        .collect()
}



// Length in bytes of the string or char literal starting at "start", if there is one
fn literal_len(text: &str, start: usize) -> Option<usize>
{
    let rest = &text[start..];
    let bytes = rest.as_bytes();

    if bytes[0] == b'r' && !text[..start].ends_with(|c: char| c.is_alphanumeric() || c == '_')
    {
        let hashes = rest[1..].bytes().take_while(|b| *b == b'#').count();
        if bytes.get(1 + hashes) == Some(&b'"')
        {
            let open = hashes + 2;
            let close = format!("\"{}", "#".repeat(hashes));
            return Some(rest[open..].find(&close).map_or(rest.len(), |i| open + i + close.len()));
        }
    }

    if bytes[0] != b'"' && bytes[0] != b'\'' { return None; }

    let mut escaped = false;
    for (i, c) in rest.char_indices().skip(1)
    {
        if escaped { escaped = false; }
        else if c == '\\' { escaped = true; }
        else if c as u32 == bytes[0] as u32 { return Some(i + 1); }
    }
    Some(rest.len())
}



fn strip_comments(content: &str) -> String
{
    let mut out = String::with_capacity(content.len());
    let mut i = 0;

    while i < content.len()
    {
        let rest = &content[i..];
        if let Some(len) = literal_len(content, i)
        {
            out.push_str(&rest[..len]);
            i += len;
        }
        else if rest.starts_with("//")
        {
            i += rest.find('\n').unwrap_or(rest.len());
        }
        else if rest.starts_with("/*")
        {
            // RON block comments can be nested
            let mut depth = 0;
            while i < content.len()
            {
                let rest = &content[i..];
                if rest.starts_with("/*") { depth += 1; i += 2; }
                else if rest.starts_with("*/") { depth -= 1; i += 2; }
                else { i += rest.chars().next().map_or(1, char::len_utf8); }
                if depth == 0 { break; }
            }
            out.push(' ');
        }
        else
        {
            let Some(c) = rest.chars().next() else { break };
            out.push(c);
            i += c.len_utf8();
        }
    }

    out
}



// Splits comment free RON on the commas that aren't nested or quoted
fn split_top_level(body: &str) -> Vec<String>
{
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut last = 0;
    let mut i = 0;

    while i < body.len()
    {
        if let Some(len) = literal_len(body, i) { i += len; continue; }
        let Some(c) = body[i..].chars().next() else { break };
        match c
        {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => { parts.push(&body[last..i]); last = i + 1; }
            _ => {}
        }
        i += c.len_utf8();
    }
    parts.push(&body[last..]);

    parts.into_iter().map(str::trim).filter(|p| !p.is_empty()).map(str::to_string).collect()
}



fn build_content(attributes: &[String], sections: &[(String, Section)]) -> String
{
    let mut out = String::new();
    for attribute in attributes
    {
        out.push_str(attribute);
        out.push('\n');
    }

    out.push_str("(\n");
    for (name, section) in sections
    {
        match section
        {
            Section::Value(value) => out.push_str(&format!("{name}: {value},\n")),
            Section::Fields(fields) =>
            {
                out.push_str(&format!("{name}: (\n"));
                for (key, value) in fields
                {
                    out.push_str(&format!("{key}: {value},\n"));
                }
                out.push_str("),\n");
            }
        }
    }
    out.push(')');
    out
}





// ============ TESTS ============
#[cfg(test)]
mod tests
{
    use super::*;
    use crate::ron::{read_ron_config, BarConfig};
    use tempfile::TempDir;



    fn write(dir: &TempDir, name: &str, content: &str) -> PathBuf
    {
        let path = dir.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, content).unwrap();
        path
    }



    fn load(path: &Path) -> (BarConfig, bool, String)
    {
        let (config, _, _, (failed, warning)) = read_ron_config(Some(path.to_string_lossy().into_owned()));
        (config, failed, warning)
    }



    #[test]
    fn merges_per_option_and_main_file_wins()
    {
        let dir = TempDir::new().unwrap();
        write(&dir, "a.ron", r#"(general: (ellipsis_text: "a", floating_space: 3, bar_side_spaces_size: 1))"#);
        write(&dir, "folder/b.ron", r#"(general: (bar_side_spaces_size: 2), tray: (tray_icon_size: 33))"#);
        let main = write(&dir, "config.ron", r#"(
            link_config: ["a.ron", "folder/b.ron"], // relative to this file
            general: (ellipsis_text: "main"),
        )"#);

        let (config, failed, warning) = load(&main);
        assert!(!failed, "{warning}");
        assert_eq!(config.general.ellipsis_text, "main");
        assert_eq!(config.general.floating_space, 3);
        assert_eq!(config.general.bar_side_spaces_size, 2);
        assert_eq!(config.tray.tray_icon_size, 33);
        assert_eq!(config.linked_files.len(), 2);
    }



    #[test]
    fn accepts_parentheses_absolute_paths_and_nesting()
    {
        let dir = TempDir::new().unwrap();
        write(&dir, "sub/inner.ron", "(general: (floating_space: 7))");
        let outer = write(&dir, "sub/outer.ron", r#"(link_config: ["inner.ron"])"#);
        let main = write(&dir, "config.ron", &format!("(link_config: ({:?}))", outer));

        let (config, failed, warning) = load(&main);
        assert!(!failed, "{warning}");
        assert_eq!(config.general.floating_space, 7);
    }



    #[test]
    fn missing_link_warns_and_keeps_the_rest()
    {
        let dir = TempDir::new().unwrap();
        let main = write(&dir, "config.ron", r#"(link_config: ["nope.ron"], general: (floating_space: 4))"#);

        let (config, failed, warning) = load(&main);
        assert!(failed);
        assert!(warning.contains("nope.ron"));
        assert_eq!(config.general.floating_space, 4);
        // Still listed, so creating it triggers a reload
        assert_eq!(config.linked_files, vec![dir.path().join("nope.ron")]);
    }



    #[test]
    fn bad_value_in_linked_file_does_not_affect_other_files()
    {
        let dir = TempDir::new().unwrap();
        write(&dir, "a.ron", r#"(general: (floating_space: "oops"))"#);
        write(&dir, "b.ron", "(tray: (tray_icon_size: 33))");
        let main = write(&dir, "config.ron", r#"(link_config: ["a.ron", "b.ron"], general: (bar_side_spaces_size: 5))"#);

        let (config, failed, warning) = load(&main);
        assert!(failed);
        assert!(warning.contains("a.ron"));
        assert_eq!(config.general.bar_side_spaces_size, 5);
        assert_eq!(config.tray.tray_icon_size, 33);
    }



    #[test]
    fn circular_links_do_not_loop()
    {
        let dir = TempDir::new().unwrap();
        write(&dir, "a.ron", r#"(link_config: ["config.ron"], general: (floating_space: 2))"#);
        let main = write(&dir, "config.ron", r#"(link_config: ["a.ron"])"#);

        let (config, failed, warning) = load(&main);
        assert!(failed);
        assert!(warning.contains("circular"));
        assert_eq!(config.general.floating_space, 2);
    }



    #[test]
    fn comments_and_strings_do_not_confuse_the_splitter()
    {
        let file = parse_file("/* a, ( */ (a: \"x, // )\", // ), (\n b: r#\"\"),\"#, c: ')')").unwrap();
        let names: Vec<&str> = file.entries.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(names, ["a", "b", "c"]);
    }



    #[test]
    fn every_theme_survives_being_linked()
    {
        let themes = Path::new(env!("CARGO_MANIFEST_DIR")).join("themes");
        for theme in fs::read_dir(themes).unwrap().flatten()
        {
            let path = theme.path().join("config.ron");
            if !path.exists() { continue; }

            let dir = TempDir::new().unwrap();
            let main = write(&dir, "config.ron", &format!("(link_config: [{:?}])", path));
            let (linked, ..) = load(&main);
            let (direct, ..) = load(&path);

            let mut linked = linked;
            linked.linked_files.clear();
            assert_eq!(format!("{linked:?}"), format!("{direct:?}"), "{}", path.display());
        }
    }
}
