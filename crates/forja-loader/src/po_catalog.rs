use std::collections::HashMap;

/// Parses a gettext `.po` file into `msgid -> msgstr` (untranslated entries
/// and the header are skipped).
pub struct PoCatalog;

impl PoCatalog {
    pub fn parse(content: &str) -> HashMap<String, String> {
        let mut entries = HashMap::new();
        let mut message_id: Option<String> = None;
        let mut message_text: Option<String> = None;
        let mut reading_text = false;
        for line in content.lines().map(str::trim) {
            if let Some(rest) = line.strip_prefix("msgid ") {
                Self::store(&mut entries, message_id.take(), message_text.take());
                message_id = Some(Self::unquote(rest));
                reading_text = false;
            } else if let Some(rest) = line.strip_prefix("msgstr ") {
                message_text = Some(Self::unquote(rest));
                reading_text = true;
            } else if line.starts_with('"') {
                let target = if reading_text {
                    message_text.as_mut()
                } else {
                    message_id.as_mut()
                };
                if let Some(target) = target {
                    target.push_str(&Self::unquote(line));
                }
            }
        }
        Self::store(&mut entries, message_id, message_text);
        entries
    }

    fn store(
        entries: &mut HashMap<String, String>,
        message_id: Option<String>,
        message_text: Option<String>,
    ) {
        if let (Some(message_id), Some(message_text)) = (message_id, message_text)
            && !message_id.is_empty()
            && !message_text.is_empty()
        {
            entries.insert(message_id, message_text);
        }
    }

    fn unquote(quoted: &str) -> String {
        let trimmed = quoted.trim();
        let inner = trimmed
            .strip_prefix('"')
            .and_then(|rest| rest.strip_suffix('"'))
            .unwrap_or(trimmed);
        let mut text = String::with_capacity(inner.len());
        let mut characters = inner.chars();
        while let Some(character) = characters.next() {
            if character != '\\' {
                text.push(character);
                continue;
            }
            match characters.next() {
                Some('n') => text.push('\n'),
                Some('t') => text.push('\t'),
                Some(other) => text.push(other),
                None => {}
            }
        }
        text
    }
}
