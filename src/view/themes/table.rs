//! The families and the themes, in the order of the list (`CTH-003`). The colors are those of the
//! catalog of `color-themes@v2`; `THIRD_PARTY_THEMES.md` names where they come from.

use super::{ColorTheme, ThemeAppearance};

/// The identity and the name of a family.
type Family = (&'static str, &'static str);

const ANDROMEEDA: Family = ("andromeeda", "Andromeeda");
const AYU: Family = ("ayu", "Ayu");
const CATPPUCCIN: Family = ("catppuccin", "Catppuccin");
const DRACULA: Family = ("dracula", "Dracula");
const EVERFOREST: Family = ("everforest", "Everforest");
const GITHUB: Family = ("github", "GitHub");
const GRUVBOX: Family = ("gruvbox", "Gruvbox");
const HOUSTON: Family = ("houston", "Houston");
const KANAGAWA: Family = ("kanagawa", "Kanagawa");
const LASERWAVE: Family = ("laserwave", "LaserWave");
const MATERIAL: Family = ("material", "Material");
const MIN: Family = ("min", "Min");
const MONOKAI: Family = ("monokai", "Monokai");
const MOONLIGHT: Family = ("moonlight", "Moonlight");
const NIGHT_OWL: Family = ("night-owl", "Night Owl");
const NORD: Family = ("nord", "Nord");
const ONE_DARK: Family = ("one-dark", "One");
const PLASTIC: Family = ("plastic", "Plastic");
const POIMANDRES: Family = ("poimandres", "Poimandres");
const RED: Family = ("red", "Red");
const ROSE_PINE: Family = ("rose-pine", "Rosé Pine");
const SLACK: Family = ("slack", "Slack");
const SNAZZY: Family = ("snazzy", "Snazzy");
const SOLARIZED: Family = ("solarized", "Solarized");
const SYNTHWAVE_84: Family = ("synthwave-84", "SynthWave '84");
const TOKYO_NIGHT: Family = ("tokyo-night", "Tokyo Night");
const VESPER: Family = ("vesper", "Vesper");
const VITESSE: Family = ("vitesse", "Vitesse");
const VSCODE: Family = ("vscode", "VS Code");
const MONO: Family = ("mono", "Mono");
const CONTRAST: Family = ("contrast", "Contrast");
const CONTRAST_MONO: Family = ("contrast-mono", "Contrast Mono");
const BORLAND: Family = ("borland", "Borland");
const NORTON: Family = ("norton", "Norton");
const PHOSPHOR: Family = ("phosphor", "Phosphor");

/// A theme. `default` says that `family_theme` gives it for its family and appearance. The colors are
/// `0xRRGGBB` in the order of `ThemeColors`.
const fn theme(
    id: &'static str,
    name: &'static str,
    (family, family_name): Family,
    appearance: ThemeAppearance,
    default: bool,
    colors: [u32; 10],
) -> ColorTheme {
    ColorTheme {
        id,
        name,
        family,
        family_name,
        appearance,
        default,
        colors,
    }
}

pub(super) static THEMES: [ColorTheme; 75] = [
    theme(
        "andromeeda",
        "Andromeeda",
        ANDROMEEDA,
        ThemeAppearance::Dark,
        true,
        [
            0x23262e, 0xd5ced9, 0xa0a1a7, 0x00e8c6, 0x96e072, 0xee5d43, 0xffe66d, 0xf39c12,
            0x00e8c6, 0xcb5bee,
        ],
    ),
    theme(
        "ayu-dark",
        "Ayu Dark",
        AYU,
        ThemeAppearance::Dark,
        true,
        [
            0x0a0e14, 0xb3b1ad, 0x757c84, 0x39bae6, 0xaad94c, 0xf07178, 0xffb454, 0xff8f40,
            0x95e6cb, 0xd2a6ff,
        ],
    ),
    theme(
        "ayu-mirage",
        "Ayu Mirage",
        AYU,
        ThemeAppearance::Dark,
        false,
        [
            0x1f2430, 0xcccac2, 0x848d9c, 0x5ccfe6, 0xbae67e, 0xf28779, 0xffd173, 0xffad66,
            0x95e6cb, 0xd4bfff,
        ],
    ),
    theme(
        "ayu-light",
        "Ayu Light",
        AYU,
        ThemeAppearance::Light,
        true,
        [
            0xfafafa, 0x4d5761, 0x6d7174, 0x3a7a90, 0x5e7d00, 0xb95255, 0xaa602a, 0xb65656,
            0x327e65, 0x8664a7,
        ],
    ),
    theme(
        "catppuccin-mocha",
        "Catppuccin Mocha",
        CATPPUCCIN,
        ThemeAppearance::Dark,
        true,
        [
            0x1e1e2e, 0xcdd6f4, 0x9399b2, 0x89b4fa, 0xa6e3a1, 0xf38ba8, 0xf9e2af, 0xfab387,
            0x94e2d5, 0xcba6f7,
        ],
    ),
    theme(
        "catppuccin-macchiato",
        "Catppuccin Macchiato",
        CATPPUCCIN,
        ThemeAppearance::Dark,
        false,
        [
            0x24273a, 0xcad3f5, 0x939ab7, 0x8aadf4, 0xa6da95, 0xed8796, 0xeed49f, 0xf5a97f,
            0x8bd5ca, 0xc6a0f6,
        ],
    ),
    theme(
        "catppuccin-frappe",
        "Catppuccin Frappé",
        CATPPUCCIN,
        ThemeAppearance::Dark,
        false,
        [
            0x303446, 0xc6d0f5, 0x949cbb, 0x8caaee, 0xa6d189, 0xe78284, 0xe5c890, 0xef9f76,
            0x81c8be, 0xca9ee6,
        ],
    ),
    theme(
        "catppuccin-latte",
        "Catppuccin Latte",
        CATPPUCCIN,
        ThemeAppearance::Light,
        true,
        [
            0xeff1f5, 0x4c4f69, 0x6a6d82, 0x1d62eb, 0x327d22, 0xd20f39, 0x986114, 0xbc4a08,
            0x13787d, 0x8839ef,
        ],
    ),
    theme(
        "dracula",
        "Dracula",
        DRACULA,
        ThemeAppearance::Dark,
        true,
        [
            0x282a36, 0xf8f8f2, 0x8591b8, 0xbd93f9, 0x50fa7b, 0xff5555, 0xf1fa8c, 0xffb86c,
            0x8be9fd, 0xff79c6,
        ],
    ),
    theme(
        "dracula-soft",
        "Dracula Soft",
        DRACULA,
        ThemeAppearance::Dark,
        false,
        [
            0x282a36, 0xf6f6f4, 0x7b7f8b, 0xbf9eee, 0x62e884, 0xee6666, 0xe7ee98, 0xffb86c,
            0x97e1f1, 0xf286c4,
        ],
    ),
    theme(
        "everforest-dark",
        "Everforest Dark",
        EVERFOREST,
        ThemeAppearance::Dark,
        true,
        [
            0x2d353b, 0xd3c6aa, 0x949f97, 0x7fbbb3, 0xa7c080, 0xe67e80, 0xdbbc7f, 0xe69875,
            0x83c092, 0xd699b6,
        ],
    ),
    theme(
        "everforest-light",
        "Everforest Light",
        EVERFOREST,
        ThemeAppearance::Light,
        true,
        [
            0xfdf6e3, 0x4a555b, 0x6a7268, 0x2e769e, 0x687701, 0xc64442, 0x936a00, 0xb05a1b,
            0x287f5e, 0xa9508d,
        ],
    ),
    theme(
        "github-dark",
        "GitHub Dark",
        GITHUB,
        ThemeAppearance::Dark,
        true,
        [
            0x0d1117, 0xe6edf3, 0x8b949e, 0x58a6ff, 0x3fb950, 0xf85149, 0xd29922, 0xdb6d28,
            0x79c0ff, 0xd2a8ff,
        ],
    ),
    theme(
        "github-light",
        "GitHub Light",
        GITHUB,
        ThemeAppearance::Light,
        true,
        [
            0xffffff, 0x24292f, 0x6e7781, 0x0969da, 0x1a7f37, 0xcf222e, 0x9a6700, 0xbc4c00,
            0x1c75d6, 0x8250df,
        ],
    ),
    theme(
        "github-dark-dimmed",
        "GitHub Dark Dimmed",
        GITHUB,
        ThemeAppearance::Dark,
        false,
        [
            0x22272e, 0xadbac7, 0x848f9b, 0x539bf5, 0x57ab5a, 0xf47067, 0xc69026, 0xe0823d,
            0x6cb6ff, 0xdcbdfb,
        ],
    ),
    theme(
        "github-dark-high-contrast",
        "GitHub Dark High Contrast",
        GITHUB,
        ThemeAppearance::Dark,
        false,
        [
            0x0a0c10, 0xf0f3f6, 0x9198a1, 0x71b7ff, 0x26cd4d, 0xff6a69, 0xf0b72f, 0xffa657,
            0x91cbff, 0xdbb7ff,
        ],
    ),
    theme(
        "github-light-high-contrast",
        "GitHub Light High Contrast",
        GITHUB,
        ThemeAppearance::Light,
        false,
        [
            0xffffff, 0x0e1116, 0x69717b, 0x1a69db, 0x104f24, 0xa0111f, 0x7d4e00, 0x702c00,
            0x034188, 0x5a1e96,
        ],
    ),
    theme(
        "gruvbox-dark",
        "Gruvbox Dark",
        GRUVBOX,
        ThemeAppearance::Dark,
        true,
        [
            0x282828, 0xebdbb2, 0xa89984, 0xfabd2f, 0xb8bb26, 0xfb5440, 0xfabd2f, 0xfe8019,
            0x8ec07c, 0xd3869b,
        ],
    ),
    theme(
        "gruvbox-light",
        "Gruvbox Light",
        GRUVBOX,
        ThemeAppearance::Light,
        true,
        [
            0xfbf1c7, 0x3c3836, 0x786b5f, 0xaf3a03, 0x746f0d, 0x9d0006, 0x946110, 0xaf3a03,
            0x417956, 0x8f3f71,
        ],
    ),
    theme(
        "houston",
        "Houston",
        HOUSTON,
        ThemeAppearance::Dark,
        true,
        [
            0x17191e, 0xcdd6f4, 0x7d8098, 0xf9c86a, 0x4af2c8, 0xff5370, 0xffa726, 0x81d4fa,
            0x4af2c8, 0xff6bcb,
        ],
    ),
    theme(
        "kanagawa-wave",
        "Kanagawa Wave",
        KANAGAWA,
        ThemeAppearance::Dark,
        true,
        [
            0x1f1f28, 0xdcd7ba, 0x938aa9, 0x7e9cd8, 0x98bb6c, 0xe46876, 0xe6c384, 0xffa066,
            0x7aa89f, 0x957fb8,
        ],
    ),
    theme(
        "kanagawa-dragon",
        "Kanagawa Dragon",
        KANAGAWA,
        ThemeAppearance::Dark,
        false,
        [
            0x181616, 0xc5c9c5, 0x9e9b93, 0x8ba4b0, 0x87a987, 0xc4746e, 0xc4b28a, 0xb6927b,
            0x8ea4a2, 0xa292a3,
        ],
    ),
    theme(
        "kanagawa-lotus",
        "Kanagawa Lotus",
        KANAGAWA,
        ThemeAppearance::Light,
        true,
        [
            0xf2ecbc, 0x4c4c5a, 0x6c6a5d, 0x4d699b, 0x5b7040, 0xb83b4c, 0x796644, 0x9f5500,
            0x506f69, 0x9e506a,
        ],
    ),
    theme(
        "laserwave",
        "LaserWave",
        LASERWAVE,
        ThemeAppearance::Dark,
        true,
        [
            0x27212e, 0xffffff, 0x91889b, 0xeb64b9, 0x74dfc4, 0xff3e7b, 0xffe261, 0xffb85b,
            0xb4dce7, 0xb381c5,
        ],
    ),
    theme(
        "material",
        "Material",
        MATERIAL,
        ThemeAppearance::Dark,
        true,
        [
            0x263238, 0xeeffff, 0x8b9ca5, 0x82aaff, 0xc3e88d, 0xf07178, 0xffcb6b, 0xf78c6c,
            0x89ddff, 0xc792ea,
        ],
    ),
    theme(
        "material-ocean",
        "Material Ocean",
        MATERIAL,
        ThemeAppearance::Dark,
        false,
        [
            0x0f111a, 0xa6accd, 0x7a7d8a, 0x82aaff, 0xc3e88d, 0xf07178, 0xffcb6b, 0xf78c6c,
            0x89ddff, 0xc792ea,
        ],
    ),
    theme(
        "material-palenight",
        "Material Palenight",
        MATERIAL,
        ThemeAppearance::Dark,
        false,
        [
            0x292d3e, 0xb4b9d5, 0x8f94b1, 0x82aaff, 0xc3e88d, 0xf07178, 0xffcb6b, 0xf78c6c,
            0x89ddff, 0xc792ea,
        ],
    ),
    theme(
        "material-lighter",
        "Material Lighter",
        MATERIAL,
        ThemeAppearance::Light,
        true,
        [
            0xfafafa, 0x435862, 0x65737a, 0x5572a2, 0x60793b, 0xd73632, 0x996620, 0xbc5336,
            0x297d82, 0x7c4dff,
        ],
    ),
    theme(
        "material-darker",
        "Material Darker",
        MATERIAL,
        ThemeAppearance::Dark,
        false,
        [
            0x212121, 0xeeffff, 0x768b95, 0x89ddff, 0xc3e88d, 0xff5370, 0xffcb6b, 0xf78c6c,
            0x82aaff, 0xc792ea,
        ],
    ),
    theme(
        "min-dark",
        "Min Dark",
        MIN,
        ThemeAppearance::Dark,
        true,
        [
            0x1f1f1f, 0xf8f8f8, 0x6b737c, 0x79b8ff, 0x22863a, 0xf97583, 0xff9800, 0xffab70,
            0x9db1c5, 0xb392f0,
        ],
    ),
    theme(
        "min-light",
        "Min Light",
        MIN,
        ThemeAppearance::Light,
        true,
        [
            0xffffff, 0x212121, 0x757575, 0x1976d2, 0x22863a, 0xd32f2f, 0xcd9731, 0xf29718,
            0x4dbf99, 0x6f42c1,
        ],
    ),
    theme(
        "monokai",
        "Monokai",
        MONOKAI,
        ThemeAppearance::Dark,
        true,
        [
            0x272822, 0xf8f8f2, 0x939081, 0xfa4989, 0xa6e22e, 0xfa4989, 0xe6db74, 0xfd971f,
            0x66d9ef, 0xae81ff,
        ],
    ),
    theme(
        "moonlight",
        "Moonlight",
        MOONLIGHT,
        ThemeAppearance::Dark,
        true,
        [
            0x212337, 0xc8d3f5, 0x7a88cf, 0x82aaff, 0xc3e88d, 0xff757f, 0xffc777, 0xf78c6c,
            0x86e1fc, 0xc099ff,
        ],
    ),
    theme(
        "night-owl",
        "Night Owl",
        NIGHT_OWL,
        ThemeAppearance::Dark,
        true,
        [
            0x011627, 0xd6deeb, 0x6f8282, 0x82aaff, 0x22da6e, 0xef5350, 0xecc48d, 0xf78c6c,
            0x21c7a8, 0xc792ea,
        ],
    ),
    theme(
        "night-owl-light",
        "Night Owl Light",
        NIGHT_OWL,
        ThemeAppearance::Light,
        true,
        [
            0xfbfbfb, 0x403f53, 0x6d727f, 0x4571cd, 0x217e77, 0xcf413d, 0x906d15, 0xb55748,
            0x07835f, 0x994cc3,
        ],
    ),
    theme(
        "nord",
        "Nord",
        NORD,
        ThemeAppearance::Dark,
        true,
        [
            0x2e3440, 0xd8dee9, 0x979da9, 0x88c0d0, 0xa3be8c, 0xd08a91, 0xebcb8b, 0xd28c76,
            0x8fbcbb, 0xb690af,
        ],
    ),
    theme(
        "one-dark-pro",
        "One Dark Pro",
        ONE_DARK,
        ThemeAppearance::Dark,
        true,
        [
            0x282c34, 0xb2b8c4, 0x90959e, 0x61afef, 0x98c379, 0xe1727b, 0xe5c07b, 0xd19a66,
            0x56b6c2, 0xc678dd,
        ],
    ),
    theme(
        "one-light",
        "One Light",
        ONE_DARK,
        ThemeAppearance::Light,
        true,
        [
            0xfafafa, 0x383a42, 0x707175, 0x3a6cda, 0x40813f, 0xca1243, 0x9a6a01, 0x986801,
            0x0179ad, 0xa626a4,
        ],
    ),
    theme(
        "plastic",
        "Plastic",
        PLASTIC,
        ThemeAppearance::Dark,
        true,
        [
            0x1b1d23, 0xabb2bf, 0x828691, 0x61afef, 0x98c379, 0xe06c75, 0xe5c07b, 0xd19a66,
            0x56b6c2, 0xc678dd,
        ],
    ),
    theme(
        "poimandres",
        "Poimandres",
        POIMANDRES,
        ThemeAppearance::Dark,
        true,
        [
            0x1b1e28, 0xa6accd, 0x7e84a3, 0xa6da95, 0x5de4c7, 0xd0679d, 0xfffac2, 0xd0679d,
            0xadd7ff, 0xfcc5e9,
        ],
    ),
    theme(
        "red",
        "Red",
        RED,
        ThemeAppearance::Dark,
        true,
        [
            0x390000, 0xf8f8f8, 0xe7c0c0, 0xff6666, 0x9df39f, 0xf12727, 0xfec758, 0xfb9a4b,
            0xeb939a, 0xcd8d8d,
        ],
    ),
    theme(
        "rose-pine",
        "Rosé Pine",
        ROSE_PINE,
        ThemeAppearance::Dark,
        true,
        [
            0x191724, 0xe0def4, 0x908caa, 0xc4a7e7, 0x528aa1, 0xeb6f92, 0xf6c177, 0xea9a97,
            0x9ccfd8, 0xc4a7e7,
        ],
    ),
    theme(
        "rose-pine-moon",
        "Rosé Pine Moon",
        ROSE_PINE,
        ThemeAppearance::Dark,
        false,
        [
            0x232136, 0xe0def4, 0x908caa, 0xc4a7e7, 0x4693b3, 0xeb6f92, 0xf6c177, 0xea9a97,
            0x9ccfd8, 0xc4a7e7,
        ],
    ),
    theme(
        "rose-pine-dawn",
        "Rosé Pine Dawn",
        ROSE_PINE,
        ThemeAppearance::Light,
        true,
        [
            0xfaf4ed, 0x524d72, 0x706d7a, 0x79668e, 0x45767f, 0xa2596e, 0x966421, 0x9b5e5b,
            0x286983, 0x79668e,
        ],
    ),
    theme(
        "slack-dark",
        "Slack Dark",
        SLACK,
        ThemeAppearance::Dark,
        true,
        [
            0x222529, 0xd1d2d3, 0x898d91, 0x8cc4ff, 0xafe3a4, 0xe07070, 0xdfc55a, 0xdfc55a,
            0x98d1e0, 0xd6a6e0,
        ],
    ),
    theme(
        "slack-ochin",
        "Slack Ochin",
        SLACK,
        ThemeAppearance::Light,
        true,
        [
            0xf9f9f9, 0x383a3c, 0x707376, 0x0070d1, 0x248327, 0xd0104c, 0xc64b10, 0xc64b10,
            0x007a7a, 0x8e4ec6,
        ],
    ),
    theme(
        "snazzy-light",
        "Snazzy Light",
        SNAZZY,
        ThemeAppearance::Light,
        true,
        [
            0xfafbfc, 0x2d2d2d, 0x727272, 0x367b9e, 0x2f804a, 0xc74844, 0xa3662b, 0xb84c8b,
            0x367b9e, 0xb84c8b,
        ],
    ),
    theme(
        "solarized-dark",
        "Solarized Dark",
        SOLARIZED,
        ThemeAppearance::Dark,
        true,
        [
            0x002b36, 0xa9b4b4, 0x7e9097, 0x3794d6, 0x859900, 0xe56765, 0xb58900, 0xd67349,
            0x2aa198, 0xdd629e,
        ],
    ),
    theme(
        "solarized-light",
        "Solarized Light",
        SOLARIZED,
        ThemeAppearance::Light,
        true,
        [
            0xfdf6e3, 0x45565b, 0x677171, 0x2075b0, 0x687700, 0xd3302d, 0x8d6b00, 0xc34815,
            0x217e77, 0xc6337a,
        ],
    ),
    theme(
        "synthwave-84",
        "SynthWave '84",
        SYNTHWAVE_84,
        ThemeAppearance::Dark,
        true,
        [
            0x2a2139, 0xffffff, 0x908d8f, 0x36f9f6, 0x72f1b8, 0xfe4854, 0xfede5d, 0xf97e72,
            0x36f9f6, 0xff7edb,
        ],
    ),
    theme(
        "tokyo-night",
        "Tokyo Night",
        TOKYO_NIGHT,
        ThemeAppearance::Dark,
        true,
        [
            0x1a1b26, 0xc0caf5, 0x7982a9, 0x7aa2f7, 0x9ece6a, 0xf7768e, 0xe0af68, 0xff9e64,
            0x7dcfff, 0xbb9af7,
        ],
    ),
    theme(
        "tokyo-night-storm",
        "Tokyo Night Storm",
        TOKYO_NIGHT,
        ThemeAppearance::Dark,
        false,
        [
            0x24283b, 0xc0caf5, 0x898fac, 0x7aa2f7, 0x9ece6a, 0xf7768e, 0xe0af68, 0xff9e64,
            0x7dcfff, 0xbb9af7,
        ],
    ),
    theme(
        "tokyo-night-day",
        "Tokyo Night Day",
        TOKYO_NIGHT,
        ThemeAppearance::Light,
        true,
        [
            0xe1e2e7, 0x28458a, 0x5d6472, 0x2462b6, 0x516c34, 0xbf214f, 0x7b5f37, 0x9c5100,
            0x006c91, 0x7d45c6,
        ],
    ),
    theme(
        "vesper",
        "Vesper",
        VESPER,
        ThemeAppearance::Dark,
        true,
        [
            0x101010, 0xffffff, 0xa0a0a0, 0xffc799, 0x99ffe4, 0xff8080, 0xffc799, 0xffc799,
            0x99ffe4, 0xffc799,
        ],
    ),
    theme(
        "vitesse-dark",
        "Vitesse Dark",
        VITESSE,
        ThemeAppearance::Dark,
        true,
        [
            0x121212, 0xdbd7ca, 0x758575, 0x4d9375, 0x4d9375, 0xcb7676, 0xe6cc77, 0xd4976c,
            0x5eaab5, 0xd9739f,
        ],
    ),
    theme(
        "vitesse-light",
        "Vitesse Light",
        VITESSE,
        ThemeAppearance::Light,
        true,
        [
            0xffffff, 0x393a34, 0x767658, 0x1e754f, 0x1e754f, 0xab5959, 0xbda437, 0xb07d48,
            0x2993a3, 0xa13865,
        ],
    ),
    theme(
        "vitesse-black",
        "Vitesse Black",
        VITESSE,
        ThemeAppearance::Dark,
        false,
        [
            0x000000, 0xdbd7ca, 0x767676, 0x4d9375, 0x4d9375, 0xcb7676, 0xe6cc77, 0xd4976c,
            0x5eaab5, 0xd9739f,
        ],
    ),
    theme(
        "vs-code-dark-plus",
        "VS Code Dark+",
        VSCODE,
        ThemeAppearance::Dark,
        true,
        [
            0x1e1e1e, 0xd4d4d4, 0xa6a6a6, 0x569cd6, 0xb5cea8, 0xf44747, 0xcca700, 0xce9178,
            0x4ec9b0, 0xc586c0,
        ],
    ),
    theme(
        "vs-code-light-plus",
        "VS Code Light+",
        VSCODE,
        ThemeAppearance::Light,
        true,
        [
            0xffffff, 0x000000, 0x6f6f6f, 0x0000ff, 0x098658, 0xcd3131, 0xa65e00, 0xa31515,
            0x267f99, 0xaf00db,
        ],
    ),
    theme(
        "mono-dark",
        "Mono Dark",
        MONO,
        ThemeAppearance::Dark,
        true,
        [
            0x121212, 0xededed, 0x8a8a8a, 0xffffff, 0xbdbdbd, 0xededed, 0xd6d6d6, 0xd6d6d6,
            0xbdbdbd, 0xa3a3a3,
        ],
    ),
    theme(
        "mono-light",
        "Mono Light",
        MONO,
        ThemeAppearance::Light,
        true,
        [
            0xfafafa, 0x1a1a1a, 0x6b6b6b, 0x000000, 0x545454, 0x1a1a1a, 0x383838, 0x383838,
            0x545454, 0x454545,
        ],
    ),
    theme(
        "contrast-dark",
        "Contrast Dark",
        CONTRAST,
        ThemeAppearance::Dark,
        true,
        [
            0x0b0b0b, 0xf5f5f5, 0xb0b8c0, 0x7fb8ff, 0x5fd98a, 0xff8a80, 0xf2d65c, 0xffab5e,
            0x6fe0e0, 0xf09ae0,
        ],
    ),
    theme(
        "contrast-dark-max",
        "Contrast Dark Max",
        CONTRAST,
        ThemeAppearance::Dark,
        false,
        [
            0x000000, 0xffffff, 0xd0d0d0, 0xa8d4ff, 0x7cf0a8, 0xffb3ac, 0xffe066, 0xffc98a,
            0x8ff5f5, 0xffb3f0,
        ],
    ),
    theme(
        "contrast-light",
        "Contrast Light",
        CONTRAST,
        ThemeAppearance::Light,
        true,
        [
            0xffffff, 0x121212, 0x4a4a4a, 0x0b4fa8, 0x14663d, 0xa3121a, 0x6b4c00, 0x8a3200,
            0x0b5c5c, 0x7a0f6b,
        ],
    ),
    theme(
        "contrast-light-max",
        "Contrast Light Max",
        CONTRAST,
        ThemeAppearance::Light,
        false,
        [
            0xffffff, 0x000000, 0x262626, 0x002b6b, 0x003d22, 0x6b0008, 0x3d2a00, 0x4f1a00,
            0x00363a, 0x4a0040,
        ],
    ),
    theme(
        "contrast-mono-dark",
        "Contrast Mono Dark",
        CONTRAST_MONO,
        ThemeAppearance::Dark,
        true,
        [
            0x000000, 0xf0f0f0, 0x959595, 0xffffff, 0xa6a6a6, 0xf0f0f0, 0xd4d4d4, 0xd4d4d4,
            0xa6a6a6, 0xbfbfbf,
        ],
    ),
    theme(
        "contrast-mono-dark-max",
        "Contrast Mono Dark Max",
        CONTRAST_MONO,
        ThemeAppearance::Dark,
        false,
        [
            0x000000, 0xe6e6e6, 0xcccccc, 0xffffff, 0xcccccc, 0xffffff, 0xe6e6e6, 0xcccccc,
            0xe6e6e6, 0xffffff,
        ],
    ),
    theme(
        "contrast-mono-light",
        "Contrast Mono Light",
        CONTRAST_MONO,
        ThemeAppearance::Light,
        true,
        [
            0xffffff, 0x141414, 0x595959, 0x000000, 0x4f4f4f, 0x141414, 0x333333, 0x333333,
            0x4f4f4f, 0x404040,
        ],
    ),
    theme(
        "contrast-mono-light-max",
        "Contrast Mono Light Max",
        CONTRAST_MONO,
        ThemeAppearance::Light,
        false,
        [
            0xffffff, 0x1a1a1a, 0x333333, 0x000000, 0x333333, 0x000000, 0x1a1a1a, 0x333333,
            0x1a1a1a, 0x000000,
        ],
    ),
    theme(
        "borland-classic",
        "Borland Classic",
        BORLAND,
        ThemeAppearance::Dark,
        false,
        [
            0x0000aa, 0xffff55, 0xaaaaaa, 0xffffff, 0x55ff55, 0xff5555, 0xffff55, 0xaa5500,
            0x55ffff, 0xff55ff,
        ],
    ),
    theme(
        "borland-optimized",
        "Borland Optimized",
        BORLAND,
        ThemeAppearance::Dark,
        true,
        [
            0x0000aa, 0xffff55, 0xc4c4c4, 0xffffff, 0x55ff55, 0xff7b7b, 0xffff55, 0xffaa55,
            0x55ffff, 0xff8aff,
        ],
    ),
    theme(
        "norton-classic",
        "Norton Classic",
        NORTON,
        ThemeAppearance::Dark,
        false,
        [
            0x0000aa, 0x55ffff, 0xaaaaaa, 0xffff55, 0x55ff55, 0xff5555, 0xffff55, 0xaa5500,
            0x55ffff, 0xff55ff,
        ],
    ),
    theme(
        "norton-optimized",
        "Norton Optimized",
        NORTON,
        ThemeAppearance::Dark,
        true,
        [
            0x0000aa, 0x55ffff, 0xc4c4c4, 0xffff55, 0x55ff55, 0xff7b7b, 0xffff55, 0xffaa55,
            0x55ffff, 0xff8aff,
        ],
    ),
    theme(
        "phosphor-classic",
        "Phosphor Classic",
        PHOSPHOR,
        ThemeAppearance::Dark,
        false,
        [
            0x001300, 0x33ff33, 0x33ff33, 0xc8ffc8, 0x33ff33, 0xc8ffc8, 0xc8ffc8, 0x33ff33,
            0x33ff33, 0xc8ffc8,
        ],
    ),
    theme(
        "phosphor-optimized",
        "Phosphor Optimized",
        PHOSPHOR,
        ThemeAppearance::Dark,
        true,
        [
            0x001807, 0x33ff33, 0x2eae2e, 0xd6ffd6, 0x33ff33, 0xd6ffd6, 0x8cff8c, 0x8cff8c,
            0x33ff33, 0xd6ffd6,
        ],
    ),
];
