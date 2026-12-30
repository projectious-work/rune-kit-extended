//! A table of an SQLite file, sorted and read in blocks, as the data grid asks for them.
//!
//! `cargo run -p rune-kit-extended-adapter-sqlite --example cities`
#![expect(
    clippy::print_stdout,
    reason = "the example shows its result in the terminal"
)]

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::grid::{
    Capabilities, RemoteLimits, RemoteRows, RowSource, SortSpec, ViewConfig,
};
use rune_kit_extended_adapter_sqlite::rusqlite::Connection;
use rune_kit_extended_adapter_sqlite::{Kind, SqliteTable, Table};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // An application opens its own file here, with `Connection::open`.
    let file = Connection::open_in_memory()?;
    file.execute_batch(
        "CREATE TABLE city (key INTEGER PRIMARY KEY, name TEXT, people INTEGER);
         INSERT INTO city (name, people) VALUES
           ('Aachen', 249000), ('Bonn', 331000), ('Celle', 70000), ('Dresden', 563000);",
    )?;
    let (name, people) = (Id::new("name"), Id::new("people"));
    let table = Table::new("city", "key")
        .column(name.clone(), "name", Kind::Text)
        .column(people.clone(), "people", Kind::Integer);
    let cities = SqliteTable::new(file, table)?;

    let mut rows = RemoteRows::new(cities.columns(), Capabilities::ALL, RemoteLimits::default());
    // What the user set in the grid: the largest city first.
    let mut arrangement = ViewConfig::default();
    arrangement.sort.push(SortSpec {
        column: people.clone(),
        descending: true,
    });
    rows.arrange(&arrangement);
    // The grid says which rows it is about to show. A real application reads on a thread of its own.
    for request in rows.need(0, 20).load {
        let block = cities.read(&request)?;
        if rows.answer(request.request_id, block).is_err() {
            return Err("the answer does not fit the request".into());
        }
    }
    for row in 0..rows.len() {
        println!(
            "{:?} {:?}",
            rows.value(row, &name),
            rows.value(row, &people)
        );
    }
    Ok(())
}
