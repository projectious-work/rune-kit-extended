//! The pages of `standard_group` and `standard_page` (`gallery-application@v4`), with the names of their
//! examples. A test compares them with the specification.

use rune_kit_extended::view::theme_projectious::rune_theme_projectious::icons;

use super::super::catalog::Example;
use super::super::pages::{Group, Page};
use super::Standard;

/// An example by its identity in the kitchen sink.
macro_rules! example {
    ($id:literal, $title:literal) => {
        Example::new($id, $title, |s, k| super::story($id, s, k))
    };
}

const FORM: Page = Page::Standard(&Standard {
    id: "rune-form",
    title: "Form",
    lead: "Every standard form control together, with validation.",
    icon: &icons::FORMS,
    examples: &[example!("projectious-form--sign-up", "Sign up")],
});
const SETTINGS: Page = Page::Standard(&Standard {
    id: "rune-settings",
    title: "Settings",
    lead: "Switches, selects and sliders on a settings page.",
    icon: &icons::SETTINGS,
    examples: &[example!("projectious-settings--page", "Page")],
});
const DASHBOARD: Page = Page::Standard(&Standard {
    id: "rune-dashboard",
    title: "Dashboard",
    lead: "Figures, charts, a table and a list of activity.",
    icon: &icons::LAYOUT_DASHBOARD,
    examples: &[example!("projectious-dashboard--projects", "Projects")],
});
const ARTICLE: Page = Page::Standard(&Standard {
    id: "rune-article",
    title: "Article",
    lead: "Headings, running text, lists, quotes, code and tables.",
    icon: &icons::ARTICLE,
    examples: &[example!("projectious-article--text", "Text")],
});
const BRAND: Page = Page::Standard(&Standard {
    id: "rune-brand",
    title: "Brand",
    lead: "Colors, type, radii and shadows of projectious.work.",
    icon: &icons::PALETTE,
    examples: &[example!("projectious-brand--overview", "Overview")],
});
const ICONS: Page = Page::Standard(&Standard {
    id: "rune-icons",
    title: "Icons",
    lead: "The icons of Rune Kit and of the theme.",
    icon: &icons::STAR,
    examples: &[
        example!("projectious-icons--tabler", "Icons: tabler"),
        example!("components-file-icon--samples", "File icon: samples"),
        example!("components-file-icon--folder", "File icon: folder"),
        example!("ui-icon--gallery", "Icon: gallery"),
        example!("rune-icon--catalog", "Icon: catalog"),
        example!("rune-file-icon--catalog", "File icon: catalog"),
        example!("rune-tree-icon--catalog", "Tree icon: catalog"),
    ],
});
const SVG: Page = Page::Standard(&Standard {
    id: "rune-svg",
    title: "SVG",
    lead: "Drawings that stay sharp at every size.",
    icon: &icons::SVG,
    examples: &[example!("projectious-svg--drawings", "Drawings")],
});
const IMAGES: Page = Page::Standard(&Standard {
    id: "rune-images",
    title: "Images",
    lead: "How Rune decodes and scales pictures.",
    icon: &icons::PHOTO,
    examples: &[example!("rune-image--decode", "Decode")],
});
const MOTION: Page = Page::Standard(&Standard {
    id: "rune-motion",
    title: "Motion",
    lead: "Movement that explains a change.",
    icon: &icons::ROCKET,
    examples: &[
        example!("motion-focus-modal", "Motion focus modal"),
        example!("motion-stagger-list", "Motion stagger list"),
        example!("rune-rolling-text--basic", "Rolling text: basic"),
    ],
});
const METRICS: Page = Page::Standard(&Standard {
    id: "rune-metrics",
    title: "Control sizes",
    lead: "The measures that a theme gives to controls.",
    icon: &icons::RULER_2,
    examples: &[example!("rune-metrics--themes", "Themes")],
});
const BUTTONS: Page = Page::Standard(&Standard {
    id: "rune-buttons",
    title: "Buttons",
    lead: "Start an action.",
    icon: &icons::HAND_CLICK,
    examples: &[
        example!("ui-button--playground", "Playground"),
        example!("ui-button--variants", "Variants"),
        example!("ui-button--sizes", "Sizes"),
        example!("ui-button--icon", "Icon"),
        example!("ui-button--all-states", "All states"),
        example!("rune-button--shortcuts", "Shortcuts"),
        example!("rune-button--focus", "Focus"),
    ],
});
const ICON_BUTTONS: Page = Page::Standard(&Standard {
    id: "rune-icon-buttons",
    title: "Icon buttons",
    lead: "Compact actions with an icon and a spoken name.",
    icon: &icons::PLUS,
    examples: &[
        example!("rune-copy-button--basic", "Copy button: basic"),
        example!("ui-icon-button--playground", "Icon button: playground"),
        example!("ui-icon-button--variants", "Icon button: variants"),
        example!("ui-icon-button--sizes", "Icon button: sizes"),
        example!("ui-icon-button--all-states", "Icon button: all states"),
    ],
});
const TEXT_FIELDS: Page = Page::Standard(&Standard {
    id: "rune-text-fields",
    title: "Text fields",
    lead: "One line of text, with label, help and error.",
    icon: &icons::CURSOR_TEXT,
    examples: &[
        example!("ui-text-input--playground", "Text input: playground"),
        example!(
            "ui-text-input--with-copy-button",
            "Text input: with copy button"
        ),
        example!("ui-text-input--controlled", "Text input: controlled"),
        example!("ui-text-input--appearances", "Text input: appearances"),
        example!("ui-text-input--with-field", "Text input: with field"),
        example!("ui-text-input--states", "Text input: states"),
        example!("rune-text-input--hooks", "Text input: hooks"),
        example!("rune-text-input--read-only", "Text input: read only"),
        example!("ui-field--text-input-example", "Field: text input example"),
        example!(
            "ui-field--text-input-direct-child",
            "Field: text input direct child"
        ),
        example!("ui-field--textarea-example", "Field: textarea example"),
        example!("ui-field--invalid", "Field: invalid"),
    ],
});
const TEXT_AREAS: Page = Page::Standard(&Standard {
    id: "rune-text-areas",
    title: "Text areas",
    lead: "Several lines of text.",
    icon: &icons::FILE_TEXT,
    examples: &[
        example!("ui-textarea--playground", "Playground"),
        example!("ui-textarea--controlled", "Controlled"),
        example!("ui-textarea--with-field", "With field"),
        example!("ui-textarea--states", "States"),
        example!("rune-textarea--composer", "Composer"),
        example!("rune-textarea--code-keys", "Code keys"),
        example!("rune-textarea--focus-caret", "Focus caret"),
    ],
});
const CHOICES: Page = Page::Standard(&Standard {
    id: "rune-choices",
    title: "Checkboxes and radios",
    lead: "Pick one or several of a few options.",
    icon: &icons::CHECKS,
    examples: &[
        example!("ui-checkbox--basic", "Checkbox: basic"),
        example!("ui-checkbox--states", "Checkbox: states"),
        example!("ui-checkbox--custom-icon", "Checkbox: custom icon"),
        example!("ui-checkbox--hidden-label", "Checkbox: hidden label"),
        example!("ui-radio--basic", "Radio: basic"),
        example!("ui-radio--controlled", "Radio: controlled"),
        example!("ui-radio--states", "Radio: states"),
        example!("ui-radio--surfaces", "Radio: surfaces"),
    ],
});
const SWITCHES: Page = Page::Standard(&Standard {
    id: "rune-switches",
    title: "Switches",
    lead: "Turn a setting on or off at once.",
    icon: &icons::TOGGLE_LEFT,
    examples: &[
        example!("ui-switch--basic", "Basic"),
        example!("ui-switch--appearances", "Appearances"),
        example!("ui-switch--states", "States"),
        example!("ui-switch--hidden-label", "Hidden label"),
        example!("rune-switch--web", "Web"),
        example!("rune-switch--sizes", "Sizes"),
        example!("rune-switch--flat", "Flat"),
    ],
});
const SELECTS: Page = Page::Standard(&Standard {
    id: "rune-selects",
    title: "Selects",
    lead: "Pick from a longer list, also by typing.",
    icon: &icons::LIST_CHECK,
    examples: &[
        example!("rune-combobox--searchable", "Combobox: searchable"),
        example!(
            "rune-combobox--animated-filter",
            "Combobox: animated filter"
        ),
        example!("rune-combobox--localized", "Combobox: localized"),
        example!("ui-select--playground", "Select: playground"),
        example!("ui-select--grouped", "Select: grouped"),
        example!("ui-select--invalid", "Select: invalid"),
        example!("ui-select--disabled", "Select: disabled"),
        example!("ui-select--with-field", "Select: with field"),
        example!("rune-select--states", "Select: states"),
        example!("rune-select--step-closed", "Select: step closed"),
        example!("rune-popup-list--composer", "Popup list: composer"),
        example!("rune-popup-list--rich-inline", "Popup list: rich inline"),
    ],
});
const NUMBERS: Page = Page::Standard(&Standard {
    id: "rune-numbers",
    title: "Sliders and numbers",
    lead: "Set a value or a range.",
    icon: &icons::ADJUSTMENTS,
    examples: &[
        example!("rune-range-slider--basic", "Range slider: basic"),
        example!("rune-number-pad--basic", "Number pad: basic"),
        example!("rune-number-field--scrub", "Number field: scrub"),
        example!("rune-slider--basic", "Slider: basic"),
        example!("rune-slider--sizes", "Slider: sizes"),
        example!("rune-slider--states", "Slider: states"),
    ],
});
const DATES: Page = Page::Standard(&Standard {
    id: "rune-dates",
    title: "Dates",
    lead: "Fields and a calendar for days and times.",
    icon: &icons::CALENDAR,
    examples: &[example!("rune-date-picker--basic", "Basic")],
});
const COLORS: Page = Page::Standard(&Standard {
    id: "rune-colors",
    title: "Colors",
    lead: "Choose a color from a palette or by its exact values.",
    icon: &icons::PALETTE,
    examples: &[
        example!(
            "projectious-colour-choice--palette-and-dialog",
            "Color choice: palette and dialog"
        ),
        example!("rune-color-picker--basic", "Color picker: basic"),
    ],
});
const TABS: Page = Page::Standard(&Standard {
    id: "rune-tabs",
    title: "Tabs and segments",
    lead: "Switch between views of the same place.",
    icon: &icons::APP_WINDOW,
    examples: &[
        example!("rune-tab-strip--basic", "Tab strip: basic"),
        example!("ui-segmented-control--basic", "Segmented control: basic"),
        example!(
            "ui-segmented-control--controlled",
            "Segmented control: controlled"
        ),
        example!("rune-segmented-control--rich", "Segmented control: rich"),
    ],
});
const MENUS: Page = Page::Standard(&Standard {
    id: "rune-menus",
    title: "Menus",
    lead: "Commands in a list that opens on demand.",
    icon: &icons::MENU_2,
    examples: &[
        example!("rune-menubar--basic", "Menubar: basic"),
        example!("ui-menu--basic", "Menu: basic"),
        example!("ui-menu--appearances", "Menu: appearances"),
        example!("ui-menu--rich", "Menu: rich"),
        example!("ui-menu--with-checkbox", "Menu: with checkbox"),
        example!("ui-menu--with-radio", "Menu: with radio"),
        example!("ui-menu--with-submenu", "Menu: with submenu"),
        example!("rune-menu--submenu-options", "Menu: submenu options"),
        example!(
            "rune-menu--submenu-small-window",
            "Menu: submenu small window"
        ),
        example!(
            "rune-menu--field-menu-fallback",
            "Menu: field menu fallback"
        ),
        example!(
            "rune-menu--popup-menu-fallback",
            "Menu: popup menu fallback"
        ),
    ],
});
const TREES: Page = Page::Standard(&Standard {
    id: "rune-trees",
    title: "Sidebars and trees",
    lead: "Move through nested or sortable entries.",
    icon: &icons::LAYOUT_SIDEBAR,
    examples: &[
        example!("rune-sidebar--reorder", "Sidebar: reorder"),
        example!("rune-tree--files", "Tree: files"),
        example!("rune-tree--scroll-menu", "Tree: scroll menu"),
        example!("rune-tree--lazy-branches", "Tree: lazy branches"),
        example!("rune-tree--checkboxes", "Tree: checkboxes"),
    ],
});
const SCROLLING: Page = Page::Standard(&Standard {
    id: "rune-scrolling",
    title: "Panes and scrolling",
    lead: "Split a window and scroll its parts.",
    icon: &icons::GRIP_VERTICAL,
    examples: &[
        example!("rune-scroll-view--thumb", "Scroll view: thumb"),
        example!("rune-scroll-bar--basic", "Scroll bar: basic"),
        example!("rune-scroll-bar--grow", "Scroll bar: grow"),
        example!("rune-scroll-bar--styled", "Scroll bar: styled"),
        example!("rune-scroll-bar--xy", "Scroll bar: xy"),
        example!("rune-split-view--flat-main", "Split view: flat main"),
    ],
});
const MESSAGES: Page = Page::Standard(&Standard {
    id: "rune-messages",
    title: "Messages",
    lead: "Tell people what happened and what to do next.",
    icon: &icons::MESSAGE,
    examples: &[
        example!("rune-callout--variants", "Callout: variants"),
        example!("ui-toast--all-examples", "Toast: all examples"),
    ],
});
const PROGRESS: Page = Page::Standard(&Standard {
    id: "rune-progress",
    title: "Progress",
    lead: "Show that work goes on, and how far it is.",
    icon: &icons::REFRESH,
    examples: &[
        example!("rune-skeleton--basic", "Skeleton: basic"),
        example!("components-spinner--basic", "Spinner: basic"),
        example!("components-spinner--sizes", "Spinner: sizes"),
        example!("ui-loader--basic", "Loader: basic"),
        example!("ui-loader--sizes", "Loader: sizes"),
        example!("components-progress--basic", "Progress: basic"),
        example!("components-progress--no-label", "Progress: no label"),
        example!(
            "components-progress--indeterminate",
            "Progress: indeterminate"
        ),
    ],
});
const BADGES: Page = Page::Standard(&Standard {
    id: "rune-badges",
    title: "Badges and keys",
    lead: "Short labels, states and keyboard shortcuts.",
    icon: &icons::TAG,
    examples: &[
        example!("ui-badge--basic", "Badge: basic"),
        example!("ui-badge--appearances", "Badge: appearances"),
        example!("ui-badge--subtle", "Badge: subtle"),
        example!("ui-badge--high-contrast", "Badge: high contrast"),
        example!("ui-badge--accent", "Badge: accent"),
        example!("ui-keybind--playground", "Keybind: playground"),
        example!("ui-keybind--variants", "Keybind: variants"),
        example!("ui-keybind--multiple-keys", "Keybind: multiple keys"),
        example!("ui-keybind--all-examples", "Keybind: all examples"),
        example!("rune-keybind--symbols", "Keybind: symbols"),
        example!("rune-keybind--keep-case", "Keybind: keep case"),
    ],
});
const DIALOGS: Page = Page::Standard(&Standard {
    id: "rune-dialogs",
    title: "Dialogs",
    lead: "Ask for a decision before work continues.",
    icon: &icons::ALERT_CIRCLE,
    examples: &[
        example!("ui-dialog--basic", "Basic"),
        example!("rune-dialog--fit", "Fit"),
        example!("rune-dialog--close-disabled", "Close disabled"),
    ],
});
const POPOVERS: Page = Page::Standard(&Standard {
    id: "rune-popovers",
    title: "Popovers and tooltips",
    lead: "Help and options next to the element they belong to.",
    icon: &icons::HELP_CIRCLE,
    examples: &[
        example!("components-popover--basic", "Popover: basic"),
        example!("components-popover--controlled", "Popover: controlled"),
        example!("rune-popover--bounded", "Popover: bounded"),
        example!("rune-popover--wheel-outside", "Popover: wheel outside"),
        example!("ui-tooltip--simple", "Tooltip: simple"),
        example!("ui-tooltip--with-keybind", "Tooltip: with keybind"),
        example!("ui-tooltip--path", "Tooltip: path"),
        example!(
            "ui-tooltip--title-description",
            "Tooltip: title description"
        ),
        example!("rune-tooltip--help-arrow", "Tooltip: help arrow"),
        example!("components-hover-card--basic", "Hover card: basic"),
        example!("rune-hover-card--placements", "Hover card: placements"),
        example!("rune-overlays--metrics", "Overlays: metrics"),
        example!("rune-overlays--tx-callbacks", "Overlays: tx callbacks"),
    ],
});
const TABLES: Page = Page::Standard(&Standard {
    id: "rune-tables",
    title: "Tables",
    lead: "Compare many entries: sort, select, resize.",
    icon: &icons::TABLE,
    examples: &[
        example!("rune-table--options", "Options"),
        example!("rune-table--wide", "Wide"),
        example!("rune-table--overscan", "Overscan"),
        example!("rune-table--virtual-columns", "Virtual columns"),
    ],
});
const CHARTS: Page = Page::Standard(&Standard {
    id: "rune-charts",
    title: "Charts",
    lead: "Bars and lines.",
    icon: &icons::CHART_BAR,
    examples: &[example!("rune-chart--basic", "Basic")],
});
const LISTS: Page = Page::Standard(&Standard {
    id: "rune-lists",
    title: "Lists",
    lead: "Entries below each other, with search and actions.",
    icon: &icons::LIST,
    examples: &[
        example!("rune-list-row--settings", "List row: settings"),
        example!("rune-description-list--basic", "Description list: basic"),
        example!("components-list--basic", "List: basic"),
        example!("components-list--grouped", "List: grouped"),
        example!("components-list--empty", "List: empty"),
        example!("components-list--with-add", "List: with add"),
        example!("components-list--divider", "List: divider"),
        example!("components-list--active-icon", "List: active icon"),
        example!("components-list--no-search", "List: no search"),
        example!("rune-list--delegated-a11y", "List: delegated a11y"),
    ],
});
const CARDS: Page = Page::Standard(&Standard {
    id: "rune-cards",
    title: "Cards and sections",
    lead: "Group content, or fold it away.",
    icon: &icons::STACK_2,
    examples: &[
        example!("projectious-card--gallery", "Card: gallery"),
        example!("components-card--normal", "Card: normal"),
        example!("components-card--error", "Card: error"),
        example!("components-card--warning", "Card: warning"),
        example!("components-card--success", "Card: success"),
        example!("components-card--info", "Card: info"),
        example!("ui-accordion--basic", "Accordion: basic"),
        example!("ui-accordion--multiple", "Accordion: multiple"),
        example!(
            "ui-accordion--non-collapsible",
            "Accordion: non collapsible"
        ),
        example!("components-collapsible--basic", "Collapsible: basic"),
        example!("components-collapsible--ghost", "Collapsible: ghost"),
    ],
});
const MARKDOWN: Page = Page::Standard(&Standard {
    id: "rune-markdown",
    title: "Markdown",
    lead: "Formatted text from Markdown, also while it arrives.",
    icon: &icons::TYPOGRAPHY,
    examples: &[
        example!("rune-markdown--basic", "Basic"),
        example!("rune-markdown--link-hover", "Link hover"),
        example!("rune-markdown--link-popover", "Link popover"),
        example!("rune-markdown--streaming", "Streaming"),
        example!("rune-markdown--stream-tail", "Stream tail"),
        example!("rune-markdown--walkthrough", "Walkthrough"),
        example!("rune-markdown--lenient", "Lenient"),
        example!("rune-markdown--table-styles", "Table styles"),
        example!("rune-markdown--code", "Code"),
        example!("rune-markdown--styled", "Styled"),
        example!("rune-markdown--wrap-and-frames", "Wrap and frames"),
        example!("rune-markdown--hard-breaks", "Hard breaks"),
        example!("rune-markdown--shortcuts", "Shortcuts"),
    ],
});
const DIAGRAMS: Page = Page::Standard(&Standard {
    id: "rune-diagrams",
    title: "Diagrams",
    lead: "Mermaid diagrams, drawn by Rune.",
    icon: &icons::GIT_BRANCH,
    examples: &[
        example!("rune-markdown--diagrams", "Diagrams"),
        example!("rune-markdown--mermaid-shapes", "Mermaid shapes"),
        example!("rune-markdown--mermaid-charts", "Mermaid charts"),
        example!("rune-markdown--mermaid-maps", "Mermaid maps"),
        example!("rune-markdown--mermaid-git", "Mermaid git"),
        example!("rune-markdown--mermaid-data", "Mermaid data"),
        example!("rune-markdown--mermaid-systems", "Mermaid systems"),
        example!("rune-markdown--mermaid-flows", "Mermaid flows"),
        example!("rune-markdown--mermaid-hover", "Mermaid hover"),
        example!("rune-markdown--mermaid-streaming", "Mermaid streaming"),
        example!("rune-markdown--mermaid-plan", "Mermaid plan"),
        example!("rune-markdown--mermaid-plan-zoomed", "Mermaid plan zoomed"),
        example!("rune-markdown--mermaid-large", "Mermaid large"),
    ],
});
const CODE: Page = Page::Standard(&Standard {
    id: "rune-code",
    title: "Code and differences",
    lead: "Source text, terminal output and comparisons.",
    icon: &icons::CODE,
    examples: &[
        example!("rune-code-view--basic", "Code view: basic"),
        example!("rune-find-bar--basic", "Find bar: basic"),
        example!("rune-diff--localized", "Diff: localized"),
        example!("rune-diff--custom", "Diff: custom"),
        example!("rune-diff--scroll-bars", "Diff: scroll bars"),
    ],
});
const TEXT: Page = Page::Standard(&Standard {
    id: "rune-text",
    title: "Text",
    lead: "Select, shorten and move through text.",
    icon: &icons::TYPOGRAPHY,
    examples: &[
        example!("rune-text--caret-browsing", "Caret browsing"),
        example!("rune-text--selectable-help", "Selectable help"),
        example!("rune-text--truncate-middle", "Truncate middle"),
        example!("rune-text--max-lines-elide", "Max lines elide"),
        example!("rune-text--nowrap-input", "Nowrap input"),
        example!("rune-text--align-y-input", "Align y input"),
    ],
});
const KEYBOARD: Page = Page::Standard(&Standard {
    id: "rune-keyboard",
    title: "Keyboard and screen readers",
    lead: "Focus, key previews and spoken names.",
    icon: &icons::KEYBOARD,
    examples: &[
        example!("rune-focus--keyboard", "Focus: keyboard"),
        example!("rune-focus--key-preview", "Focus: key preview"),
        example!("rune-a11y--aria-properties", "A11y: aria properties"),
    ],
});

/// The groups below the part of Rune, in order.
pub const GROUPS: [Group; 8] = [
    Group {
        id: "rune-examples",
        title: "Examples",
        pages: &[FORM, SETTINGS, DASHBOARD, ARTICLE],
    },
    Group {
        id: "rune-foundations",
        title: "Foundations",
        pages: &[BRAND, ICONS, SVG, IMAGES, MOTION, METRICS],
    },
    Group {
        id: "rune-actions",
        title: "Actions",
        pages: &[BUTTONS, ICON_BUTTONS],
    },
    Group {
        id: "rune-inputs",
        title: "Inputs",
        pages: &[
            TEXT_FIELDS,
            TEXT_AREAS,
            CHOICES,
            SWITCHES,
            SELECTS,
            NUMBERS,
            DATES,
            COLORS,
        ],
    },
    Group {
        id: "rune-navigation",
        title: "Navigation",
        pages: &[TABS, MENUS, TREES, SCROLLING],
    },
    Group {
        id: "rune-feedback",
        title: "Feedback",
        pages: &[MESSAGES, PROGRESS, BADGES, DIALOGS, POPOVERS],
    },
    Group {
        id: "rune-data-and-content",
        title: "Data and content",
        pages: &[TABLES, CHARTS, LISTS, CARDS, MARKDOWN, DIAGRAMS, CODE],
    },
    Group {
        id: "rune-text-and-keyboard",
        title: "Text and keyboard",
        pages: &[TEXT, KEYBOARD],
    },
];
