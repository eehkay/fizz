//! What's new: `CHANGELOG.md`, built into Fizz so the app (`w`) and
//! `fizz changes` can show it, and `fizz update` can say what an update
//! brought.
//!
//! The file is one `## ` heading per version, newest first: `## 0.9.0 —
//! 2026-12-02`, or `## Unreleased` for what is not in a release yet. Under
//! each, `- ` items, which may run onto further lines. In them, `**bold**`
//! marks what a change is called and backticks mark a key or command.

pub const TEXT: &str = include_str!("../CHANGELOG.md");

/// One version's changes.
pub struct Section {
    /// The heading as written: "0.9.0 — 2026-12-02", or "Unreleased".
    pub title: String,
    /// The version it is for; `None` for what is not released yet.
    pub version: Option<String>,
    /// Each change, its lines joined into one.
    pub items: Vec<String>,
}

/// Every section of the changelog, newest first.
pub fn sections() -> Vec<Section> {
    parse(TEXT)
}

fn parse(text: &str) -> Vec<Section> {
    let mut sections: Vec<Section> = Vec::new();
    for line in text.lines() {
        if let Some(title) = line.strip_prefix("## ") {
            let title = title.trim().to_string();
            let first = title.split_whitespace().next().unwrap_or("");
            let version = version_numbers(first).map(|_| first.trim_start_matches('v').to_string());
            sections.push(Section { title, version, items: Vec::new() });
            continue;
        }
        // Anything before the first version is the file's own introduction.
        let Some(section) = sections.last_mut() else { continue };
        let line = line.trim();
        if let Some(item) = line.strip_prefix("- ") {
            section.items.push(item.to_string());
        } else if !line.is_empty()
            && let Some(last) = section.items.last_mut()
        {
            last.push(' ');
            last.push_str(line);
        }
    }
    sections
}

/// "0.9.0" or "v0.9.0" as numbers, or `None` if it is not a version.
fn version_numbers(text: &str) -> Option<Vec<u64>> {
    let numbers: Option<Vec<u64>> = text
        .trim_start_matches('v')
        .split('.')
        .map(|part| part.parse().ok())
        .collect();
    numbers.filter(|n| !n.is_empty())
}

/// The sections that came after version `old`: newer versions, and what
/// is not released yet.
pub fn since(old: &str) -> Vec<Section> {
    let old = version_numbers(old).unwrap_or_default();
    sections()
        .into_iter()
        .filter(|s| {
            s.version
                .as_deref()
                .and_then(version_numbers)
                .is_none_or(|v| v > old)
        })
        .collect()
}

/// A change as plain text: the bold and code marks taken out.
pub fn plain(item: &str) -> String {
    item.replace("**", "").replace('`', "")
}

/// `fizz changes`: print the changelog, all of it or (with `--since
/// <version>`) what came after that version.
pub fn print(args: &[String]) {
    let since_version = args
        .iter()
        .position(|a| a == "--since")
        .and_then(|i| args.get(i + 1));
    let shown = match since_version {
        Some(old) => since(old),
        None => sections(),
    };
    if shown.is_empty() {
        println!("Nothing new since {}.", since_version.map_or("then", String::as_str));
        return;
    }
    for (i, section) in shown.iter().enumerate() {
        if i > 0 {
            println!();
        }
        println!("{}", section.title);
        for item in &section.items {
            let text = plain(item);
            let mut lines = textwrap::wrap(&text, 74).into_iter();
            if let Some(first) = lines.next() {
                println!("  • {first}");
            }
            for more in lines {
                println!("    {more}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "# What's new\n\nIntro line.\n\n## Unreleased\n\n- **Pins.** Press `p`\n  to pin.\n- Second.\n\n## 0.8.1 — 2026-11-29\n\n- Fix.\n\n## 0.8.0 — 2026-11-29\n\n- Copy.\n";

    #[test]
    fn reads_versions_and_items() {
        let sections = parse(SAMPLE);
        assert_eq!(sections.len(), 3);
        assert_eq!(sections[0].version, None);
        assert_eq!(sections[0].items, ["**Pins.** Press `p` to pin.", "Second."]);
        assert_eq!(sections[1].version.as_deref(), Some("0.8.1"));
        assert_eq!(sections[1].title, "0.8.1 — 2026-11-29");
        assert_eq!(plain(&sections[0].items[0]), "Pins. Press p to pin.");
    }

    #[test]
    fn the_real_changelog_reads() {
        let all = sections();
        assert!(all.len() >= 9, "every version is there");
        assert!(all.iter().all(|s| !s.items.is_empty()), "no version is empty");
        // Every released version names one Cargo could have.
        assert!(all.iter().skip_while(|s| s.version.is_none()).all(|s| s.version.is_some()));
    }

    #[test]
    fn since_a_version_is_what_came_after() {
        let names = |old: &str| -> Vec<String> {
            since(old).into_iter().map(|s| s.version.unwrap_or_default()).collect()
        };
        let after = names("0.7.0");
        assert!(after.contains(&"0.8.0".to_string()) && after.contains(&"0.8.1".to_string()));
        assert!(!after.contains(&"0.7.0".to_string()));
        assert!(names("v0.5.0").contains(&"0.6.0".to_string()));
    }
}
