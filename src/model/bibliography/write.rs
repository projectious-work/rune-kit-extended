//! Writes the notation of BibTeX.

use std::collections::HashSet;

use super::entry::{Bibliography, Entry};
use super::latex::{is_verbatim, written};
use super::names::Person;

fn people(people: &[Person], others: bool) -> Option<String> {
    let mut names: Vec<String> = people.iter().map(Person::source).collect();
    names.extend(others.then(|| "others".into()));
    (!names.is_empty()).then(|| names.join(" and "))
}

fn write(entry: &Entry, out: &mut String) {
    out.push_str(&format!("@{}{{{},\n", entry.type_name, entry.key()));
    let mut line = |name: &str, value: &str| {
        out.push_str(&format!("  {name} = {{{value}}},\n"));
    };
    let has = |name: &str| entry.fields.iter().any(|field| field.name == name);
    let made = [
        ("author", people(&entry.authors, entry.others[0])),
        ("editor", people(&entry.editors, entry.others[1])),
    ];
    for (name, value) in made {
        if let Some(value) = value.filter(|_| !has(name)) {
            line(name, &value);
        }
    }
    if !entry.date.is_empty() && !has("date") && !has("year") {
        let date = &entry.date;
        let mut text = date.shown.replace('–', "/");
        if let (Some(month), false) = (date.month, text.contains('/')) {
            text.push_str(&format!("-{month:02}"));
            if let Some(day) = date.day {
                text.push_str(&format!("-{day:02}"));
            }
        }
        line("date", &written(&text));
    }
    for field in entry.fields.iter() {
        match &field.source {
            Some(source) => line(&field.name, source),
            None if field.text.is_empty() => {}
            None if is_verbatim(&field.name) => {
                let text = field.text.replace(['{', '}', '\\'], "");
                line(&field.name, &text);
            }
            None => line(&field.name, &written(&field.text)),
        }
    }
    out.push_str("}\n");
}

impl Bibliography {
    /// All works in the notation of BibTeX. Values of a file are written as it had them, with the words
    /// that stood for others put in.
    pub fn to_bibtex(&self) -> String {
        self.bibtex_of(self.entries().iter().map(Entry::key))
    }

    /// The same for the works with these keys and the works that contain them.
    pub fn bibtex_of<'a>(&'a self, keys: impl IntoIterator<Item = &'a str>) -> String {
        let entries: Vec<&Entry> = keys.into_iter().filter_map(|key| self.get(key)).collect();
        let parents = entries.iter().filter_map(|entry| self.container(entry));
        // BibTeX wants a work after those that it contains.
        let parents: Vec<&Entry> = parents.collect();
        let later: HashSet<&str> = parents.iter().map(|parent| parent.key()).collect();
        let first = entries.iter().filter(|entry| !later.contains(entry.key()));
        let mut seen = HashSet::new();
        let mut out = String::new();
        for entry in first.copied().chain(parents) {
            if seen.insert(entry.key()) {
                if !out.is_empty() {
                    out.push('\n');
                }
                write(entry, &mut out);
            }
        }
        out
    }
}
