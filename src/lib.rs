#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TranslationEntry {
    pub msgid: String,
    pub msgstr: String,
    pub plural: Option<(String, Vec<String>)>,
    pub fuzzy: bool,
    pub obsolete: bool,
}

#[derive(Debug)]
pub struct TranslationCatalog {
    pub locale: String,
    entries: Vec<TranslationEntry>,
}

impl TranslationCatalog {
    pub fn new(locale: &str) -> Self {
        Self {
            locale: locale.to_string(),
            entries: Vec::new(),
        }
    }

    pub fn add_message(&mut self, msgid: &str, msgstr: &str) {
        self.entries.push(TranslationEntry {
            msgid: msgid.into(),
            msgstr: msgstr.into(),
            plural: None,
            fuzzy: false,
            obsolete: false,
        });
    }

    pub fn entry_count(&self) -> usize {
        self.entries.iter().filter(|e| !e.obsolete).count()
    }

    pub fn fuzzy_count(&self) -> usize {
        self.entries
            .iter()
            .filter(|e| e.fuzzy && !e.obsolete)
            .count()
    }

    pub fn untranslated_count(&self) -> usize {
        self.entries
            .iter()
            .filter(|e| !e.obsolete && e.msgstr.is_empty())
            .count()
    }

    /// Coverage: translated / total non-obsolete entries.
    pub fn coverage(&self) -> f64 {
        let total = self.entry_count();
        if total == 0 {
            return 1.0;
        }
        let done = self
            .entries
            .iter()
            .filter(|e| !e.obsolete && !e.msgstr.is_empty())
            .count();
        done as f64 / total as f64
    }

    pub fn translate<'a>(&'a self, msgid: &'a str) -> &'a str {
        self.entries
            .iter()
            .find(|e| e.msgid == msgid && !e.obsolete)
            .map(|e| e.msgstr.as_str())
            .unwrap_or(msgid)
    }

    /// Parse a gettext .po file. Handles multi-line msgid/msgstr,
    /// msgid_plural/msgstr[N], fuzzy flags, obsolete #~ entries,
    /// and C-style escapes.
    pub fn parse_po(text: &str) -> Self {
        let mut cat = Self::new("");
        // logical entries: accumulate key->value lines
        let mut cur: Vec<(String, String)> = Vec::new(); // (key, value)
        let mut pending_key: Option<String> = None;
        let mut pending_val = String::new();
        let mut obsolete = false;
        let mut fuzzy = false;

        let flush = |cur: &mut Vec<(String, String)>,
                     pending_key: &mut Option<String>,
                     pending_val: &mut String,
                     cat: &mut TranslationCatalog,
                     obsolete: &mut bool,
                     fuzzy: &mut bool| {
            if let Some(k) = pending_key.take() {
                cur.push((k, std::mem::take(pending_val)));
            }
            if cur.is_empty() {
                return;
            }
            let get = |key: &str| -> Option<String> {
                cur.iter()
                    .find(|(k, _)| k == key)
                    .map(|(_, v)| unescape_po(v))
            };
            let entry = TranslationEntry {
                msgid: get("msgid").unwrap_or_default(),
                msgstr: get("msgstr").unwrap_or_default(),
                plural: get("msgid_plural").map(|p| {
                    let forms: Vec<String> = cur
                        .iter()
                        .filter(|(k, _)| k.starts_with("msgstr["))
                        .filter_map(|(k, v)| {
                            k.strip_prefix("msgstr[")
                                .and_then(|r| r.strip_suffix(']'))
                                .map(|_| unescape_po(v))
                        })
                        .collect();
                    (p, forms)
                }),
                fuzzy: *fuzzy,
                obsolete: *obsolete,
            };
            if !entry.msgid.is_empty() || entry.plural.is_some() {
                cat.entries.push(entry);
            }
            cur.clear();
            *obsolete = false;
            *fuzzy = false;
        };

        for raw in text.lines() {
            let line = raw.trim_end();
            let t = line.trim();
            if t.is_empty() {
                flush(
                    &mut cur,
                    &mut pending_key,
                    &mut pending_val,
                    &mut cat,
                    &mut obsolete,
                    &mut fuzzy,
                );
                continue;
            }
            if t.starts_with("#") {
                if t.starts_with("#~") {
                    obsolete = true;
                    let rest = t.strip_prefix("#~").unwrap_or(t).trim();
                    if let Some((k, v)) = rest.split_once('"') {
                        // fallthrough to value parse below is complex; handle simply
                        let _ = (k, v);
                    }
                    // parse "key "value"" possibly continued
                    if let Some(sp) = rest.find(' ') {
                        let key = &rest[..sp];
                        let valpart = rest[sp..].trim();
                        if valpart.starts_with('"') {
                            let val = unescape_po(valpart.trim_matches('"'));
                            cur.push((key.to_string(), val));
                        }
                    }
                } else if t.contains("fuzzy") {
                    fuzzy = true;
                }
                continue;
            }
            // continuation line: "...."
            if t.starts_with('"') {
                if let Some(k) = pending_key.take() {
                    pending_val.push_str(&unescape_po(t.trim_matches('"')));
                    cur.push((k, std::mem::take(&mut pending_val)));
                }
                continue;
            }
            // key "value" possibly with continuation
            if let Some((key, rest)) = t.split_once(' ') {
                if rest.trim_start().starts_with('"') {
                    let val = rest.trim().trim_matches('"');
                    let unesc = unescape_po(val);
                    cur.push((key.to_string(), unesc.clone()));
                    // check if line ends with open quote (continuation follows)
                    if val.matches('"').count() == 1
                        || rest.trim().ends_with('"') && rest.trim().matches('"').count() % 2 == 1
                    {
                        pending_key = Some(key.to_string());
                        pending_val = unesc;
                    }
                    continue;
                }
            }
            // fallback: key= style (not standard po)
        }
        flush(
            &mut cur,
            &mut pending_key,
            &mut pending_val,
            &mut cat,
            &mut obsolete,
            &mut fuzzy,
        );
        cat
    }
}

fn unescape_po(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_translation_catalog_aaa() {
        // Arrange
        let mut cat = TranslationCatalog::new("es_ES");
        cat.add_message("Cancel", "Cancelar");
        cat.add_message("Apply", "Aplicar");
        // Act
        let t1 = cat.translate("Cancel");
        let t2 = cat.translate("Help");
        // Assert
        assert_eq!(t1, "Cancelar");
        assert_eq!(t2, "Help");
    }
}

#[cfg(test)]
mod po_tests {
    use super::*;

    #[test]
    fn parses_simple_po() {
        let text = r#"
msgid "Hello"
msgstr "Bonjour"

msgid "Bye"
msgstr ""

# fuzzy
msgid "Maybe"
msgstr "Peut-être"
" continued"

#~ msgid "Old"
#~ msgstr "Ancien"
"#;
        let cat = TranslationCatalog::parse_po(text);
        assert_eq!(cat.translate("Hello"), "Bonjour");
        assert_eq!(cat.entry_count(), 3); // Old is obsolete
        assert_eq!(cat.untranslated_count(), 1); // Bye
        assert_eq!(cat.fuzzy_count(), 1);
        assert_eq!(cat.coverage(), 2.0 / 3.0);
    }

    #[test]
    fn parses_plural() {
        let text = "msgid \"%d file\"\nmsgid_plural \"%d files\"\nmsgstr[0] \"%d fichier\"\nmsgstr[1] \"%d fichiers\"\n";
        let cat = TranslationCatalog::parse_po(text);
        assert_eq!(cat.entry_count(), 1);
    }
}
