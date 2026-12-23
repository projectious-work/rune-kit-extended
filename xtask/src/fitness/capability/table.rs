//! The pipe tables of a Markdown document, outside fenced code blocks.

/// A row of a table with its 1-based line.
pub struct Row {
    /// The line of the row.
    pub line: usize,
    /// The cells, without the outer pipes and surrounding spaces.
    pub cells: Vec<String>,
}

/// Splits a table line at the pipes that are not escaped.
pub fn cells(line: &str) -> Vec<String> {
    let line = line.trim();
    let line = line.strip_prefix('|').unwrap_or(line);
    let line = match line.strip_suffix('|') {
        Some(inner) if !inner.ends_with('\\') => inner,
        _ => line,
    };
    let mut out = vec![String::new()];
    let mut escaped = false;
    for c in line.chars() {
        if c == '|' && !escaped {
            out.push(String::new());
        } else if let Some(cell) = out.last_mut() {
            cell.push(c);
        }
        escaped = c == '\\' && !escaped;
    }
    out.iter().map(|c| c.trim().to_string()).collect()
}

/// Whether `line` is the line of dashes below a header.
fn delimiter(line: &str) -> bool {
    line.contains('-') && line.chars().all(|c| "|-: \t".contains(c))
}

/// Whether `line` ends a table: it is blank or begins another block.
fn ends_table(line: &str) -> bool {
    let line = line.trim_start();
    line.is_empty() || ["#", ">", "```", "~~~"].iter().any(|p| line.starts_with(p))
}

/// The rows of every table of `document` whose header cells are `header`.
pub fn with_header(document: &str, header: &[String]) -> Vec<Vec<Row>> {
    let lines: Vec<&str> = document.lines().collect();
    let mut out = Vec::new();
    let mut fence: Option<&str> = None;
    let mut i = 0;
    while i < lines.len() {
        let start = lines[i].trim_start();
        if let Some(mark) = fence {
            fence = (!start.starts_with(mark)).then_some(mark);
        } else if let Some(mark) = ["```", "~~~"].into_iter().find(|m| start.starts_with(m)) {
            fence = Some(mark);
        } else if cells(lines[i]) == header && lines.get(i + 1).is_some_and(|l| delimiter(l)) {
            let rows = lines.iter().enumerate().skip(i + 2);
            let rows: Vec<Row> = rows
                .take_while(|(_, l)| !ends_table(l))
                .map(|(n, l)| Row {
                    line: n + 1,
                    cells: cells(l),
                })
                .collect();
            i += 1 + rows.len();
            out.push(rows);
        }
        i += 1;
    }
    out
}
