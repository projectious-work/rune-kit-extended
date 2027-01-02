//! File icons and icons as Rune's own gallery lays them out, its catalogs with the icons of Rune Kit, and
//! its file tree.

use rune::icon;

use super::*;

/// `display: grid; grid-template-columns: repeat(auto-fill, minmax(min, 1fr)); gap` at the
/// story's 672-point width.
fn grid(min: f32, gap: f32, cells: Vec<El>) -> El {
    let columns = ((672.0 + gap) / (min + gap)).floor().max(1.0) as usize;
    let width = (672.0 - gap * (columns - 1) as f32) / columns as f32;
    let mut rows = col().gap(gap);
    let mut cells = cells.into_iter().peekable();
    while cells.peek().is_some() {
        rows = rows.child(row().gap(gap).children(cells.by_ref().take(columns).map(|c| c.w(width))));
    }
    rows
}

/// The stories' `font-size: 12px; color: var(--text-weak)` names.
fn name(k: &Kit, label: &str) -> El {
    text(label).selectable(true).selection_color(k.selection()).font(TextStyle::new(12.0, 440.0).lh(18.0)).color(k.c.text_weak).truncate()
}

pub(super) fn file_icon_samples(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let items = [
        ("README.md", false),
        ("package.json", false),
        ("tsconfig.json", false),
        ("index.ts", false),
        ("styles.css", false),
        ("logo.svg", false),
        ("photo.png", false),
        ("Dockerfile", false),
        (".env", false),
        ("src", true),
        ("public", true),
    ];
    let cells = items
        .iter()
        .map(|&(path, dir)| {
            let glyph = if dir { &glyphs::FOLDER } else { file_icon(path) };
            row().gap(8.0).center_y().child(icon(glyph, 16.0).color(k.c.text_base)).child(name(k, path))
        })
        .collect();
    grid(120.0, 12.0, cells)
}

pub(super) fn file_icon_folder(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    row().child(icon(&glyphs::FOLDER_OPEN, 16.0).color(k.c.text_base))
}

pub(super) fn icon_gallery(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let names = [
        "archive", "arrow-left", "arrow-right", "arrow-up-right", "branch", "check", "chevron-down", "close", "code-slash", "edit",
        "folder", "graduation-cap", "help", "magnifying-glass", "menu", "monitor", "outline-arrow-to-corner-top-right",
        "outline-copy", "outline-dots", "outline-eye", "outline-eye-slash", "outline-hexagonal-warning", "plus", "review",
        "settings-gear", "trash", "workspace",
    ];
    // A name that neither the theme nor Rune Kit has draws `plus`, as `Icon` does.
    let find = |n: &str| ic::named(n).unwrap_or(&ic::PLUS);
    let cells = names
        .iter()
        .map(|n| {
            col().gap(6.0).items_center().child(icon(find(n), 16.0).color(k.c.icon_base)).child(
                text(*n).selectable(true).selection_color(k.selection()).font(TextStyle::new(10.0, 440.0).lh(15.0)).color(k.c.text_weak).truncate(),
            )
        })
        .collect();
    grid((672.0 - 48.0) / 5.0, 12.0, cells)
}

/// Every icon of Rune Kit, by name.
pub(super) fn icon_catalog(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let cells = ic::KIT
        .iter()
        .map(|(label, i)| row().gap(8.0).center_y().child(icon(i, 16.0).color(k.c.icon_base)).child(name(k, label)))
        .collect();
    grid(128.0, 8.0, cells)
}

/// Every icon that Rune Kit has for files and folders.
pub(super) fn file_icon_catalog(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let cells = ic::FILES.iter().map(|(label, i)| row().gap(8.0).center_y().child(icon(i, 16.0).color(k.c.text_base)).child(name(k, label))).collect();
    grid(128.0, 8.0, cells)
}

/// The icons of the file tree, at rest in `icon-muted` and in the accent as a selected row draws them.
pub(super) fn tree_icon_catalog(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let cells = ic::FILES
        .iter()
        .map(|(label, i)| {
            row()
                .gap(6.0)
                .center_y()
                .child(icon(i, 16.0).color(k.c.icon_muted))
                .child(icon(i, 16.0).color(k.c.text_accent))
                .child(name(k, label))
        })
        .collect();
    grid(128.0, 8.0, cells)
}

/// A file tree with the icons of Rune Kit.
pub(super) fn file_tree(s: &G, k: &Kit, layer: &mut Vec<El>) -> El {
    let tree = Tree::new(|s: &G| &s.files, |s: &mut G| &mut s.files, FileNode::label)
        .row(TreeItem::file)
        .name("Files")
        .scroll_bar(true)
        .on_menu(|s: &mut G, id, p, _| s.tree_menu = Some(("files", id.to_owned(), p)))
        .build(s, k)
        .h(8.0 * 28.0 + 8.0);
    let panel = col().w(240.0).fill(k.c.bg_base).pt(4.0).px(8.0).child(tree);
    let menu = s.tree_menu.as_ref().filter(|(which, _, _)| *which == "files");
    let target = menu.map(|(_, id, _)| id.clone()).unwrap_or_default();
    let copy_id = target.clone();
    let reveal_id = target.clone();
    // The tree's scroller: 4 points above the rows and 8 either side (`TREE_UNSAFE_CSS`).
    context_menu("tree-files-menu", panel, menu.map(|(_, _, p)| *p))
        .item(MenuItem::new("Copy path").on_select_tx(move |s: &mut G, tx: &mut Tx| {
            tx.copy(&copy_id);
            s.tree_action = Some(format!("Copied {copy_id}"));
            s.tree_menu = None;
        }))
        .item(MenuItem::new("Select row").on_select(move |s: &mut G| {
            s.files.select(&reveal_id);
            s.tree_action = Some(format!("Selected {reveal_id}"));
            s.tree_menu = None;
        }))
        .on_close(|s: &mut G| s.tree_menu = None)
        .build(k, layer)
}

/// A scrollable file tree with a kit scroll bar and a row context menu (right-click, Menu key
/// or Shift+F10).
pub(super) fn file_tree_scroll_menu(s: &G, k: &Kit, layer: &mut Vec<El>) -> El {
    let tree = Tree::new(|s: &G| &s.scroll_files, |s: &mut G| &mut s.scroll_files, FileNode::label)
        .row(TreeItem::file)
        .name("Project files")
        .scroll_bar(true)
        .on_menu(|s: &mut G, id, p, _| s.tree_menu = Some(("scroll", id.to_owned(), p)))
        .build(s, k)
        .h(8.0 * 28.0 + 8.0);
    let menu = s.tree_menu.as_ref().filter(|(which, _, _)| *which == "scroll");
    let target = menu.map(|(_, id, _)| id.clone()).unwrap_or_default();
    let copy_id = target.clone();
    let toggle_id = target.clone();
    let is_folder = !target.is_empty() && s.scroll_files.has_children(&target);
    let mut ctx = context_menu("tree-scroll-menu", col().w(260.0).fill(k.c.bg_base).pt(4.0).px(8.0).child(tree), menu.map(|(_, _, p)| *p))
        .item(MenuItem::new("Copy path").on_select_tx(move |s: &mut G, tx: &mut Tx| {
            tx.copy(&copy_id);
            s.tree_action = Some(format!("Copied {copy_id}"));
            s.tree_menu = None;
        }));
    if is_folder {
        ctx = ctx.item(MenuItem::new("Toggle folder").on_select(move |s: &mut G| {
            s.scroll_files.toggle(&toggle_id);
            s.tree_action = Some(format!("Toggled {toggle_id}"));
            s.tree_menu = None;
        }));
    } else {
        ctx = ctx.item(MenuItem::new("Select row").on_select(move |s: &mut G| {
            s.scroll_files.select(&toggle_id);
            s.tree_action = Some(format!("Selected {toggle_id}"));
            s.tree_menu = None;
        }));
    }
    let panel = ctx.on_close(|s: &mut G| s.tree_menu = None).build(k, layer);
    let status = s.tree_action.as_deref().unwrap_or("Right-click a row or press Shift+F10");
    col().gap(8.0).child(panel).child(name(k, status))
}

/// A file tree with unloaded and empty folder branches that populate on expand via `on_toggle`.
pub(super) fn file_tree_lazy_branches(s: &G, k: &Kit, _layer: &mut Vec<El>) -> El {
    let loaded_remote = s.lazy_loaded.contains("remote");
    let tree = Tree::new(|s: &G| &s.lazy_files, |s: &mut G| &mut s.lazy_files, FileNode::label)
        .row(move |n, r| {
            let item = TreeItem::file(n, r);
            match n.path.as_str() {
                "remote" if !loaded_remote => item.badge("unloaded"),
                "empty" | "remote/empty-sub" => item.badge("empty"),
                _ => item,
            }
        })
        .name("Lazy branches")
        .on_toggle(|s: &mut G, id, open, _| {
            if open && id == "remote" && s.lazy_loaded.insert(id.to_owned()) {
                s.lazy_files.insert(
                    Some("remote"),
                    "remote/api.ts",
                    FileNode { name: "api.ts".into(), path: "remote/api.ts".into(), dir: false, data: Some(()) },
                );
                s.lazy_files.insert_branch(
                    Some("remote"),
                    "remote/empty-sub",
                    FileNode { name: "empty-sub".into(), path: "remote/empty-sub".into(), dir: true, data: None },
                );
                s.lazy_files.insert(
                    Some("remote"),
                    "remote/schema.json",
                    FileNode { name: "schema.json".into(), path: "remote/schema.json".into(), dir: false, data: Some(()) },
                );
                s.tree_action = Some("Expanded remote (loaded 3 entries)".into());
            } else {
                s.tree_action = Some(format!("{} {id}", if open { "Expanded" } else { "Collapsed" }));
            }
        })
        .build(s, k)
        .h(8.0 * 24.0 + 8.0);
    let panel = col().w(260.0).fill(k.c.bg_base).pt(4.0).px(8.0).child(tree);
    let status = s.tree_action.as_deref().unwrap_or("Expand 'remote' to lazy-load, or toggle 'empty'");
    col().gap(8.0).child(panel).child(name(k, status))
}

/// A file tree with tri-state checkboxes using `Tree::checkboxes`: folders show checked,
/// unchecked or indeterminate from their descendant files, and Space toggles the focused row.
pub(super) fn file_tree_checkboxes(s: &G, k: &Kit, _layer: &mut Vec<El>) -> El {
    let tree = Tree::new(|s: &G| &s.checkbox_files, |s: &mut G| &mut s.checkbox_files, FileNode::label)
        .row(TreeItem::file)
        .checkboxes(
            |s: &G, id: &str| {
                if !s.checkbox_files.is_branch(id) {
                    return Some(s.checkbox_checked.contains(id));
                }
                let mut total = 0usize;
                let mut on = 0usize;
                for n in s.checkbox_files.subtree(id).filter(|n| !n.dir) {
                    total += 1;
                    if s.checkbox_checked.contains(&n.path) {
                        on += 1;
                    }
                }
                if total == 0 {
                    Some(s.checkbox_checked.contains(id))
                } else if on == 0 {
                    Some(false)
                } else if on == total {
                    Some(true)
                } else {
                    None
                }
            },
            |s: &mut G, id: &str, on: bool, _| {
                let targets: Vec<String> = if s.checkbox_files.is_branch(id) {
                    s.checkbox_files.subtree(id).filter(|n| !n.dir).map(|n| n.path.clone()).collect()
                } else {
                    vec![id.to_owned()]
                };
                for path in targets {
                    if on {
                        s.checkbox_checked.insert(path);
                    } else {
                        s.checkbox_checked.remove(&path);
                    }
                }
                s.tree_action = Some(format!("{} {id}", if on { "Checked" } else { "Unchecked" }));
            },
        )
        .name("Export files")
        .scroll_bar(true)
        .build(s, k)
        .h(9.0 * 24.0 + 8.0);
    let panel = col().w(260.0).fill(k.c.bg_base).pt(4.0).px(8.0).child(tree);
    let count = s.checkbox_checked.len();
    let detail = s.tree_action.as_deref().unwrap_or("Click checkboxes or press Space; Enter opens or toggles");
    col().gap(8.0).child(panel).child(name(k, &format!("{count} selected · {detail}")))
}
