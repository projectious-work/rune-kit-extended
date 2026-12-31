//! The time zone of a view (`GNT-009`). Its rules come from the database built into the release
//! (`RKA-037`); the system's zone is never read (`RKA-036`).

use jiff::tz::TimeZone;

use super::{Date, Instant};
use crate::model::base::ModelError;

/// The length of a day of wall-clock time, in milliseconds.
pub const DAY_MS: i64 = 86_400_000;

/// A time zone that the host names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Zone(TimeZone);

impl Zone {
    /// Coordinated universal time.
    pub fn utc() -> Zone {
        Zone(TimeZone::UTC)
    }

    /// The zone with this name, such as `Europe/Berlin`.
    ///
    /// # Errors
    ///
    /// [`ModelError::UnknownZone`] for a name that the built-in database does not have.
    pub fn new(name: &str) -> Result<Zone, ModelError> {
        TimeZone::get(name)
            .map(Zone)
            .map_err(|_| ModelError::UnknownZone)
    }

    /// The name in the time zone database, such as `Europe/Berlin`.
    pub fn name(&self) -> Option<&str> {
        self.0.iana_name()
    }

    /// The date and the time of day of an instant here, as wall-clock milliseconds since
    /// 1970-01-01 00:00: every day counts as 24 hours, also one with a change of the clock.
    pub fn wall_millis(&self, instant: Instant) -> i64 {
        let local = self.0.to_datetime(instant.0);
        let seconds = i64::from(local.hour()) * 3600
            + i64::from(local.minute()) * 60
            + i64::from(local.second());
        let millis = i64::from(local.millisecond());
        Date(local.date()).day_number() * DAY_MS + seconds * 1000 + millis
    }

    /// The instant of a wall-clock time here, in milliseconds since 1970-01-01 00:00. A time that
    /// a change of the clock skips gives the one after the gap, a time that occurs twice the
    /// earlier one.
    pub fn instant_of_wall(&self, wall: i64) -> Option<Instant> {
        let date = Date::from_day_number(wall.div_euclid(DAY_MS))?.0;
        let rest = jiff::SignedDuration::from_millis(wall.rem_euclid(DAY_MS));
        let time = jiff::civil::Time::midnight().checked_add(rest).ok()?;
        self.0
            .to_timestamp(date.to_datetime(time))
            .ok()
            .map(Instant)
    }
}
