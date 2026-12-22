//! Writing a conversation out as a file to keep: Markdown, which reads as
//! plain text anywhere, a day to a heading and a message to a paragraph.

use chrono::{DateTime, Local, TimeZone};
use std::collections::HashMap;

use crate::model::{Attachment, Message, Reaction};

/// How many messages are asked of the server at a time.
pub const PAGE: usize = 500;

fn local(ms: i64) -> DateTime<Local> {
    Local.timestamp_millis_opt(ms).single().unwrap_or_else(Local::now)
}

/// What stands in for a picture or file, which a text file cannot hold.
fn attachment_note(message: &Message, attachment: &Attachment) -> String {
    let name = attachment.name();
    if message.is_voice(attachment) {
        "[Voice message]".into()
    } else if crate::cards::is_location(attachment) {
        "[Location]".into()
    } else if crate::cards::is_card(attachment) {
        format!("[Contact card: {}]", name.trim_end_matches(".vcf"))
    } else if attachment.is_image() {
        format!("[Picture: {name}]")
    } else if attachment.is_video() {
        format!("[Video: {name}]")
    } else if attachment.is_audio() {
        format!("[Sound: {name}]")
    } else {
        format!("[File: {name}]")
    }
}

/// Text that would otherwise be taken for Markdown's own marks at the
/// start of a line is kept as written.
fn quoted(text: &str) -> String {
    text.lines()
        .map(|line| match line.chars().next() {
            Some('#' | '>' | '-' | '+' | '*' | '=') => format!("\\{line}"),
            _ => line.to_string(),
        })
        .collect::<Vec<_>>()
        // Two spaces end a line without starting a paragraph.
        .join("  \n")
}

/// The whole conversation as Markdown. `messages` in any order, tapbacks
/// among them; `name` turns an address into what the person is called.
pub fn render(
    title: &str,
    messages: &[Message],
    name: &dyn Fn(&str) -> String,
    clock24: bool,
    now: DateTime<Local>,
) -> String {
    let who = |message: &Message| match message.is_from_me {
        true => "You".to_string(),
        false => message
            .handle
            .as_ref()
            .map(|h| name(&h.address))
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| title.to_string()),
    };

    let mut ordered: Vec<&Message> = messages.iter().filter(|m| !m.pending && m.failed.is_none()).collect();
    ordered.sort_by_key(|m| m.date_created);

    // Tapbacks belong under the message they are on: the last word from
    // each person is the one that stands.
    let mut tapbacks: HashMap<&str, Vec<(String, String)>> = HashMap::new();
    for event in &ordered {
        let (Some(target), Some(reaction)) = (event.reaction_target(), event.reaction()) else {
            continue;
        };
        let entry = tapbacks.entry(target).or_default();
        let person = who(event);
        entry.retain(|(p, _)| *p != person);
        if let Reaction::Add(glyph) = reaction {
            entry.push((person, glyph));
        }
    }
    let shown: Vec<&Message> = ordered.iter().copied().filter(|m| m.reaction().is_none()).collect();
    let by_guid: HashMap<&str, &Message> = shown.iter().map(|m| (m.guid.as_str(), *m)).collect();

    let time = if clock24 { "%H:%M" } else { "%-I:%M %p" };
    let day = "%A, %-d %B %Y";
    let short_day = "%-d %b %Y";

    let mut out = format!("# {title}\n\n");
    let span = match (shown.first(), shown.last()) {
        (Some(first), Some(last)) => {
            let (from, to) = (local(first.date_created), local(last.date_created));
            match from.date_naive() == to.date_naive() {
                true => format!(" · {}", from.format(short_day)),
                false => format!(" · {} to {}", from.format(short_day), to.format(short_day)),
            }
        }
        _ => String::new(),
    };
    let count = match shown.len() {
        1 => "1 message".to_string(),
        n => format!("{n} messages"),
    };
    out.push_str(&format!(
        "Exported from Fizz on {} · {count}{span}\n",
        now.format(short_day)
    ));

    let mut last_day = None;
    for message in &shown {
        let at = local(message.date_created);
        if last_day != Some(at.date_naive()) {
            last_day = Some(at.date_naive());
            out.push_str(&format!("\n## {}\n", at.format(day)));
        }
        if message.item_type != 0 {
            // Someone joined, left, or renamed the group.
            let what = match &message.group_title {
                Some(title) if !title.is_empty() => format!("{} named the conversation “{title}”", who(message)),
                _ => "The conversation was updated".to_string(),
            };
            out.push_str(&format!("\n_{what} · {}_\n", at.format(time)));
            continue;
        }
        let mut body: Vec<String> = Vec::new();
        if let Some(original) = message.thread_originator_guid.as_deref().and_then(|g| by_guid.get(g)) {
            let said: String = original.summary().chars().take(80).collect();
            body.push(format!("> {}: {}", who(original), said.replace('\n', " ")));
            body.push(String::new());
        }
        if message.date_retracted.is_some() {
            body.push("_Unsent_".into());
        } else {
            for attachment in message.attachments.iter().filter(|a| !a.is_plugin_payload()) {
                body.push(format!("{}  ", attachment_note(message, attachment)));
            }
            let text = message.body();
            if !text.is_empty() {
                body.push(quoted(&text));
            }
            if let Some(title) = message.link_title() {
                body.push(format!("  \n_{title}_"));
            }
        }
        if body.is_empty() {
            continue;
        }
        let edited = match message.date_edited.is_some() && message.date_retracted.is_none() {
            true => " · edited",
            false => "",
        };
        out.push_str(&format!("\n**{}** · {}{edited}  \n", who(message), at.format(time)));
        out.push_str(body.join("\n").trim_end());
        out.push('\n');
        if let Some(marks) = tapbacks.get(message.guid.as_str()).filter(|m| !m.is_empty()) {
            let marks: Vec<String> = marks.iter().map(|(person, glyph)| format!("{glyph} {person}")).collect();
            out.push_str(&format!("  \n_{}_\n", marks.join(" · ")));
        }
    }
    out
}

/// A file name for the export: the conversation's name and today's date.
pub fn file_name(title: &str, now: DateTime<Local>) -> String {
    let cleaned: String = title
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '-',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect();
    let cleaned: String = cleaned.trim().trim_start_matches('.').chars().take(80).collect();
    let cleaned = match cleaned.trim().is_empty() {
        true => "Conversation",
        false => cleaned.trim(),
    };
    format!("{cleaned} {}.md", now.format("%Y-%m-%d"))
}

/// Put an export in the downloads folder, under a name not already taken,
/// readable only by its owner. Returns where it went.
pub fn write(dir: &std::path::Path, name: &str, text: &str) -> std::io::Result<std::path::PathBuf> {
    std::fs::create_dir_all(dir)?;
    let path = crate::files::unused_path(dir, name);
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    use std::io::Write;
    options.open(&path)?.write_all(text.as_bytes())?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Handle;
    use serde_json::json;

    fn at(hour: u32, minute: u32) -> i64 {
        Local
            .with_ymd_and_hms(2026, 12, 18, hour, minute, 0)
            .unwrap()
            .timestamp_millis()
    }

    fn said(guid: &str, from: Option<&str>, when: i64, text: &str) -> Message {
        Message {
            guid: guid.into(),
            text: Some(text.into()),
            handle: from.map(|a| Handle { address: a.into(), service: None }),
            is_from_me: from.is_none(),
            date_created: when,
            ..Message::default()
        }
    }

    fn export(messages: &[Message]) -> String {
        let name = |address: &str| if address == "+15550100001" { "Maya Okafor".to_string() } else { address.to_string() };
        let now = Local.with_ymd_and_hms(2026, 12, 19, 9, 0, 0).unwrap();
        render("Maya Okafor", messages, &name, false, now)
    }

    #[test]
    fn a_conversation_reads_in_order_under_its_days() {
        let mut next_day = said("c", Some("+15550100001"), at(9, 5) + 24 * 3_600_000, "See you there");
        next_day.date_edited = Some(1);
        let out = export(&[
            next_day,
            said("b", None, at(14, 16), "Definitely.\nWhat time?"),
            said("a", Some("+15550100001"), at(14, 14), "Still up for the trail?"),
        ]);
        assert_eq!(
            out,
            "# Maya Okafor\n\n\
             Exported from Fizz on 19 Dec 2026 · 3 messages · 18 Dec 2026 to 19 Dec 2026\n\
             \n## Friday, 18 December 2026\n\
             \n**Maya Okafor** · 2:14 PM  \nStill up for the trail?\n\
             \n**You** · 2:16 PM  \nDefinitely.  \nWhat time?\n\
             \n## Saturday, 19 December 2026\n\
             \n**Maya Okafor** · 9:05 AM · edited  \nSee you there\n"
        );
    }

    #[test]
    fn tapbacks_sit_under_their_message_and_files_are_named() {
        let mut photo = said("p", Some("+15550100001"), at(10, 0), "Look at this");
        photo.attachments = vec![Attachment {
            guid: "x".into(),
            mime_type: Some("image/jpeg".into()),
            transfer_name: Some("ridge.jpg".into()),
            ..Attachment::default()
        }];
        let mut love = said("r", None, at(10, 1), "");
        love.text = None;
        love.associated_message_guid = Some("p:0/p".into());
        love.associated_message_type = Some(json!("love"));
        let mut reply = said("q", None, at(10, 2), "Unreal");
        reply.thread_originator_guid = Some("p".into());
        let out = export(&[photo, love, reply]);
        assert!(out.contains("[Picture: ridge.jpg]  \nLook at this\n  \n_♥ You_\n"), "{out}");
        assert!(out.contains("> Maya Okafor: Look at this\n\nUnreal\n"), "{out}");
        assert!(out.contains("2 messages"), "a tapback is not a message: {out}");
    }

    #[test]
    fn what_is_unsent_or_never_sent_stays_out() {
        let mut gone = said("a", None, at(8, 0), "oops");
        gone.date_retracted = Some(1);
        let mut failed = said("b", None, at(8, 1), "never left");
        failed.failed = Some("no".into());
        let out = export(&[gone, failed]);
        assert!(out.contains("_Unsent_") && !out.contains("oops") && !out.contains("never left"), "{out}");
    }

    #[test]
    fn text_is_not_taken_for_markdown() {
        let out = export(&[said("a", None, at(8, 0), "# not a heading\n- nor a list")]);
        assert!(out.contains("\\# not a heading  \n\\- nor a list"), "{out}");
    }

    #[test]
    fn names_the_file_after_the_conversation() {
        let now = Local.with_ymd_and_hms(2026, 12, 19, 9, 0, 0).unwrap();
        assert_eq!(file_name("Weekend Crew", now), "Weekend Crew 2026-12-19.md");
        assert_eq!(file_name("a/b: c?", now), "a-b- c- 2026-12-19.md");
        assert_eq!(file_name("  ", now), "Conversation 2026-12-19.md");
    }
}
