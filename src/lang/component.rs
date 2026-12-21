//! Vue, Svelte and Astro components: finds the scripts of a component file.
//! A script is JavaScript or TypeScript, and `ecmascript` reads it. Only the
//! boundaries of the scripts are looked for; the template is not parsed.

use std::path::Path;

use oxc_span::SourceType;

/// One script of a component file, or a whole JavaScript or TypeScript file.
pub struct Script<'a> {
    pub text: &'a str,
    /// Where the script starts in its file, in bytes.
    pub offset: u32,
    pub source_type: SourceType,
    /// What the script exports is an export of the file. Not so for the
    /// script that runs once per instance in Svelte, where `export let`
    /// declares a property, nor for a script Astro sends to the browser.
    pub exports: bool,
    /// A `return` may stand outside a function (Astro's frontmatter).
    pub top_level_return: bool,
}

#[derive(Default)]
pub struct Component<'a> {
    pub scripts: Vec<Script<'a>>,
    /// The files that script tags load (`<script src="./x.ts">`), each with
    /// the offset of its tag.
    pub sources: Vec<(&'a str, u32)>,
    /// Exported names that the framework reads itself, so that no import
    /// names them: `Props` in Astro.
    pub read_by_framework: &'static [&'static str],
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Vue,
    Svelte,
    Astro,
}

/// The scripts of a component file; `None` when the path is not one.
pub fn read<'a>(path: &Path, text: &'a str) -> Option<Component<'a>> {
    let kind = match path.extension()?.to_str()? {
        "vue" => Kind::Vue,
        "svelte" => Kind::Svelte,
        "astro" => Kind::Astro,
        _ => return None,
    };
    let mut component = Component::default();
    let mut at = 0;
    if kind == Kind::Astro {
        component.read_by_framework = &["Props"];
        // The frontmatter: the code between two `---` lines at the top.
        let start = text.len() - text.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}').len();
        if let Some(body) = text[start..].strip_prefix("---") {
            let end = body.find("\n---").map_or(text.len(), |length| start + 3 + length + 1);
            component.scripts.push(Script {
                text: &text[start + 3..end],
                offset: (start + 3) as u32,
                source_type: SourceType::ts(),
                exports: true,
                top_level_return: true,
            });
            at = end;
        }
    }
    while let Some(open) = text[at..].find("<script") {
        let open = at + open;
        // A script tag inside an HTML comment is not a script.
        if let Some(comment) = text[at..open].find("<!--") {
            let comment = at + comment;
            // Without an end it is no comment, only the four characters.
            at = text[comment..].find("-->").map_or(comment + 4, |end| comment + end + 3);
            continue;
        }
        let tag = open + "<script".len();
        // `<scripts>` is another element.
        if !text[tag..].starts_with(|c: char| c.is_ascii_whitespace() || c == '>' || c == '/') {
            at = tag;
            continue;
        }
        let (attributes, length, closed) = attributes(&text[tag..]);
        let start = tag + length;
        let end = if closed { start } else { text[start..].find("</script").map_or(text.len(), |end| start + end) };
        at = end;
        let value = |name: &str| attributes.iter().find(|(found, _)| *found == name).map(|(_, value)| *value);
        // Astro leaves a script with any attribute but `src` as it is, for
        // the browser: its imports are not imports of files of the project.
        if kind == Kind::Astro && attributes.iter().any(|(name, _)| *name != "src") {
            continue;
        }
        // JSON or a template in a script tag is not code.
        if value("type").is_some_and(|kind| !matches!(kind, "module" | "text/javascript" | "text/typescript")) {
            continue;
        }
        if let Some(source) = value("src") {
            // Any other source is a URL or a public file. Svelte has no such tag of its own.
            if kind != Kind::Svelte && source.starts_with('.') {
                component.sources.push((source, open as u32));
            }
            continue;
        }
        component.scripts.push(Script {
            text: &text[start..end],
            offset: start as u32,
            source_type: match (kind, value("lang")) {
                (Kind::Astro, _) | (_, Some("ts" | "typescript")) => SourceType::ts(),
                _ if value("type") == Some("text/typescript") => SourceType::ts(),
                (_, Some("tsx")) => SourceType::tsx(),
                (_, Some("jsx")) => SourceType::jsx(),
                _ => SourceType::mjs(),
            },
            exports: match kind {
                Kind::Vue => true,
                Kind::Svelte => value("module").is_some() || value("context") == Some("module"),
                Kind::Astro => false,
            },
            top_level_return: false,
        });
    }
    Some(component)
}

/// The attributes of a tag, read from just behind its name: `(name, value)`
/// pairs, the length of the text up to and including the `>`, and whether the
/// tag closes itself (`/>`) or never ends. A `>` inside a quoted value
/// (`generic="T extends Map<K, V>"`) does not end the tag.
fn attributes(tag: &str) -> (Vec<(&str, &str)>, usize, bool) {
    let bytes = tag.as_bytes();
    let mut found = Vec::new();
    let mut at = 0;
    loop {
        while bytes.get(at).is_some_and(u8::is_ascii_whitespace) {
            at += 1;
        }
        match bytes.get(at) {
            None => return (found, at, true),
            Some(b'>') => return (found, at + 1, false),
            Some(b'/') if bytes.get(at + 1) == Some(&b'>') => return (found, at + 2, true),
            Some(b'/') => {
                at += 1;
                continue;
            }
            _ => {}
        }
        let name = at;
        while bytes.get(at).is_some_and(|byte| !byte.is_ascii_whitespace() && !matches!(byte, b'=' | b'>' | b'/')) {
            at += 1;
        }
        let name = &tag[name..at];
        let mut value = "";
        // `lang = "ts"` is the same as `lang="ts"`.
        let mut equals = at;
        while bytes.get(equals).is_some_and(u8::is_ascii_whitespace) {
            equals += 1;
        }
        if bytes.get(equals) == Some(&b'=') {
            at = equals + 1;
            while bytes.get(at).is_some_and(u8::is_ascii_whitespace) {
                at += 1;
            }
            let start = at;
            if let Some(quote) = bytes.get(at).filter(|byte| matches!(byte, b'"' | b'\'')) {
                let end = tag[start + 1..].find(*quote as char).map_or(tag.len(), |end| start + 1 + end);
                value = &tag[start + 1..end];
                at = (end + 1).min(tag.len());
            } else {
                while bytes.get(at).is_some_and(|byte| !byte.is_ascii_whitespace() && *byte != b'>') {
                    at += 1;
                }
                value = &tag[start..at];
            }
        }
        found.push((name, value));
    }
}
