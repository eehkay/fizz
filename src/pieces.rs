//! The pieces of a message worth copying on their own: a one-time code, a
//! link, an email address, a phone number, an order or account number, a
//! booking reference.
//!
//! Unlike [`crate::codes`], which speaks up unasked and so leans towards
//! saying nothing, this is only consulted when someone asks what can be
//! copied out of a message. A wrong guess costs one row in a short list,
//! so it leans the other way.

/// What a piece is, which is also the word shown beside it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Code,
    Link,
    Email,
    Phone,
    Number,
    /// Letters and digits together: a booking reference, a coupon, a
    /// tracking number, a Wi-Fi password.
    Reference,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Code => "Code",
            Kind::Link => "Link",
            Kind::Email => "Email",
            Kind::Phone => "Phone",
            Kind::Number => "Number",
            Kind::Reference => "Ref",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Piece {
    pub kind: Kind,
    /// What goes on the clipboard.
    pub text: String,
}

/// The most that are offered: one for each number key.
pub const MOST: usize = 9;

/// Endings that make a bare `name.something` a web address. Short on
/// purpose: "see you.me too" and "main.rs" are not links.
const ENDINGS: [&str; 22] = [
    "com", "org", "net", "edu", "gov", "io", "ai", "app", "dev", "co", "uk", "ca", "info", "biz",
    "tv", "ly", "gg", "xyz", "shop", "store", "tech", "page",
];

/// Everything in a message that could be wanted by itself, in the order
/// it appears, with a one-time code (if it reads like one carries one)
/// first.
pub fn find(text: &str) -> Vec<Piece> {
    let mut pieces: Vec<Piece> = Vec::new();
    let code = crate::codes::find(text);
    if let Some(code) = &code {
        pieces.push(Piece { kind: Kind::Code, text: code.clone() });
    }
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut i = 0;
    while i < words.len() {
        let word = trim(words[i]);
        if let Some(link) = link(word) {
            pieces.push(Piece { kind: Kind::Link, text: link });
        } else if let Some(email) = email(word) {
            pieces.push(Piece { kind: Kind::Email, text: email });
        } else if let Some((phone, used)) = phone(&words[i..]) {
            pieces.push(Piece { kind: Kind::Phone, text: phone });
            i += used;
            continue;
        } else if let Some(piece) = number(words[i]) {
            pieces.push(piece);
        }
        i += 1;
    }
    // The code written another way ("G-123456", "0042-1187") is not a
    // second thing to copy, and nor is anything said twice.
    let digits = |s: &str| s.chars().filter(char::is_ascii_digit).collect::<String>();
    let mut kept: Vec<Piece> = Vec::new();
    for piece in pieces {
        let is_the_code = piece.kind != Kind::Code
            && piece.kind != Kind::Phone
            && code.as_deref().is_some_and(|c| digits(&piece.text) == c);
        if !is_the_code && !kept.iter().any(|k| k.text == piece.text) {
            kept.push(piece);
        }
    }
    kept.truncate(MOST);
    kept
}

/// A word without the punctuation a sentence wraps around it.
fn trim(word: &str) -> &str {
    word.trim_start_matches(['(', '<', '[', '"', '\'', '“', '‘'])
        .trim_end_matches(['.', ',', ')', '>', ']', '!', '?', ';', ':', '"', '\'', '”', '’'])
}

/// A web address, as written: `https://…`, `www.…`, or a bare
/// `example.com/page`.
fn link(word: &str) -> Option<String> {
    let lower = word.to_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return (word.len() > 8).then(|| word.to_string());
    }
    if lower.starts_with("www.") {
        return (word.len() > 6).then(|| word.to_string());
    }
    if word.contains('@') {
        return None;
    }
    let host = lower.split(['/', '?', '#']).next().unwrap_or("");
    let labels: Vec<&str> = host.split('.').collect();
    let sound = labels.len() >= 2
        && labels.iter().all(|l| {
            !l.is_empty()
                && !l.starts_with('-')
                && !l.ends_with('-')
                && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        })
        && labels[0].chars().any(|c| c.is_ascii_alphabetic())
        && labels.last().is_some_and(|end| ENDINGS.contains(end));
    sound.then(|| word.to_string())
}

/// An email address: `someone@example.com`, with or without `mailto:`.
fn email(word: &str) -> Option<String> {
    let word = word.strip_prefix("mailto:").unwrap_or(word);
    let (name, host) = word.split_once('@')?;
    let name_ok = !name.is_empty()
        && name.chars().all(|c| c.is_ascii_alphanumeric() || "._%+-".contains(c));
    let labels: Vec<&str> = host.split('.').collect();
    let host_ok = labels.len() >= 2
        && labels
            .iter()
            .all(|l| !l.is_empty() && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
        && labels
            .last()
            .is_some_and(|end| end.len() >= 2 && end.chars().all(|c| c.is_ascii_alphabetic()));
    (name_ok && host_ok).then(|| word.to_string())
}

/// A phone number at the start of these words, and how many of them it
/// takes up: `(702) 555-0199`, `702.555.0199`, `+44 20 7946 0958`,
/// `7025550199`, `555-0199`. Copied as written.
fn phone(words: &[&str]) -> Option<(String, usize)> {
    // The longest reading first, so "702 555 0199" is one number rather
    // than three.
    for used in (1..=words.len().min(5)).rev() {
        let joined = words[..used].join(" ");
        let shape = joined
            .trim_start_matches(|c: char| !(c.is_ascii_digit() || c == '+' || c == '('))
            .trim_end_matches(|c: char| !c.is_ascii_digit());
        // Trimming must only have taken punctuation off the ends.
        let outside = joined.len() - shape.len();
        if shape.is_empty()
            || outside > 3
            || !shape.chars().all(|c| c.is_ascii_digit() || " -.()+".contains(c))
            || shape.chars().skip(1).any(|c| c == '+')
            || shape.contains("..")
            || shape.contains("--")
        {
            continue;
        }
        let groups: Vec<&str> = shape
            .split(|c: char| !c.is_ascii_digit())
            .filter(|g| !g.is_empty())
            .collect();
        // Every word has to bring digits, or it is not part of the number.
        if words[..used].iter().any(|w| !w.chars().any(|c| c.is_ascii_digit())) {
            continue;
        }
        let lengths: Vec<usize> = groups.iter().map(|g| g.len()).collect();
        let total: usize = lengths.iter().sum();
        let is_phone = if shape.starts_with('+') {
            (8..=15).contains(&total) && lengths.iter().all(|l| *l <= 12)
        } else {
            match lengths.as_slice() {
                [3, 3, 4] | [10] => true,
                [1, 3, 3, 4] | [11] => groups[0].starts_with('1'),
                // Seven digits only when written as one word: "555-0199".
                [3, 4] => used == 1 && !shape.contains(' '),
                _ => false,
            }
        };
        if is_phone {
            return Some((shape.to_string(), used));
        }
    }
    None
}

/// A number or a reference in one word: `48291`, `#48291`, `12-3456789`,
/// `192.168.1.20`, `LR-20418`, `WELCOME20`, `1Z999AA10123456784`. Not a
/// price, a percentage, a time, a date or a year.
fn number(raw: &str) -> Option<Piece> {
    let opened = raw.trim_start_matches(['(', '<', '[', '"', '\'', '“', '‘']);
    if opened.starts_with(['$', '£', '€']) {
        return None;
    }
    let word = trim(opened.trim_start_matches('#'));
    if word.is_empty() || word.ends_with('%') || word.contains([':', '/', ',']) {
        return None;
    }
    let piece = |kind| Some(Piece { kind, text: word.to_string() });
    let year = |g: &str| g.len() == 4 && (g.starts_with("19") || g.starts_with("20"));
    let all_digits = |g: &str| !g.is_empty() && g.chars().all(|c| c.is_ascii_digit());

    if all_digits(word) {
        return (word.len() >= 4 && !year(word)).then(|| piece(Kind::Number)).flatten();
    }
    // Digits in groups: "12-3456789" and "0042-1187", but not a date
    // ("2026-11-29", "11-29-26") or a span of years ("2020-2026").
    let dashed: Vec<&str> = word.split('-').collect();
    if dashed.len() >= 2 && dashed.iter().all(|g| all_digits(g)) {
        let total: usize = dashed.iter().map(|g| g.len()).sum();
        let date = dashed.len() == 3
            && (year(dashed[0]) || dashed[2].len() == 2 || year(dashed[2]))
            && dashed[1].len() <= 2;
        let years = dashed.iter().all(|g| year(g));
        return (total >= 5 && !date && !years).then(|| piece(Kind::Number)).flatten();
    }
    // An address on a network: four small numbers with dots between.
    let dotted: Vec<&str> = word.split('.').collect();
    if dotted.len() == 4
        && dotted
            .iter()
            .all(|g| all_digits(g) && g.len() <= 3 && g.parse::<u16>().is_ok_and(|n| n <= 255))
    {
        return piece(Kind::Number);
    }
    // Letters and digits together. "100mg", "10am" and "2nd" are digits
    // then small letters, and a short everyday word with a number on the
    // end ("iPhone15") is not worth a row; capitals throughout, a long
    // word or a lot of digits is.
    if !word.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return None;
    }
    let letters = word.chars().filter(char::is_ascii_alphabetic).count();
    let digits = word.chars().filter(char::is_ascii_digit).count();
    let unit = {
        let tail = word.trim_start_matches(|c: char| c.is_ascii_digit());
        tail.len() < word.len() && tail.chars().all(|c| c.is_ascii_lowercase())
    };
    let shouting = !word.chars().any(|c| c.is_ascii_lowercase());
    let reference = letters >= 1
        && !unit
        && ((shouting && digits >= 2 && letters + digits >= 5)
            || (digits >= 2 && letters + digits >= 9)
            || (digits >= 4 && letters + digits >= 6));
    reference.then(|| piece(Kind::Reference)).flatten()
}

#[cfg(test)]
mod tests {
    use super::{Kind, find};

    fn found(text: &str) -> Vec<(Kind, String)> {
        find(text).into_iter().map(|p| (p.kind, p.text)).collect()
    }

    fn one(kind: Kind, text: &str) -> Vec<(Kind, String)> {
        vec![(kind, text.to_string())]
    }

    #[test]
    fn picks_out_links_and_emails() {
        assert_eq!(
            found("Map is here (https://example.org/a?b=1). Thanks!"),
            one(Kind::Link, "https://example.org/a?b=1")
        );
        assert_eq!(found("try www.example.com!"), one(Kind::Link, "www.example.com"));
        assert_eq!(found("it's on example.com/menu, I think"), one(Kind::Link, "example.com/menu"));
        assert_eq!(
            found("Send it to <jo.smith+work@mail.example.co.uk>."),
            one(Kind::Email, "jo.smith+work@mail.example.co.uk")
        );
        assert_eq!(found("mailto:hi@example.org"), one(Kind::Email, "hi@example.org"));
    }

    #[test]
    fn picks_out_phone_numbers_however_written() {
        for (text, phone) in [
            ("Call me at (702) 555-0199 tonight", "(702) 555-0199"),
            ("my cell: 702.555.0199.", "702.555.0199"),
            ("it's 702 555 0199 ok?", "702 555 0199"),
            ("7025550199", "7025550199"),
            ("1-800-555-0199 is the helpline", "1-800-555-0199"),
            ("London office +44 20 7946 0958, ask for Sam", "+44 20 7946 0958"),
            ("front desk is 555-0142", "555-0142"),
        ] {
            assert_eq!(found(text), one(Kind::Phone, phone), "{text}");
        }
    }

    #[test]
    fn picks_out_numbers_and_references() {
        for (text, kind, piece) in [
            ("Your order #48291 has shipped", Kind::Number, "48291"),
            ("gate is 4471, park anywhere", Kind::Number, "4471"),
            ("EIN is 12-3456789.", Kind::Number, "12-3456789"),
            ("printer is at 192.168.1.20", Kind::Number, "192.168.1.20"),
            ("Confirmation: LR-20418", Kind::Reference, "LR-20418"),
            ("use WELCOME20 at checkout", Kind::Reference, "WELCOME20"),
            ("tracking 1Z999AA10123456784", Kind::Reference, "1Z999AA10123456784"),
            ("wifi is bluefish42", Kind::Reference, "bluefish42"),
        ] {
            assert_eq!(found(text), one(kind, piece), "{text}");
        }
    }

    #[test]
    fn a_code_comes_first_and_only_once() {
        assert_eq!(
            found("Code 771204. Call 800-555-0199 if this wasn't you."),
            vec![(Kind::Code, "771204".into()), (Kind::Phone, "800-555-0199".into())]
        );
        assert_eq!(found("G-123456 is your Google verification code."), one(Kind::Code, "123456"));
        assert_eq!(found("Your security code: 0042-1187"), one(Kind::Code, "00421187"));
        assert_eq!(
            found("482913 is your code. Or sign in at https://example.org/in"),
            vec![(Kind::Code, "482913".into()), (Kind::Link, "https://example.org/in".into())]
        );
    }

    #[test]
    fn several_pieces_keep_their_order() {
        assert_eq!(
            found("Agent is leasing@example.com or 702-555-0142, reference LR-20418. Portal: example.com/lease"),
            vec![
                (Kind::Email, "leasing@example.com".into()),
                (Kind::Phone, "702-555-0142".into()),
                (Kind::Reference, "LR-20418".into()),
                (Kind::Link, "example.com/lease".into()),
            ]
        );
        assert_eq!(found("48291 and again 48291"), one(Kind::Number, "48291"));
    }

    #[test]
    fn leaves_ordinary_messages_alone() {
        for text in [
            "See you at 7:15 tomorrow",
            "I paid $1234 for it, 50% off",
            "Back on 11/19/2026 or 2026-11-29",
            "Since 2019 we've gone every year, 2020-2026",
            "Take 1000mg at 10am, then the 2nd dose",
            "Only 3 left. Bring 12 chairs and 150 plates",
            "It was 1,250 people",
            "main.rs is the one to read, e.g. the top",
            "ok.so what now",
            "The iPhone15 is fine",
            "Page 4 is the only change.",
            "",
        ] {
            assert_eq!(found(text), vec![], "{text}");
        }
    }
}
