//! A part of a plane that is shown a second time, larger and beside the first.

use super::range;
use crate::model::base::ModelError;

/// The part of a chart of points and functions that a second picture shows larger. A frame marks it
/// in the chart, and two lines join the frame and the second picture.
#[derive(Clone, Debug, PartialEq)]
pub struct Detail {
    title: String,
    x: [f64; 2],
    y: [f64; 2],
}

impl Detail {
    /// What lies between these ends of both axes.
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidDomain`] for ends without room between them.
    pub fn new(x: [f64; 2], y: [f64; 2]) -> Result<Detail, ModelError> {
        range(x[0], x[1])?;
        range(y[0], y[1])?;
        Ok(Detail {
            title: String::new(),
            x,
            y,
        })
    }

    /// What stands above the second picture.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Detail {
        self.title = title.into();
        self
    }

    /// What stands above the second picture.
    pub fn name(&self) -> &str {
        &self.title
    }

    /// The ends of the horizontal and of the vertical axis.
    pub fn ends(&self) -> [[f64; 2]; 2] {
        [self.x, self.y]
    }
}
