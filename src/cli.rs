//! `fizz contacts` and `fizz send`: looking someone up and sending one
//! message without opening the interface, for scripts.
//!
//! `fizz send` reaches a real person from the user's own number. With
//! `--demo` both commands use the made-up people and nothing is sent.

use std::io::{IsTerminal, Read};
use std::path::PathBuf;

use anyhow::{Context, Result, bail};

use crate::api::Api;
use crate::config::Config;
use crate::later;
use crate::model::{Chat, Contact, normalize_address};

/// Someone who can be written to: their names and every address.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
struct Person {
    first: String,
    last: String,
    addresses: Vec<String>,
    /// The name as the contact card shows it, which may be a company or
    /// a nickname; searched, not printed.
    #[serde(skip)]
    shown: String,
}

impl Person {
    fn from_contact(contact: Contact) -> Option<Person> {
        let clean = |s: Option<String>| s.unwrap_or_default().trim().to_string();
        let (mut first, last) = (clean(contact.first_name), clean(contact.last_name));
        let shown = clean(contact.display_name);
        if first.is_empty() && last.is_empty() {
            first = shown.clone();
        }
        let addresses: Vec<String> = contact
            .phone_numbers
            .into_iter()
            .chain(contact.emails)
            .map(|a| a.address.trim().to_string())
            .filter(|a| !a.is_empty())
            .collect();
        (!addresses.is_empty() && !(first.is_empty() && last.is_empty())).then_some(Person {
            first,
            last,
            addresses,
            shown,
        })
    }

    /// Whether every word is somewhere in the name, whatever the case.
    fn matches(&self, words: &[String]) -> bool {
        let name = format!("{} {} {}", self.first, self.last, self.shown).to_lowercase();
        words.iter().all(|w| name.contains(&w.to_lowercase()))
    }
}

/// The made-up people, in the same shape as real contacts.
fn demo_people() -> Vec<Person> {
    let (_, _, contacts) = crate::demo::data();
    contacts
        .into_iter()
        .map(|(number, name)| {
            let (first, last) = name.split_once(' ').unwrap_or((&name, ""));
            Person {
                first: first.to_string(),
                last: last.to_string(),
                addresses: vec![format!("+1{number}")],
                shown: name.clone(),
            }
        })
        .collect()
}

/// What follows the command's own word, without the flags Fizz reads.
fn rest(args: &[String], name: &str) -> Vec<String> {
    let at = args.iter().position(|a| a == name).map_or(0, |i| i + 1);
    args[at..].iter().filter(|a| *a != "--demo").cloned().collect()
}

/// `fizz contacts <words>`: the contacts whose name has every word, one a
/// line: first name, last name, addresses, separated by tabs. With
/// `--json`, a list of `{"first", "last", "addresses"}` instead.
pub async fn contacts(args: &[String], config: Option<&Config>) -> Result<()> {
    let mut words = rest(args, "contacts");
    let json = words.iter().any(|w| w == "--json");
    words.retain(|w| w != "--json");
    let mut people: Vec<Person> = match config {
        None => demo_people(),
        Some(config) => Api::new(config)?
            .contacts()
            .await
            .context("couldn't fetch the contacts")?
            .into_iter()
            .filter_map(Person::from_contact)
            .collect(),
    };
    people.retain(|p| p.matches(&words));
    people.sort_by_key(|p| (p.last.to_lowercase(), p.first.to_lowercase()));
    people.dedup();
    if json {
        // An empty list is an answer here, for whatever is reading it.
        println!("{}", serde_json::to_string_pretty(&people)?);
        return Ok(());
    }
    if people.is_empty() {
        bail!("no contact matches {}", words.join(" "));
    }
    for person in people {
        println!("{}\t{}\t{}", person.first, person.last, person.addresses.join(", "));
    }
    Ok(())
}

/// The conversation with just this address, if there is one. Messages
/// keeps one per service; the iMessage one is preferred to the SMS one.
fn conversation<'a>(chats: &'a [Chat], address: &str) -> Option<&'a Chat> {
    let wanted = normalize_address(address);
    let mut found: Vec<&Chat> = chats
        .iter()
        .filter(|c| c.participants.len() == 1 && normalize_address(&c.participants[0].address) == wanted)
        .collect();
    found.sort_by_key(|c| c.guid.starts_with("SMS"));
    found.first().copied()
}

/// How a conversation's messages travel, from its id (`iMessage;-;+1…`).
fn service(guid: &str) -> &str {
    match guid.split(';').next().unwrap_or_default() {
        "iMessage" => "iMessage",
        "SMS" => "SMS (green bubble)",
        "RCS" => "RCS",
        _ => "whichever service Messages picks",
    }
}

const USAGE: &str = "\
usage: fizz send <phone number or email> [text]
  text left off is read from standard input (not with --file)
  --file <path>   attach a picture or file (can be given more than once)
  --at <time>     send later: \"9am\", \"tomorrow 8:30\", \"fri 2pm\", \"in 2 hours\"
  --dry-run       look the person up and say what would happen; send nothing
  --demo          made-up people; send nothing";

/// What `fizz send` was asked for.
#[derive(Debug, Default, PartialEq)]
struct Order {
    address: String,
    text: String,
    files: Vec<PathBuf>,
    at: Option<String>,
    dry: bool,
}

fn order(words: Vec<String>) -> Result<Order> {
    let mut order = Order::default();
    let mut plain = Vec::new();
    let mut words = words.into_iter();
    while let Some(word) = words.next() {
        match word.as_str() {
            "--dry-run" => order.dry = true,
            "--at" => order.at = Some(words.next().context("--at needs a time")?),
            "--file" => order.files.push(words.next().context("--file needs a path")?.into()),
            // The rest is text, even where it looks like an option.
            "--" => plain.extend(words.by_ref()),
            other if other.starts_with("--") => {
                bail!("unknown option {other} (to send text that starts with --, pipe it in)\n{USAGE}")
            }
            _ => plain.push(word),
        }
    }
    let mut plain = plain.into_iter();
    order.address = plain.next().context(USAGE)?;
    if order.address.contains(',') || normalize_address(&order.address).len() < 5 {
        bail!("{} is not a phone number or an email address\n{USAGE}", order.address);
    }
    order.text = plain.collect::<Vec<_>>().join(" ");
    Ok(order)
}

/// `fizz send <address> [text]`: one message to one phone number or email
/// address, now or (`--at`) later, with any files (`--file`) after it.
pub async fn send(args: &[String], config: Option<&Config>) -> Result<()> {
    let Order { address, mut text, files, at, dry } = order(rest(args, "send"))?;
    // A file can go with no text, so only a bare address waits to be told.
    if text.is_empty() && files.is_empty() && !std::io::stdin().is_terminal() {
        std::io::stdin().read_to_string(&mut text)?;
    }
    let text = text.trim().to_string();
    if text.is_empty() && files.is_empty() {
        bail!("nothing to send\n{USAGE}");
    }
    for file in &files {
        if !file.is_file() {
            bail!("{} is not a file", file.display());
        }
    }
    let now = chrono::Local::now();
    let at = match &at {
        None => None,
        Some(_) if !files.is_empty() => bail!("only text can be sent later: leave out --file or --at"),
        Some(typed) => Some(later::parse(typed, now).with_context(|| {
            format!("couldn't read \"{typed}\" as a time still to come (try \"9am\", \"tomorrow 8:30\", \"in 2 hours\")")
        })?),
    };
    let clock24 = crate::config::settings().appearance.clock == "24h";
    let when = at.map(|at| later::inline(at, now, clock24));
    // What is to go, for the lines that say so without doing it.
    let mut what = Vec::new();
    if !text.is_empty() {
        what.push(text.clone());
    }
    what.extend(files.iter().map(|f| format!("[file] {}", f.display())));
    let what = what.join("\n");
    let timing = when.as_ref().map(|w| format!(", {w}")).unwrap_or_default();

    let Some(config) = config else {
        println!("Demo: nothing sent. To {address}{timing}:\n{what}");
        return Ok(());
    };
    let api = Api::new(config)?;
    // Also tells the client whether the helper is there to send through.
    api.server_info().await.context("couldn't sign in")?;
    const PAGE: usize = 500;
    let mut existing = None;
    for page in 0.. {
        let chats = api.all_chats(page * PAGE, PAGE).await?;
        existing = conversation(&chats, &address).map(|c| c.guid.clone());
        if existing.is_some() || chats.len() < PAGE {
            break;
        }
    }
    // Scheduling and files both need a conversation to go into; only
    // text can start one.
    let needs_one = match (&existing, at.is_some(), text.is_empty()) {
        (Some(_), _, _) => None,
        (None, true, _) => Some("a message can only be sent later into a conversation that exists"),
        (None, false, true) => Some("a file needs text with it to start a conversation"),
        (None, false, false) => None,
    };
    if dry {
        match &existing {
            Some(chat) => println!("Dry run: nothing sent. To {address} by {}{timing}:", service(chat)),
            None => println!("Dry run: nothing sent. To {address}, starting a new conversation{timing}:"),
        }
        println!("{what}");
        if let Some(problem) = needs_one {
            println!("This would be refused: no conversation with {address} yet, and {problem}.");
        }
        return Ok(());
    }
    if let Some(problem) = needs_one {
        bail!("no conversation with {address} yet, and {problem}");
    }
    let temp = |n: usize| format!("temp-{}-{}-{n}", std::process::id(), now.timestamp_millis());
    if let (Some(at), Some(chat)) = (at, &existing) {
        api.schedule(chat, &text, at.timestamp_millis()).await?;
        println!("Will send to {address} {}", when.unwrap_or_default());
        return Ok(());
    }
    let chat = match existing {
        Some(chat) => {
            if !text.is_empty() {
                let sent = api.send_text(&chat, &temp(0), &text, None).await?;
                if sent.error != 0 {
                    bail!("Messages reported error {} sending to {address}", sent.error);
                }
            }
            chat
        }
        None => api.new_chat(std::slice::from_ref(&address), &temp(0), &text).await?.guid,
    };
    for (n, file) in files.iter().enumerate() {
        let sent = api
            .send_attachment(&chat, &temp(n + 1), file, false)
            .await
            .with_context(|| format!("the text went, but {} did not", file.display()))?;
        if sent.error != 0 {
            bail!("Messages reported error {} sending {}", sent.error, file.display());
        }
    }
    println!("Sent to {address}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ContactAddress, Handle};

    fn words(list: &[&str]) -> Vec<String> {
        list.iter().map(|w| w.to_string()).collect()
    }

    #[test]
    fn a_contact_is_found_by_every_word_of_its_name() {
        let person = Person::from_contact(Contact {
            first_name: Some("Maya".into()),
            last_name: Some("Okafor".into()),
            phone_numbers: vec![ContactAddress { address: "+15550100001".into() }],
            ..Contact::default()
        })
        .unwrap();
        assert!(person.matches(&words(&["maya"])));
        assert!(person.matches(&words(&["oka", "MAY"])));
        assert!(!person.matches(&words(&["maya", "lindqvist"])));
        assert!(person.matches(&[]));
        // Nobody to write to, or no name to find them by.
        assert!(Person::from_contact(Contact { first_name: Some("Maya".into()), ..Contact::default() }).is_none());
    }

    #[test]
    fn the_command_keeps_its_words_and_drops_the_demo_flag() {
        let args = words(&["--demo", "send", "+15550100001", "see", "you", "--demo"]);
        assert_eq!(rest(&args, "send"), words(&["+15550100001", "see", "you"]));
    }

    #[test]
    fn options_are_read_apart_from_the_text() {
        let read = order(words(&["--at", "9am", "+15550100001", "see", "you", "--dry-run"])).unwrap();
        assert_eq!(read.address, "+15550100001");
        assert_eq!(read.text, "see you");
        assert_eq!(read.at.as_deref(), Some("9am"));
        assert!(read.dry && read.files.is_empty());
        let read = order(words(&["a@b.co", "--file", "one.png", "--file", "two.png"])).unwrap();
        assert_eq!(read.files.len(), 2);
        assert!(read.text.is_empty());
        // After `--`, everything is text.
        let read = order(words(&["a@b.co", "--", "--at", "all"])).unwrap();
        assert_eq!((read.text.as_str(), read.at), ("--at all", None));
        // A mistyped option must never go out as the message.
        assert!(order(words(&["a@b.co", "hello", "--dryrun"])).is_err());
        assert!(order(words(&["a@b.co,c@d.co", "hello"])).is_err());
        assert!(order(words(&["--at"])).is_err());
        assert!(order(vec![]).is_err());
    }

    #[test]
    fn the_service_is_read_from_the_conversation() {
        assert_eq!(service("iMessage;-;+15550100001"), "iMessage");
        assert!(service("SMS;-;+15550100001").starts_with("SMS"));
        assert!(service("any;-;+15550100001").contains("picks"));
    }

    #[test]
    fn the_conversation_is_the_one_with_only_that_person() {
        let chat = |guid: &str, people: &[&str]| Chat {
            guid: guid.into(),
            participants: people
                .iter()
                .map(|a| Handle { address: a.to_string(), ..Handle::default() })
                .collect(),
            ..Chat::default()
        };
        let chats = [
            chat("iMessage;+;group", &["+15550100001", "+15550100002"]),
            chat("SMS;-;+15550100001", &["+15550100001"]),
            chat("iMessage;-;+15550100001", &["+15550100001"]),
        ];
        let found = conversation(&chats, "(555) 010-0001").map(|c| c.guid.as_str());
        assert_eq!(found, Some("iMessage;-;+15550100001"));
        assert!(conversation(&chats, "+15550100002").is_none());
    }
}
