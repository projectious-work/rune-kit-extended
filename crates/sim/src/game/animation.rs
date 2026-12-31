//! Pictures that follow each other.

use std::time::Duration;

use crate::SimError;

/// The most pictures of a [`Clip`] or a [`SpriteSheet`].
const MAX_PICTURES: u32 = 65_536;

/// One image that holds pictures of the same size in rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpriteSheet {
    columns: u32,
    rows: u32,
}

impl SpriteSheet {
    /// A sheet with this many pictures beside and below each other.
    pub fn new(columns: u32, rows: u32) -> Result<SpriteSheet, SimError> {
        let count = columns.saturating_mul(rows);
        if count == 0 {
            return Err(SimError::InvalidNumber {
                what: "number of pictures",
            });
        }
        if count > MAX_PICTURES {
            return Err(too_many());
        }
        Ok(SpriteSheet { columns, rows })
    }

    /// How many pictures the sheet has.
    pub fn len(&self) -> u32 {
        self.columns * self.rows
    }

    /// Never: a sheet has at least one picture.
    pub fn is_empty(&self) -> bool {
        false
    }

    /// Where a picture is, as `[left, top, right, bottom]` in parts of the image from 0 to 1. The
    /// pictures count from 0, row by row.
    pub fn region(&self, picture: u32) -> Option<[f32; 4]> {
        if picture >= self.len() {
            return None;
        }
        let (x, y) = (picture % self.columns, picture / self.columns);
        let part = |n: u32, of: u32| n as f32 / of as f32;
        Some([
            part(x, self.columns),
            part(y, self.rows),
            part(x + 1, self.columns),
            part(y + 1, self.rows),
        ])
    }
}

/// What comes after the last picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Repeat {
    /// The last picture stays.
    Once,
    /// It starts again.
    Loop,
    /// It goes back and forth.
    BackAndForth,
}

/// Pictures with the time that each one shows. Which one shows depends on simulated time alone, so
/// pausing, speeding up and repeating a run work for pictures too.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clip {
    pictures: Vec<(u32, Duration)>,
    total: Duration,
    repeat: Repeat,
}

impl Clip {
    /// Pictures that each show for `each`.
    pub fn new(
        pictures: impl IntoIterator<Item = u32>,
        each: Duration,
        repeat: Repeat,
    ) -> Result<Clip, SimError> {
        Clip::timed(pictures.into_iter().map(|p| (p, each)), repeat)
    }

    /// Pictures with times of their own.
    pub fn timed(
        pictures: impl IntoIterator<Item = (u32, Duration)>,
        repeat: Repeat,
    ) -> Result<Clip, SimError> {
        let most = MAX_PICTURES as usize;
        let pictures: Vec<_> = pictures.into_iter().take(most + 1).collect();
        if pictures.len() > most {
            return Err(too_many());
        }
        let shown = |(_, time): &(u32, Duration)| !time.is_zero();
        let total = pictures
            .iter()
            .try_fold(Duration::ZERO, |sum, (_, time)| sum.checked_add(*time));
        match total {
            Some(total) if !pictures.is_empty() && pictures.iter().all(shown) => Ok(Clip {
                pictures,
                total,
                repeat,
            }),
            _ => Err(SimError::InvalidNumber {
                what: "time of a picture",
            }),
        }
    }

    /// How long all pictures take once.
    pub fn length(&self) -> Duration {
        self.total
    }

    /// The picture at `since` the start of the clip.
    pub fn picture(&self, since: Duration) -> u32 {
        let total = self.total.as_nanos();
        let since = since.as_nanos();
        let at = match self.repeat {
            Repeat::Once => since.min(total - 1),
            Repeat::Loop => since % total,
            Repeat::BackAndForth => {
                let at = since % (2 * total);
                at.min(2 * total - 1 - at)
            }
        };
        let mut end = 0;
        let shown = self.pictures.iter().find(|(_, time)| {
            end += time.as_nanos();
            at < end
        });
        // `at` lies before the total, and a clip has at least one picture.
        shown.or(self.pictures.last()).map_or(0, |(p, _)| *p)
    }

    /// Whether the clip has shown everything. One that repeats never has.
    pub fn is_over(&self, since: Duration) -> bool {
        self.repeat == Repeat::Once && since >= self.total
    }
}

fn too_many() -> SimError {
    SimError::LimitExceeded {
        what: "pictures",
        limit: u64::from(MAX_PICTURES),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn gbl010_a_sheet_knows_its_pictures() {
        let sheet = SpriteSheet::new(4, 2).unwrap();
        assert_eq!(sheet.region(0), Some([0.0, 0.0, 0.25, 0.5]));
        assert_eq!(sheet.region(7), Some([0.75, 0.5, 1.0, 1.0]));
        assert_eq!(sheet.region(8), None);
        assert!(SpriteSheet::new(0, 3).is_err());
        assert!(SpriteSheet::new(u32::MAX, 2).is_err());
    }

    #[test]
    fn gbl011_the_picture_follows_time() {
        let shown = |repeat| {
            let clip = Clip::new([5, 6, 7], ms(10), repeat).unwrap();
            (0..7)
                .map(|n| clip.picture(ms(n * 10 + 5)))
                .collect::<Vec<_>>()
        };
        assert_eq!(shown(Repeat::Once), [5, 6, 7, 7, 7, 7, 7]);
        assert_eq!(shown(Repeat::Loop), [5, 6, 7, 5, 6, 7, 5]);
        assert_eq!(shown(Repeat::BackAndForth), [5, 6, 7, 7, 6, 5, 5]);
        let clip = Clip::timed([(1, ms(10)), (2, ms(90))], Repeat::Once).unwrap();
        assert_eq!((clip.picture(ms(10)), clip.length()), (2, ms(100)));
        assert!(!clip.is_over(ms(99)) && clip.is_over(ms(100)));
        assert!(clip.picture(Duration::MAX) == 2);
    }

    #[test]
    fn gbl012_impossible_clips_are_refused() {
        assert!(Clip::new([], ms(1), Repeat::Loop).is_err());
        assert!(Clip::new([1], Duration::ZERO, Repeat::Loop).is_err());
        assert!(Clip::new([1, 2], Duration::MAX, Repeat::Loop).is_err());
        let endless = Clip::new(0.., ms(1), Repeat::Loop);
        assert_eq!(endless.unwrap_err().code(), "limit_exceeded");
    }
}
