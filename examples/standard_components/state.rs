//! The state of the copied examples: the `G` of their source without what belongs to its window.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use rune::{El, TextEdit};

use super::stories;

pub struct State {
    /// What the examples of the open page draw above the page. The view takes it once per frame.
    pub layers: RefCell<Vec<El>>,
    pub story: &'static str,
    /// Toggled things by key (switches, checkboxes, expanded items).
    pub on: HashSet<String>,
    /// Picked values by group key (radio groups, selects, segmented controls, tabs).
    pub pick: HashMap<String, String>,
    /// Numeric values by key (sliders).
    pub values: HashMap<String, f32>,
    /// The open overlay, by key.
    pub open: Option<String>,
    /// Context menu anchor from a story's `on_secondary_press`.
    pub menu_at: Option<rune::PointerPress>,
    /// Link popover state (`url`, `[left, top, width, height]`) from `Tx::link_rect`.
    pub link_popover: Option<(String, [f32; 4])>,
    /// Link hover preview state (`url`, `[left, top, width, height]`) from `Markdown::on_link_hover`.
    pub link_hover: Option<(String, [f32; 4])>,
    pub edits: [TextEdit; 12],
    pub read_only_edits: [TextEdit; 2],
    pub nowrap_code: TextEdit,
    pub align_y_edits: [TextEdit; 4],
    pub key_preview_edit: TextEdit,
    pub field_menu_edit: TextEdit,
    pub field_menu: Option<rune::FieldMenuRequest>,
    pub field_menu_last: Option<String>,
    pub popup_menu: Option<rune::PopupMenuRequest>,
    pub popup_menu_last: Option<String>,
    pub popup_menu_theme: String,
    pub focus_caret_edit: TextEdit,
    pub aria_combo_edit: TextEdit,
    pub scrub_xyz: [rune_kit_extended::rune_kit::NumberFieldState; 3],
    pub combo: rune_kit_extended::rune_kit::ComboboxState,
    pub combo_animated: rune_kit_extended::rune_kit::ComboboxState,
    pub combo_localized: rune_kit_extended::rune_kit::ComboboxState,
    /// The sidebar reorder story's state.
    pub reorder: stories::sidebar::ReorderDemo,
    /// The file tree story's files.
    pub files: rune_kit_extended::rune_kit::TreeModel<rune_kit_extended::rune_kit::FileNode<()>>,
    /// The scrollable tree story's files.
    pub scroll_files: rune_kit_extended::rune_kit::TreeModel<rune_kit_extended::rune_kit::FileNode<()>>,
    /// The lazy-branches tree story's files and loaded folder ids.
    pub lazy_files: rune_kit_extended::rune_kit::TreeModel<rune_kit_extended::rune_kit::FileNode<()>>,
    pub lazy_loaded: HashSet<String>,
    /// The checkbox tree story's files and checked leaf ids.
    pub checkbox_files: rune_kit_extended::rune_kit::TreeModel<rune_kit_extended::rune_kit::FileNode<()>>,
    pub checkbox_checked: HashSet<String>,
    /// Open tree context menu: (story key, row id, anchor point).
    pub tree_menu: Option<(&'static str, String, rune::PointerPress)>,
    /// Last context-menu action picked in the tree story.
    pub tree_action: Option<String>,
    /// The split-view story's sidebar and inspector panes.
    pub split_sidebar: rune_kit_extended::rune_kit::PaneState,
    pub split_inspector: rune_kit_extended::rune_kit::PaneState,
    /// The table options story's state, row count and open row context menu.
    pub table: rune_kit_extended::rune_kit::TableState,
    pub table_rows: usize,
    pub table_menu: Option<(&'static str, String, rune::PointerPress)>,
    /// The diff stories' state and most recent comment anchor.
    pub diff: rune_kit_extended::rune_kit::diff::DiffState,
    pub diff_custom: rune_kit_extended::rune_kit::diff::DiffState,
    pub diff_scroll: rune_kit_extended::rune_kit::diff::DiffState,
    pub diff_comment: Option<rune_kit_extended::rune_kit::diff::LineRange>,
    /// The image decode story's cache and sample handles.
    pub images: stories::images::ImageDemo,
    /// State of the stories in `stories/more.rs`.
    pub more: stories::more::More,
    /// State of the screens in `stories/screens.rs`.
    pub screens: stories::screens::Screens,
    pub colours: stories::colours::Colours,
    /// Short messages in the corner of the window.
    pub notes: stories::notes::Notes,
}

impl State {
    pub fn is(&self, key: &str) -> bool {
        self.on.contains(key)
    }
    pub fn flip(&mut self, key: &str) {
        if !self.on.remove(key) {
            self.on.insert(key.to_owned());
        }
    }
    pub fn picked<'a>(&'a self, group: &str, default: &'a str) -> &'a str {
        self.pick.get(group).map_or(default, String::as_str)
    }
    pub fn value(&self, key: &str, default: f32) -> f32 {
        self.values.get(key).copied().unwrap_or(default)
    }
    pub fn set_value(&mut self, key: &str, v: f32) {
        self.values.insert(key.to_owned(), v);
    }
    pub fn toggle_open(&mut self, key: &str) {
        self.open = if self.open.as_deref() == Some(key) { None } else { Some(key.to_owned()) };
    }
}

/// The state at the start.
pub fn state() -> State {
    State {
        layers: RefCell::default(),        story: "index",
        on: HashSet::new(),
        pick: HashMap::new(),
        values: HashMap::new(),
        open: None,
        menu_at: None,
        link_popover: None,
        link_hover: None,
        edits: Default::default(),
        read_only_edits: [
            TextEdit::new("https://api.example.com/v1/workspaces/rune"),
            TextEdit::new("fn preview(input: &str) -> usize {
    // Move with arrows, Shift+arrows, Home/End, or word steps.
    input.lines().count()
}"),
        ],
        nowrap_code: TextEdit::new(stories::NOWRAP_CODE),
        align_y_edits: [
            TextEdit::new("Vertically centred single-line text"),
            TextEdit::new(""),
            TextEdit::new("Bottom-aligned (Align::End)"),
            TextEdit::new("Default top-aligned (Align::Start)"),
        ],
        key_preview_edit: TextEdit::new(""),
        field_menu_edit: TextEdit::new("Select text, right-click or press Shift+F10"),
        field_menu: None,
        field_menu_last: None,
        popup_menu: None,
        popup_menu_last: None,
        popup_menu_theme: "system".into(),
        focus_caret_edit: TextEdit::new(stories::focus_caret_sample()),
        aria_combo_edit: TextEdit::new("Ap"),
        scrub_xyz: [
            rune_kit_extended::rune_kit::NumberFieldState::new(Some(12.5)),
            rune_kit_extended::rune_kit::NumberFieldState::new(Some(-4.0)),
            rune_kit_extended::rune_kit::NumberFieldState::new(Some(1.0)),
        ],
        combo: Default::default(),
        combo_animated: Default::default(),
        combo_localized: Default::default(),
        reorder: Default::default(),
        files: files(),
        scroll_files: scroll_files(),
        lazy_files: lazy_files(),
        lazy_loaded: HashSet::new(),
        checkbox_files: checkbox_files(),
        checkbox_checked: checkbox_checked(),
        tree_menu: None,
        tree_action: None,
        split_sidebar: rune_kit_extended::rune_kit::PaneState::new(180.0).range(120.0, 280.0),
        split_inspector: rune_kit_extended::rune_kit::PaneState::new(170.0).range(120.0, 260.0),
        table: {
            let mut t = rune_kit_extended::rune_kit::TableState::new().key("log-table").multi_select(true);
            t.select("log-15");
            t
        },
        table_rows: 16,
        table_menu: None,
        diff: stories::sample_diff(),
        diff_custom: stories::custom_diff(),
        diff_scroll: stories::scroll_bars_diff(),
        diff_comment: None,
        images: stories::images::ImageDemo::default(),
        more: Default::default(),
        screens: Default::default(),
        colours: Default::default(),
        notes: Default::default(),
        // Pictures of one story are without the shell. Rune keeps `--scene` out of `extra_args`.
    }
}

/// The acme-web checkout Desktop's Files panel shows, `src/util` open on `format.ts`.
fn files() -> rune_kit_extended::rune_kit::TreeModel<rune_kit_extended::rune_kit::FileNode<()>> {
    let paths = [".git/HEAD", "src/util/format.ts", "src/money.ts", "src/index.ts", "package.json", "README.md"];
    let mut m = rune_kit_extended::rune_kit::FileTree::new().compact_folders(false).build(paths.map(|p| (p, ())));
    m.expand_to("src/util/format.ts");
    m.select("src/util/format.ts");
    m
}

/// A deeper checkout that overflows its viewport, for the scrollable tree and context-menu story.
fn scroll_files() -> rune_kit_extended::rune_kit::TreeModel<rune_kit_extended::rune_kit::FileNode<()>> {
    let paths = [
        "crates/rune/src/el.rs",
        "crates/rune/src/focus.rs",
        "crates/rune/src/runtime.rs",
        "crates/rune-kit/src/scroll_bar.rs",
        "crates/rune-kit/src/tree.rs",
        "crates/rune-kit/src/tree/meta.rs",
        "crates/rune-kit/src/tree/view.rs",
        "crates/rune-kit/src/overlays/menu.rs",
        "crates/rune-kit/src/overlays/popover.rs",
        "examples/kit-gallery/src/main.rs",
        "examples/kit-gallery/src/stories.rs",
        "themes/opencode/src/icons.rs",
        "themes/opencode/src/tree_icons.rs",
        "Cargo.toml",
        "CHANGELOG.md",
        "README.md",
    ];
    let mut m = rune_kit_extended::rune_kit::FileTree::new().key("scroll-files").build(paths.map(|p| (p, ())));
    m.expand_all();
    m.select("crates/rune-kit/src/tree/view.rs");
    m
}

/// A file tree with unloaded and empty folder branches for `rune-tree--lazy-branches`.
pub(crate) fn lazy_files() -> rune_kit_extended::rune_kit::TreeModel<rune_kit_extended::rune_kit::FileNode<()>> {
    use rune_kit_extended::rune_kit::{FileNode, TreeModel};
    let dir = |name: &str, path: &str| FileNode { name: name.into(), path: path.into(), dir: true, data: None };
    let file = |name: &str, path: &str| FileNode { name: name.into(), path: path.into(), dir: false, data: Some(()) };
    let mut m = TreeModel::new().key("lazy-files");
    m.insert_branch(None, "remote", dir("remote", "remote"));
    m.insert_branch(None, "empty", dir("empty", "empty"));
    m.insert_branch(None, "src", dir("src", "src"));
    m.insert(Some("src"), "src/main.rs", file("main.rs", "src/main.rs"));
    m.insert(None, "README.md", file("README.md", "README.md"));
    m.set_expanded("src", true);
    m.select("remote");
    m
}

/// A file tree with tri-state checkboxes for `rune-tree--checkboxes`.
pub(crate) fn checkbox_files() -> rune_kit_extended::rune_kit::TreeModel<rune_kit_extended::rune_kit::FileNode<()>> {
    let paths = [
        "src/app.rs",
        "src/tree.rs",
        "src/theme.rs",
        "tests/smoke.rs",
        "tests/a11y.rs",
        "docs/guide.md",
        "docs/api.md",
        "Cargo.toml",
        "README.md",
    ];
    let mut m = rune_kit_extended::rune_kit::FileTree::new()
        .key("checkbox-files")
        .compact_folders(false)
        .build(paths.map(|p| (p, ())));
    m.set_expanded("src", true);
    m.set_expanded("tests", true);
    m.select("src");
    m
}

/// Initial checked leaves for `rune-tree--checkboxes`: `src` is partly checked, `tests` is
/// checked, and `docs` is unchecked.
pub(crate) fn checkbox_checked() -> HashSet<String> {
    ["src/app.rs", "src/theme.rs", "tests/smoke.rs", "tests/a11y.rs", "Cargo.toml"]
        .into_iter()
        .map(str::to_owned)
        .collect()
}
