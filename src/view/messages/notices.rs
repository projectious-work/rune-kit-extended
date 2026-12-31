//! `NoticeMessages`: the texts of the notification center and of the activity history.

use rune_kit::{Kit, KitExt};

/// The texts of `view::notices`, in English by default. The `Kit` carries them, so a host replaces
/// them once with `Kit::with_ext`.
#[derive(Clone, Debug, PartialEq)]
pub struct NoticeMessages {
    /// The name of the list of messages and the title of its popover.
    pub center: String,
    /// The bell while nothing is unread.
    pub bell: String,
    /// The bell with unread messages; knows `{count}`.
    pub bell_unread: String,
    /// The name of the choice between all and unread messages.
    pub filter: String,
    /// All messages.
    pub filter_all: String,
    /// The unread ones; knows `{count}`.
    pub filter_unread: String,
    /// The button that marks all messages as read.
    pub read_all: String,
    /// The button that removes all messages.
    pub clear: String,
    /// The button that marks one message as read; knows `{title}`.
    pub mark_read: String,
    /// The button that marks one message as unread; knows `{title}`.
    pub mark_unread: String,
    /// The button that removes one message; knows `{title}`.
    pub remove: String,
    /// The name of an unread message; knows `{title}`.
    pub unread: String,
    /// Shown without messages.
    pub empty: String,
    /// Shown when all messages are read and only unread ones are asked for.
    pub empty_unread: String,
    /// Shown when there are more messages than the list holds; knows `{shown}` and `{count}`.
    pub limited: String,
    /// The levels, for a screen reader.
    pub level_info: String,
    /// See [`NoticeMessages::level_info`].
    pub level_success: String,
    /// See [`NoticeMessages::level_info`].
    pub level_warning: String,
    /// See [`NoticeMessages::level_info`].
    pub level_error: String,
    /// The day of the clock.
    pub today: String,
    /// The day before it.
    pub yesterday: String,
    /// Any other day; knows `{day}`, `{month}` and `{year}`.
    pub date: String,
    /// The names of the twelve months.
    pub months: [String; 12],
    /// A time of day; knows `{hour}` from 0 to 23 and `{minute}` with two digits.
    pub time: String,
    /// The name of the list of activities.
    pub activity: String,
    /// The name of the choice of a person.
    pub activity_filter: String,
    /// The activities of everybody.
    pub activity_everyone: String,
    /// The button that opens what an activity is about; knows `{target}`.
    pub activity_open: String,
    /// The button that loads earlier activities.
    pub activity_more: String,
    /// Shown while they load.
    pub activity_loading: String,
    /// Shown when loading failed.
    pub activity_failed: String,
    /// The button that loads them again.
    pub activity_retry: String,
    /// Shown without activities.
    pub activity_empty: String,
}

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

impl Default for NoticeMessages {
    fn default() -> NoticeMessages {
        NoticeMessages {
            center: "Notifications".into(),
            bell: "Notifications".into(),
            bell_unread: "Notifications, {count} unread".into(),
            filter: "Which notifications".into(),
            filter_all: "All".into(),
            filter_unread: "Unread ({count})".into(),
            read_all: "Mark all as read".into(),
            clear: "Remove all".into(),
            mark_read: "Mark as read: {title}".into(),
            mark_unread: "Mark as unread: {title}".into(),
            remove: "Remove: {title}".into(),
            unread: "Unread: {title}".into(),
            empty: "No notifications".into(),
            empty_unread: "Everything is read".into(),
            limited: "The newest {shown} of {count} notifications".into(),
            level_info: "Information".into(),
            level_success: "Success".into(),
            level_warning: "Warning".into(),
            level_error: "Error".into(),
            today: "Today".into(),
            yesterday: "Yesterday".into(),
            date: "{day} {month} {year}".into(),
            months: MONTHS.map(String::from),
            time: "{hour}:{minute}".into(),
            activity: "Activities".into(),
            activity_filter: "Whose activities".into(),
            activity_everyone: "Everyone".into(),
            activity_open: "Open {target}".into(),
            activity_more: "Show earlier activities".into(),
            activity_loading: "Loading earlier activities".into(),
            activity_failed: "The earlier activities could not be loaded".into(),
            activity_retry: "Try again".into(),
            activity_empty: "No activities".into(),
        }
    }
}

impl KitExt for NoticeMessages {
    fn derive(_: &Kit) -> NoticeMessages {
        NoticeMessages::default()
    }
}
