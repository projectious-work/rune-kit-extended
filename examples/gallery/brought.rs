//! What each part of the gallery brings (`loading.rs`): the state and the views of the pages of one
//! group of the navigation. A new page adds its view and its state to the part of its group.
//!
//! Only the parts themselves may name what is here. A name in the frame or on the start page would
//! bring the code into the first file that a browser loads.

use rune::{Cx, El};
use rune_kit_extended::rune_kit::Kit;

use super::catalog;
use super::loading::Brought;
#[cfg(not(rune_wasm_split))]
use super::loading::PARTS;
use super::{
    Benches, Gallery, Page, Plots, Video, algorithms, appointments, benches, biology, board,
    bookings, budget, canvas, charts, chemistry, chess, chords, compare, conversation, delivery,
    diagrams, docking, drawings, editors, entries, exchange, export, file_manager, folio,
    form_design, formula_input, formulas, graphs, inputs, latex, live_demo, logs, mailbox, maps,
    marked, network, notices, parts, patterns, phones, pivot, planning, plot_view, printing,
    references, ribbon, rules, services, shared_plan, shares, space, special, spreadsheet,
    standard_components, statistics, tabled, tables, talks, task_list, tours, trends, versions,
    viewers, whiteboard, workbench, workload, works,
};

/// Every part, in the order of `PARTS`.
#[cfg(not(rune_wasm_split))]
pub static ALL: [&Brought; PARTS.len()] = [
    &WORKBENCHES,
    &FRAME,
    &COMPONENTS,
    &DATA,
    &DOCUMENTS,
    &SYSTEMS,
    &CHARTS,
    &PLANNING,
    &DRAWINGS,
    &NOTATION,
    &INTERNALS,
    &RUNE,
];

/// The menus of the export buttons, above the pages that have some.
fn menus(state: &Gallery, _: &Kit) -> Vec<El> {
    export::menus(state)
}

/// Whether the window is narrow, for the pages that change then.
fn narrow(cx: &mut Cx<Gallery>) -> bool {
    cx.window_size().0 < space::NARROW
}

pub static WORKBENCHES: Brought = Brought {
    prepare: |g| {
        g.benches.fill(Benches::new);
        g.workbench = workbench::Workbench::new().map(Box::new);
    },
    page: |g, cx, k, _, _| Some(benches::page(g, k, cx.window_size().0)),
    head: |k| Some(benches::commands_button(k)),
    layers: |g, k| {
        let mut layers = export::menus(g);
        layers.extend(benches::palette(g, k));
        layers
    },
    key: benches::on_key,
    paste: benches::paste,
    ..Brought::NOTHING
};

pub static FRAME: Brought = Brought {
    prepare: |g| {
        g.docking = docking::Desk::new().map(Box::new);
        g.editor.fill(ribbon::Desk::new);
        g.news.fill(notices::News::new);
        g.counter.fill(tours::Counter::new);
    },
    page: |g, _, k, page, _| {
        Some(match page {
            Page::Docking => docking::page(g, k),
            Page::Ribbon => ribbon::page(g, k),
            Page::Notifications => notices::notifications(g, k),
            Page::Activity => notices::activity(g, k),
            Page::Tours => tours::page(g, k),
            _ => return None,
        })
    },
    layers: menus,
    ..Brought::NOTHING
};

pub static COMPONENTS: Brought = Brought {
    prepare: |g| {
        g.patterns.fill(patterns::Patterns::new);
        g.versions.fill(versions::Versions::new);
        g.inputs.fill(inputs::Inputs::new);
        g.entries.fill(entries::Entries::new);
        g.talk.fill(conversation::Talk::new);
        g.camp.fill(form_design::Camp::new);
        g.rules.fill(rules::Rules::new);
        g.talks.fill(talks::Talks::new);
        g.post.fill(mailbox::Post::new);
        // The page of the phones shows the orders as cards and a chart.
        g.phones.fill(phones::Phones::new);
        g.parts.fill(parts::Parts::new);
        fill_charts(g);
    },
    page: |g, cx, k, page, _| {
        Some(match page {
            Page::Conversation => conversation::page(g, k),
            Page::Talks => talks::page(g, k, &mut Vec::new()),
            Page::Questions => talks::questions(g, k, &mut Vec::new()),
            Page::Mailbox => mailbox::page(g, k, &mut Vec::new()),
            Page::Phones => phones::page(g, cx, k),
            Page::FormDesigner => form_design::page(g, k),
            _ => return None,
        })
    },
    example: |g, k, page, id| {
        let view = match page {
            Page::Forms => catalog::forms(id)?,
            Page::Properties => catalog::properties(id)?,
            Page::Navigation => catalog::navigation(id)?,
            Page::Commands => catalog::commands(id)?,
            Page::States => catalog::states(id)?,
            Page::Approvals => catalog::approvals(id)?,
            Page::Rules => catalog::rules(id)?,
            Page::Versions => catalog::versions(id)?,
            _ => return None,
        };
        Some(view(g, k))
    },
    layers: |g, k| {
        let mut layers = patterns::palette(g, k);
        layers.extend(versions::question(g, k));
        layers.extend(form_design::layer(g, k));
        layers.extend(talks::layers(g, k));
        if g.page() == Page::Mailbox {
            drop(mailbox::page(g, k, &mut layers));
        }
        layers.extend(export::menus(g));
        layers
    },
    key: patterns::on_key,
    frame: Gallery::talk_frame,
    ..Brought::NOTHING
};

pub static DATA: Brought = Brought {
    prepare: |g| {
        g.parts.fill(parts::Parts::new);
        g.totals = pivot::Totals::new().map(Box::new);
        g.tables = tables::Tables::new().map(Box::new);
    },
    page: |g, cx, k, page, _| {
        Some(match page {
            Page::DataGrid => parts::grid_page(g, k),
            Page::RemoteGrid => super::remote::page(g, k),
            Page::Pivot => pivot::page(g, k),
            Page::TaskList => task_list::page(g, k, cx.window_size().0),
            Page::Budget => budget::page(g, k, cx.window_size().0),
            _ => return None,
        })
    },
    layers: menus,
    paste: |g, text, tx| match g.page() {
        Page::DataGrid => parts::paste(g, text, tx),
        Page::RemoteGrid => super::remote::paste(g, text, tx),
        Page::Budget => budget::paste(g, text, tx),
        _ => {}
    },
    ..Brought::NOTHING
};

pub static DOCUMENTS: Brought = Brought {
    prepare: |g| {
        g.parts.fill(parts::Parts::new);
        g.editors.fill(editors::Editors::new);
        g.diagrams.fill(diagrams::Diagrams::new);
        g.viewers.fill(viewers::Viewers::new);
        g.sketch.fill(canvas::Sketch::new);
        g.whiteboard.fill(whiteboard::Whiteboard::new);
        g.file_manager.fill(file_manager::Files::new);
        g.marked.fill(marked::Marked::new);
        g.export = export::Exports::new().map(Box::new);
        g.printing = printing::Printing::new().map(Box::new);
    },
    page: |g, _, k, page, _| {
        Some(match page {
            Page::Documents => parts::document_page(g, k),
            Page::MarkdownEditor | Page::BlockEditor => editors::page(g, k),
            Page::Comments => editors::comments::page(g, k, &mut Vec::new()),
            Page::Together => editors::together::page(g, k, &mut Vec::new()),
            Page::JsonTree => viewers::json_page(g, k),
            Page::ImageEditing => viewers::editor_page(g, k),
            Page::FileManager => file_manager::page(g, k),
            Page::Marks => marked::page(g, k),
            Page::Paged => viewers::offer_page(g, k),
            Page::Print => printing::page(g, k),
            Page::Canvas => canvas::page(g, k),
            Page::Whiteboard => whiteboard::page(g, k),
            _ => return None,
        })
    },
    example: |g, k, page, id| {
        let view = match page {
            Page::Diagrams => catalog::diagrams(id)?,
            Page::Images => catalog::images(id)?,
            Page::Export => catalog::export(id)?,
            _ => return None,
        };
        Some(view(g, k))
    },
    layers: |g, k| {
        let mut layers = editors::layers(g, k);
        layers.extend(export::menus(g));
        layers.extend(file_manager::question(g, k));
        layers
    },
    everywhere: |g, k| {
        let mut layers: Vec<El> = export::layer(g, k).into_iter().collect();
        layers.extend(printing::layer(g, k));
        layers
    },
    frame: Gallery::canvas_frame,
    ..Brought::NOTHING
};

pub static SYSTEMS: Brought = Brought {
    prepare: |g| {
        g.graphs.fill(graphs::Graphs::default);
        g.logs.fill(logs::Logs::new);
        g.services.fill(services::Services::new);
    },
    page: |g, cx, k, page, _| {
        Some(match page {
            Page::Logs => logs::page(g, k, narrow(cx)),
            Page::Services => services::page(g, k, narrow(cx)),
            Page::Networks | Page::Hierarchy | Page::Topology | Page::NodeEditor => {
                graphs::page(g, k, page)
            }
            _ => return None,
        })
    },
    opened: |g, _| {
        let page = g.page();
        g.graphs.open(page);
    },
    layers: menus,
    frame: Gallery::logs_frame,
    ..Brought::NOTHING
};

pub static CHARTS: Brought = Brought {
    prepare: |g| {
        fill_charts(g);
        g.tabled = tabled::Tabled::new();
        g.sparklines.fill(charts::sparkline_data);
        g.live = live_demo::LiveDemo::new().ok().map(Box::new);
        g.delivery = delivery::DeliveryCharts::new().map(Box::new);
        g.shares = shares::Shares::new(&g.tabled).map(Box::new);
        g.special = special::Special::new(&g.tabled).map(Box::new);
        g.maps = maps::Maps::new(&g.tabled).map(Box::new);
        g.compare = compare::Compare::new(&g.tabled).map(Box::new);
        g.trends = trends::Trends::new(&g.tabled).map(Box::new);
        g.spreadsheet = spreadsheet::Spreadsheet::new(&g.tabled).map(Box::new);
    },
    page: |g, _, k, page, _| (page == Page::ChartBuilder).then(|| special::builder(g, k)),
    example: |g, k, page, id| {
        let view = match page {
            Page::Sparklines => catalog::sparklines(id)?,
            Page::Charts => catalog::charts(id)?,
            Page::Live => catalog::live(id)?,
            Page::Price => catalog::price(id)?,
            Page::Statistical => catalog::statistical(id)?,
            Page::Delivery => catalog::delivery(id)?,
            Page::Shares => catalog::shares(id)?,
            Page::Goals => catalog::goals(id)?,
            Page::Distributions => catalog::distributions(id)?,
            Page::Ranges => catalog::ranges(id)?,
            Page::Scientific => catalog::scientific(id)?,
            Page::Functions => catalog::functions(id)?,
            Page::Directions => catalog::directions(id)?,
            Page::Maps => catalog::maps(id)?,
            Page::Compare => catalog::compare(id)?,
            Page::Trends => catalog::trends(id)?,
            Page::Spreadsheet => catalog::spreadsheet(id)?,
            Page::Pies => catalog::pies(id)?,
            _ => return None,
        };
        Some(view(g, k))
    },
    layers: menus,
    paste: |g, text, tx| match g.page() {
        Page::Sparklines => charts::paste_sparklines(g, text, tx),
        Page::Charts => charts::paste(g, text, tx),
        Page::Price => charts::paste_prices(g, text, tx),
        Page::Statistical => statistics::paste(g, text, tx),
        Page::Delivery => delivery::paste(g, text, tx),
        _ => tabled::paste(g, text, tx),
    },
    frame: Gallery::live_frame,
    ..Brought::NOTHING
};

pub static PLANNING: Brought = Brought {
    prepare: |g| {
        g.planning.fill(planning::Planning::new);
        g.board.fill(board::Sprint::new);
        g.diary.fill(appointments::Diary::new);
        g.rooms.fill(bookings::Rooms::new);
        g.exchange = exchange::Exchange::new().map(Box::new);
        g.folio = folio::Folio::new().map(Box::new);
        // Network and capacity show the project of the workbenches.
        g.benches.fill(Benches::new);
        let plan = g.benches.project().map(|p| p.plan().clone());
        g.network = plan
            .clone()
            .and_then(network::Dependencies::new)
            .map(Box::new);
        g.workload = plan.and_then(workload::Workload::new).map(Box::new);
    },
    page: |g, _, k, page, room| {
        Some(match page {
            Page::Board => board::page(g, k),
            Page::Network => network::page(g, k),
            Page::Capacity => workload::page(g, k),
            Page::Portfolio => folio::page(g, k),
            Page::Exchange => exchange::page(g, k),
            Page::Appointments => appointments::page(g, k, room),
            Page::Bookings => bookings::page(g, k),
            Page::Planning | Page::Roadmap | Page::Calendar | Page::Resources => {
                planning::page(g, k)
            }
            _ => return None,
        })
    },
    opened: |g, _| {
        let page = g.page();
        g.planning.show(page);
        if matches!(page, Page::Network | Page::Capacity) {
            shared_plan::show(g);
        }
    },
    layers: menus,
    ..Brought::NOTHING
};

/// Drawings that arrange themselves.
pub static DRAWINGS: Brought = Brought {
    prepare: |g| g.drawings.fill(drawings::Drawings::default),
    page: |g, _, k, page, _| {
        Some(match page {
            Page::Machines
            | Page::Syntax
            | Page::MindMaps
            | Page::Entities
            | Page::Circuits
            | Page::Geometry => drawings::page(g, k, page),
            _ => return None,
        })
    },
    opened: open_drawing,
    layers: menus,
    ..Brought::NOTHING
};

fn open_drawing(g: &mut Gallery, _: &'static str) {
    let page = g.page();
    g.drawings.open(page);
}

pub static NOTATION: Brought = Brought {
    prepare: |g| {
        g.formulas.fill(formulas::Formulas::new);
        g.algorithms.fill(algorithms::Algorithms::new);
        g.references.fill(references::Cited::new);
        g.works.fill(works::Works::new);
        g.formula_input.fill(formula_input::FormulaInputs::new);
        g.latex.fill(latex::Latex::new);
        g.drawings.fill(drawings::Drawings::default);
        g.biology = biology::Biology::new().map(Box::new);
        g.chess = chess::Chess::new().map(Box::new);
        g.chemistry = chemistry::Chemistry::new().map(Box::new);
        g.chords = chords::Chords::new().map(Box::new);
    },
    page: |g, _, k, page, _| {
        Some(match page {
            Page::Bibliography => works::page(g, k),
            Page::Latex => latex::page(g, k),
            Page::Alignment | Page::Membrane | Page::Phylogeny | Page::Pedigree => {
                biology::page(g, k, page)
            }
            Page::Timing | Page::Proofs | Page::Feynman | Page::Quantum | Page::Tikz => {
                drawings::page(g, k, page)
            }
            _ => return None,
        })
    },
    example: |g, k, page, id| {
        let view = match page {
            Page::FormulaInput => catalog::formula_input(id)?,
            Page::Formulas => catalog::formulas(id)?,
            Page::Algorithms => catalog::algorithms(id)?,
            Page::References => catalog::references(id)?,
            Page::Chess => catalog::chess(id)?,
            Page::Chemistry => catalog::chemistry(id)?,
            Page::Chords => catalog::chords(id)?,
            _ => return None,
        };
        Some(view(g, k))
    },
    opened: open_drawing,
    layers: menus,
    ..Brought::NOTHING
};

pub static INTERNALS: Brought = Brought {
    prepare: |g| {
        g.plots.fill(Plots::new);
        // A unit struct only where Rune has no player.
        #[allow(clippy::default_constructed_unit_structs)]
        g.video.fill(Video::default);
    },
    page: |g, _, k, page, _| (page == Page::Plot).then(|| plot_view::page(g, k)),
    example: |g, k, page, id| {
        let view = match page {
            Page::Overview => catalog::overview(id)?,
            Page::Video => catalog::video(id)?,
            _ => return None,
        };
        Some(view(g, k))
    },
    play: Gallery::play,
    ..Brought::NOTHING
};

pub static RUNE: Brought = Brought {
    prepare: |g| {
        g.standard.fill(standard_components::state);
        if let Some(waker) = g.loading.waker.clone() {
            g.images.set_waker(waker);
        }
    },
    example: |g, k, _, id| Some(standard_components::story(id, g, k)),
    opened: standard_components::opened,
    everywhere: standard_components::layers,
    frame: |g, clock, tx| {
        // Someone wanted a menu before this part was there.
        let field = g.loading.field_menu.take();
        let popup = g.loading.popup_menu.take();
        let menus = field.is_some() || popup.is_some();
        if menus {
            g.field_menu = field;
            g.popup_menu = popup;
        }
        standard_components::tick(g, clock, tx) || menus
    },
    ..Brought::NOTHING
};

fn fill_charts(g: &mut Gallery) {
    if g.charts.is_none() {
        g.charts = charts::Charts::new().map(Box::new);
    }
}
