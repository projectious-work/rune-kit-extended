//! Values that a group can change for itself, and the memory of what they were outside it.

/// How deep a value was set. 1 is outside all groups.
pub(crate) type Level = u16;

const PAGE: usize = 256;

/// 256 values, each with its level.
type Page<T> = Box<[(T, Level)]>;

/// Numbered values; those that were never set cost nothing.
pub(crate) struct Table<T> {
    pages: Vec<Option<Page<T>>>,
    default: fn(u32) -> T,
}

impl<T: Clone> Table<T> {
    pub fn new(default: fn(u32) -> T) -> Table<T> {
        Table {
            pages: Vec::new(),
            default,
        }
    }

    pub fn get(&self, index: u32) -> T {
        self.cell(index)
            .map_or_else(|| (self.default)(index), |c| c.0.clone())
    }

    /// The value, if its page was used.
    pub fn value(&self, index: u32) -> Option<&T> {
        self.cell(index).map(|c| &c.0)
    }

    pub fn level(&self, index: u32) -> Level {
        self.cell(index).map_or(1, |c| c.1)
    }

    fn cell(&self, index: u32) -> Option<&(T, Level)> {
        let index = index as usize;
        self.pages.get(index / PAGE)?.as_ref()?.get(index % PAGE)
    }

    /// All values of the pages that were used, in order.
    pub fn cells(&self) -> impl Iterator<Item = (u32, &T)> {
        let pages = (0_u32..).step_by(PAGE).zip(&self.pages);
        pages.flat_map(|(first, p)| {
            let cells = p.iter().flat_map(|p| p.iter());
            (first..).zip(cells.map(|c| &c.0))
        })
    }

    /// A value that was set, to change it in place at its level.
    pub fn value_mut(&mut self, index: u32) -> Option<&mut T> {
        let index = index as usize;
        let page = self.pages.get_mut(index / PAGE)?.as_mut()?;
        page.get_mut(index % PAGE).map(|c| &mut c.0)
    }

    /// Sets a value and gives back the one before with its level.
    pub fn replace(&mut self, index: u32, value: T, level: Level) -> (T, Level) {
        let page = index as usize / PAGE;
        if self.pages.len() <= page {
            self.pages.resize_with(page + 1, || None);
        }
        let default = self.default;
        let cells = self.pages[page].get_or_insert_with(|| {
            let first = index - index % 256;
            (first..first + 256).map(|i| (default(i), 1)).collect()
        });
        std::mem::replace(&mut cells[index as usize % PAGE], (value, level))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unset_values_are_the_default() {
        let mut t = Table::new(|i| i * 2);
        assert_eq!(t.get(70_000), 140_000);
        assert_eq!(t.replace(300, 1, 2), (600, 1));
        assert_eq!((t.get(300), t.level(300), t.get(301)), (1, 2, 602));
    }
}
