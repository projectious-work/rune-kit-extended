//! Gives out finished pages.

use crate::arith::MAX_DIMEN;
use crate::engine::Machine;
use crate::host::Run;
use crate::node::{BoxNode, Node, Whatsit};
use crate::param::at;
use std::rc::Rc;

impl Machine<'_> {
    /// `\shipout`: carries out what waited for the page.
    pub fn ship_out(&mut self, page: &Rc<BoxNode>) -> Run<()> {
        let tracing = self.values.int(at::TRACINGOUTPUT) > 0;
        if tracing {
            self.log_line("\nCompleted box being shipped out")?;
        }
        let last = (1..10)
            .rev()
            .find(|n| self.values.int(*n) != 0)
            .unwrap_or(0);
        let counts: Vec<String> = (0..=last).map(|n| self.values.int(n).to_string()).collect();
        let space = if self.streams.log.ends_with('\n') || self.streams.log.is_empty() {
            ""
        } else {
            " "
        };
        self.log(&format!("{space}[{}", counts.join(".")))?;
        if tracing {
            let text = self.box_text(&Node::Box(page.clone()));
            self.log(&format!("]{text}\n\n"))?;
        }
        let (h, v) = (
            i64::from(self.values.dimen(at::HOFFSET)),
            i64::from(self.values.dimen(at::VOFFSET)),
        );
        let (height, depth) = (i64::from(page.height), i64::from(page.depth));
        let most = i64::from(MAX_DIMEN);
        if height > most
            || depth > most
            || height + depth + v > most
            || i64::from(page.width) + h > most
        {
            self.error("Huge page cannot be shipped out")?;
            if !tracing {
                let text = self.box_text(&Node::Box(page.clone()));
                self.log_line(&format!("The following box has been deleted:{text}\n\n"))?;
            }
        } else {
            self.ship_list(&page.list)?;
            self.page.shipped = self.page.shipped.saturating_add(1);
        }
        if !tracing {
            self.log("]")?;
        }
        self.page.dead_cycles = 0;
        Ok(())
    }

    fn ship_list(&mut self, list: &[Node]) -> Run<()> {
        for node in list {
            match node {
                Node::Box(b) => self.ship_list(&b.list)?,
                Node::Discretionary(d) => self.ship_list(&d.whole)?,
                Node::Whatsit(what) => self.ship_whatsit(what)?,
                _ => {}
            }
        }
        Ok(())
    }

    fn ship_whatsit(&mut self, what: &Whatsit) -> Run<()> {
        self.step()?;
        self.write_out(what)
    }
}
