//! Menus. No gap.

#[cfg(test)]
mod tests {
    use rune::{Cx, El, Env, Runtime, col, el};
    use rune_kit::{Kit, Menu, MenuItem, MenuState};

    #[derive(Default)]
    struct App {
        menu: MenuState,
        exports: usize,
    }

    fn view(app: &App, _: &mut Cx<App>) -> El {
        let kit = Kit::neutral(true);
        let mut layer = Vec::new();
        let trigger = Menu::new("file")
            .trigger(el().role("button").label("File").size(60.0, 20.0))
            .item(MenuItem::new("Export").on_select(|s: &mut App| s.exports += 1))
            .open_state(&app.menu, |s: &mut App| &mut s.menu)
            .build(&kit, &mut layer);
        col().size(300.0, 200.0).child(trigger).children(layer)
    }

    #[test]
    fn a_menu_opens_runs_an_item_and_closes() {
        let mut runtime = Runtime::new(App::default(), view, (300.0, 200.0), Env::default());
        runtime.frame(0.0);

        runtime.click_by_role("button", "File");
        runtime.frame(0.0);
        assert!(runtime.state.menu.is_open());
        runtime.click_by_role("menuitem", "Export");
        runtime.frame(0.0);

        assert_eq!(runtime.state.exports, 1);
        assert!(!runtime.state.menu.is_open());
    }
}
