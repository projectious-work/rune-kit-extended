//! The rows of a conversation: its messages with the separators between them.

use super::message::TalkMessage;
use crate::model::base::Id;
use crate::model::time::{Instant, Zone};

/// Messages of one person that follow within this time are joined.
const JOINED: i64 = 5 * 60_000;
const DAY: i64 = 24 * 60 * 60_000;

/// One row of a conversation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Row {
    /// What lies before the first message: a wait, a failure or nothing.
    Older,
    /// A new day, counted from 1970-01-01.
    Day(i64),
    /// From here on the user has read nothing.
    Unread,
    /// The message at this place. A joined one shows neither author nor time again.
    Message { at: usize, joined: bool },
}

/// The day of an instant in a zone, counted from 1970-01-01.
pub(crate) fn day(zone: &Zone, at: Instant) -> i64 {
    zone.wall_millis(at).div_euclid(DAY)
}

fn joins(before: &TalkMessage, next: &TalkMessage) -> bool {
    let gap = next.sent.millis() - before.sent.millis();
    before.author.id() == next.author.id()
        && !before.deleted
        && !next.deleted
        && next.quote.is_none()
        && (0..=JOINED).contains(&gap)
}

/// The rows of these messages, which stand in the order of time. `unread` is the first message that
/// the user has not read, `older` whether something stands before the first.
pub(crate) fn rows(
    messages: &[TalkMessage],
    zone: &Zone,
    unread: Option<&Id>,
    older: bool,
) -> Vec<Row> {
    let mut out = Vec::with_capacity(messages.len() + 8);
    if older {
        out.push(Row::Older);
    }
    let mut last: Option<(&TalkMessage, i64)> = None;
    for (at, message) in messages.iter().enumerate() {
        let today = day(zone, message.sent);
        let new_day = last.is_none_or(|(_, day)| day != today);
        if new_day {
            out.push(Row::Day(today));
        }
        let first_unread = unread == Some(&message.id);
        if first_unread {
            out.push(Row::Unread);
        }
        let follows = last.is_some_and(|(before, _)| joins(before, message));
        let joined = follows && !new_day && !first_unread;
        out.push(Row::Message { at, joined });
        last = Some((message, today));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::base::Person;
    use crate::model::talk::TalkQuote;

    fn message(id: &str, who: &str, at: &str) -> Option<TalkMessage> {
        let at = Instant::parse(&format!("2027-01-0{at}:00Z"))?;
        let who = Person::new(Id::new(who), who);
        Some(TalkMessage::new(id, who, at, "x"))
    }

    fn read(messages: &[TalkMessage], unread: Option<&str>) -> String {
        let unread = unread.map(Id::new);
        let zone = Zone::new("Europe/Berlin").ok();
        let zone = zone.unwrap_or_else(Zone::utc);
        let sign = |row: &Row| match row {
            Row::Older => '^',
            Row::Day(_) => '|',
            Row::Unread => '!',
            Row::Message { joined, .. } => {
                if *joined {
                    'j'
                } else {
                    'M'
                }
            }
        };
        let rows = rows(messages, &zone, unread.as_ref(), false);
        rows.iter().map(sign).collect()
    }

    #[test]
    fn tlk010_messages_of_one_person_are_joined_within_a_day() {
        let all: Vec<_> = [
            ("1", "ann", "1T22:57"),
            ("2", "ann", "1T22:58"),
            // Another day in Berlin.
            ("3", "ann", "1T23:00"),
            ("4", "bob", "1T23:01"),
            ("5", "ann", "1T23:02"),
            ("6", "ann", "1T23:07"),
            ("7", "ann", "1T23:13"),
        ]
        .into_iter()
        .filter_map(|(id, who, at)| message(id, who, at))
        .collect();
        assert_eq!(read(&all, None), "|Mj|MMMjM");
        assert_eq!(read(&all, Some("6")), "|Mj|MMM!MM");
        assert_eq!(read(&all, Some("gone")), "|Mj|MMMjM");
    }

    #[test]
    fn tlk010_a_quote_and_a_deleted_message_stand_alone() {
        let made = ["1T10:00", "1T10:01", "1T10:02", "1T10:03"];
        let made = made.iter().enumerate();
        let mut all: Vec<_> = made
            .filter_map(|(at, time)| message(&at.to_string(), "ann", time))
            .collect();
        all[1] = all[1]
            .clone()
            .quote(TalkQuote::new(Id::new("0"), "Ann", "x"));
        all[2].deleted = true;
        assert_eq!(read(&all, None), "|MMMM");
    }
}
