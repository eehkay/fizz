//! Contact cards and shared locations. Both arrive as a small vCard file:
//! a person's name and numbers, or a place as a link to a map. Read, each
//! becomes a row that says what it is instead of a file name.

use std::sync::Arc;
use tokio::sync::Semaphore;
use tokio::sync::mpsc::UnboundedSender;

use crate::api::Api;
use crate::app::AppEvent;
use crate::model::Attachment;
use crate::pieces::{Kind, Piece};

/// The largest card fetched before it is asked for. One with a photo in
/// it runs to a few hundred kilobytes; anything past this waits for Enter
/// and is opened as a file.
pub const AHEAD_LIMIT: u64 = 2 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq)]
pub enum Card {
    /// A place someone shared from Maps or Messages.
    Location {
        /// What it was called, when it had a name of its own.
        name: Option<String>,
        /// Latitude and longitude, when the link gave them.
        at: Option<(f64, f64)>,
        /// The map to open.
        link: String,
    },
    Contact {
        name: String,
        organization: Option<String>,
        phones: Vec<String>,
        emails: Vec<String>,
    },
}

pub enum CardState {
    Loading,
    Ready(Card),
    Failed,
}

impl Card {
    /// One line saying what this is, for its row in the conversation.
    pub fn label(&self) -> String {
        match self {
            Card::Location { name, at, .. } => {
                let place = match (name, at) {
                    (Some(name), _) => name.clone(),
                    (None, Some((lat, lon))) => format!("{lat:.4}, {lon:.4}"),
                    (None, None) => "on the map".into(),
                };
                format!("◎ Location  {place}")
            }
            Card::Contact { name, organization, phones, emails } => {
                let detail = phones
                    .first()
                    .or(emails.first())
                    .or(organization.as_ref())
                    .map(|d| format!("  {d}"))
                    .unwrap_or_default();
                format!("☺ {name}{detail}")
            }
        }
    }

    /// Everything on the card as text, for copying.
    pub fn text(&self) -> String {
        match self {
            Card::Location { name, link, .. } => match name {
                Some(name) => format!("{name}\n{link}"),
                None => link.clone(),
            },
            Card::Contact { name, organization, phones, emails } => {
                let mut lines = vec![name.clone()];
                lines.extend(organization.iter().cloned());
                lines.extend(phones.iter().cloned());
                lines.extend(emails.iter().cloned());
                lines.join("\n")
            }
        }
    }

    /// The parts of it that can be copied by themselves.
    pub fn pieces(&self) -> Vec<Piece> {
        let piece = |kind, text: &str| Piece { kind, text: text.to_string() };
        match self {
            Card::Location { at, link, .. } => {
                let mut pieces = vec![piece(Kind::Link, link)];
                if let Some((lat, lon)) = at {
                    pieces.push(piece(Kind::Number, &format!("{lat}, {lon}")));
                }
                pieces
            }
            Card::Contact { phones, emails, .. } => phones
                .iter()
                .map(|p| piece(Kind::Phone, p))
                .chain(emails.iter().map(|e| piece(Kind::Email, e)))
                .take(crate::pieces::MOST)
                .collect(),
        }
    }

    /// The map to open, for a location.
    pub fn link(&self) -> Option<&str> {
        match self {
            Card::Location { link, .. } => Some(link),
            Card::Contact { .. } => None,
        }
    }
}

/// Whether an attachment is a vCard: a contact, or a location.
pub fn is_card(attachment: &Attachment) -> bool {
    let name = attachment.transfer_name.as_deref().unwrap_or("").to_lowercase();
    let mime = attachment.mime_type.as_deref().unwrap_or("").to_lowercase();
    name.ends_with(".vcf")
        || matches!(mime.as_str(), "text/vcard" | "text/x-vcard" | "text/directory" | "text/x-vlocation")
        || matches!(attachment.uti.as_deref(), Some("public.vcard" | "public.vlocation"))
}

/// Whether it is a location, going by what it is called alone: enough to
/// name its row before the file has been read.
pub fn is_location(attachment: &Attachment) -> bool {
    attachment
        .transfer_name
        .as_deref()
        .is_some_and(|n| n.to_lowercase().ends_with(".loc.vcf"))
        || attachment.mime_type.as_deref() == Some("text/x-vlocation")
        || attachment.uti.as_deref() == Some("public.vlocation")
}

/// A vCard's lines as (property, value): continuation lines joined, the
/// group and parameters dropped from the name (`item1.URL;type=pref` is
/// `URL`), and the value left as written.
fn properties(text: &str) -> Vec<(String, String)> {
    let mut lines: Vec<String> = Vec::new();
    for line in text.lines() {
        match line.strip_prefix([' ', '\t']) {
            Some(more) if !lines.is_empty() => lines.last_mut().unwrap().push_str(more),
            _ => lines.push(line.trim_end().to_string()),
        }
    }
    lines
        .iter()
        .filter_map(|line| {
            let (name, value) = line.split_once(':')?;
            let name = name.split(';').next()?;
            let name = name.rsplit('.').next()?.to_uppercase();
            Some((name, value.to_string()))
        })
        .collect()
}

/// A value with the vCard's escapes taken out.
fn unescape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some('n' | 'N') => out.push(' '),
                Some(other) => out.push(other),
                None => {}
            },
            other => out.push(other),
        }
    }
    out.trim().to_string()
}

/// `36.1,-115.2` as numbers, if that is what it is.
fn coordinates(text: &str) -> Option<(f64, f64)> {
    let (lat, lon) = text.split_once(',')?;
    let (lat, lon): (f64, f64) = (lat.trim().parse().ok()?, lon.trim().parse().ok()?);
    ((-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lon)).then_some((lat, lon))
}

/// One parameter of a web address, decoded.
fn parameter(link: &str, wanted: &str) -> Option<String> {
    let query = link.split_once('?')?.1;
    let query = query.split('#').next()?;
    query.split('&').find_map(|pair| {
        let (key, value) = pair.split_once('=')?;
        (key == wanted).then(|| decode(value))
    })
}

fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = |at: usize| bytes.get(at).and_then(|b| (*b as char).to_digit(16));
        match bytes[i] {
            b'%' if hex(i + 1).is_some() && hex(i + 2).is_some() => {
                out.push((hex(i + 1).unwrap() * 16 + hex(i + 2).unwrap()) as u8);
                i += 3;
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            other => {
                out.push(other);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Whether a link is to a map.
fn is_map(link: &str) -> bool {
    let link = link.to_lowercase();
    ["maps.apple.com", "maps.google.", "google.com/maps", "goo.gl/maps", "maps.app.goo.gl"]
        .iter()
        .any(|host| link.contains(host))
        || link.starts_with("geo:")
}

/// Read a vCard. `None` for something that is not one, or that has
/// nothing in it worth a row of its own.
pub fn parse(text: &str) -> Option<Card> {
    let properties = properties(text);
    if !properties.iter().any(|(name, value)| name == "BEGIN" && value.eq_ignore_ascii_case("VCARD")) {
        return None;
    }
    let first = |wanted: &str| {
        properties
            .iter()
            .find(|(name, _)| name == wanted)
            .map(|(_, value)| unescape(value))
            .filter(|v| !v.is_empty())
    };
    let all = |wanted: &str| -> Vec<String> {
        let mut found: Vec<String> = Vec::new();
        for (_, value) in properties.iter().filter(|(name, _)| name == wanted) {
            let value = unescape(value);
            if !value.is_empty() && !found.contains(&value) {
                found.push(value);
            }
        }
        found
    };
    // `N` is family;given;middle;prefix;suffix.
    let from_n = || {
        let (_, value) = properties.iter().find(|(name, _)| name == "N")?;
        let parts: Vec<String> = value.split(';').map(unescape).collect();
        let order = [3, 1, 2, 0, 4];
        let name = order
            .iter()
            .filter_map(|i| parts.get(*i).filter(|p| !p.is_empty()).cloned())
            .collect::<Vec<_>>()
            .join(" ");
        (!name.is_empty()).then_some(name)
    };
    let name = first("FN").or_else(from_n);

    if let Some(link) = all("URL").into_iter().find(|l| is_map(l)) {
        let at = ["ll", "sll", "q", "center"]
            .iter()
            .find_map(|key| parameter(&link, key).and_then(|v| coordinates(&v)))
            .or_else(|| coordinates(link.strip_prefix("geo:")?.split([';', '?']).next()?));
        // A dropped pin is called after where it is; a place has a name.
        let named = parameter(&link, "q")
            .filter(|q| coordinates(q).is_none() && !q.trim().is_empty())
            .or(name)
            .filter(|n| coordinates(n).is_none())
            .filter(|n| !["current location", "dropped pin", "shared location"].contains(&n.to_lowercase().as_str()));
        return Some(Card::Location { name: named, at, link });
    }

    let organization = first("ORG").map(|o| o.trim_end_matches(';').replace(';', ", "));
    let phones = all("TEL");
    let emails = all("EMAIL");
    let name = name.or_else(|| organization.clone()).or_else(|| phones.first().cloned())?;
    let organization = organization.filter(|o| *o != name);
    Some(Card::Contact { name, organization, phones, emails })
}

/// Download one card (if it is not already here) and read it, in the
/// background, reporting back to the app.
pub fn fetch(api: Api, attachment: Attachment, limit: Arc<Semaphore>, tx: UnboundedSender<AppEvent>) {
    tokio::spawn(async move {
        let _permit = limit.acquire().await.ok();
        let guid = attachment.guid.clone();
        let result = async {
            let path = crate::files::local_copy(&api, &attachment, None).await?;
            let bytes = tokio::fs::read(&path).await?;
            parse(&String::from_utf8_lossy(&bytes))
                .ok_or_else(|| anyhow::anyhow!("not a card that can be read"))
        }
        .await
        .map_err(|e| {
            crate::config::log(&format!("card {guid} failed: {e:#}"));
            e.to_string()
        });
        let _ = tx.send(AppEvent::Card { guid, result });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_location_shared_from_messages() {
        let card = parse(
            "BEGIN:VCARD\r\nVERSION:3.0\r\nPRODID:-//Apple Inc.//iOS 17.0//EN\r\n\
             N:;Current Location;;;\r\nFN:Current Location\r\n\
             item1.URL;type=pref:https://maps.apple.com/?ll=36.114647\\,-115.172813&q=36.114647\\,-115.172813\r\n\
             item1.X-ABLabel:map url\r\nEND:VCARD\r\n",
        )
        .unwrap();
        let Card::Location { name, at, link } = &card else { panic!("{card:?}") };
        assert_eq!(*name, None, "a pin has no name of its own");
        assert_eq!(*at, Some((36.114647, -115.172813)));
        assert_eq!(link, "https://maps.apple.com/?ll=36.114647,-115.172813&q=36.114647,-115.172813");
        assert_eq!(card.label(), "◎ Location  36.1146, -115.1728");
    }

    #[test]
    fn a_place_keeps_its_name() {
        let card = parse(
            "BEGIN:VCARD\nVERSION:3.0\nFN:Pine Creek Trailhead\n\
             URL:https://maps.apple.com/?address=Scenic%20Loop&ll=36.13\\,-115.47&q=Pine+Creek%20Trailhead\nEND:VCARD",
        )
        .unwrap();
        assert_eq!(card.label(), "◎ Location  Pine Creek Trailhead");
        assert_eq!(card.pieces().len(), 2, "the link, and where it is");
    }

    #[test]
    fn reads_a_contact_card() {
        let card = parse(
            "BEGIN:VCARD\nVERSION:3.0\nN:Haddad;Noor;;;\nFN:Noor Haddad\nORG:Trailhead Outfitters;\n\
             TEL;type=CELL;type=VOICE;type=pref:+1 (555) 010-0006\n\
             item1.EMAIL;type=INTERNET:noor@example.com\n\
             PHOTO;ENCODING=b;TYPE=JPEG:/9j/4AAQSkZJRgABAQAAAQABAAD\n /2wBDAAMCAgMCAgMDAwMEAwMEBQgFBQQEBQoH\nEND:VCARD",
        )
        .unwrap();
        assert_eq!(
            card,
            Card::Contact {
                name: "Noor Haddad".into(),
                organization: Some("Trailhead Outfitters".into()),
                phones: vec!["+1 (555) 010-0006".into()],
                emails: vec!["noor@example.com".into()],
            }
        );
        assert_eq!(card.label(), "☺ Noor Haddad  +1 (555) 010-0006");
        assert_eq!(card.text(), "Noor Haddad\nTrailhead Outfitters\n+1 (555) 010-0006\nnoor@example.com");
    }

    #[test]
    fn a_name_is_put_together_when_only_its_parts_are_given() {
        let card = parse("BEGIN:VCARD\nN:Okafor;Maya;;Dr.;\nTEL:5550100001\nEND:VCARD").unwrap();
        assert!(matches!(card, Card::Contact { ref name, .. } if name == "Dr. Maya Okafor"));
    }

    #[test]
    fn what_is_not_a_card_is_left_alone() {
        assert_eq!(parse("just some text"), None);
        assert_eq!(parse("BEGIN:VCARD\nVERSION:3.0\nEND:VCARD"), None);
    }

    #[test]
    fn tells_cards_and_locations_by_name() {
        let named = |name: &str| Attachment { transfer_name: Some(name.into()), ..Attachment::default() };
        assert!(is_card(&named("Noor Haddad.vcf")) && !is_location(&named("Noor Haddad.vcf")));
        assert!(is_card(&named("CL.loc.vcf")) && is_location(&named("CL.loc.vcf")));
        assert!(!is_card(&named("notes.pdf")));
    }
}
