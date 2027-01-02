//! The stories of commands from other programs (`host-commands`). They are pictures and take no input.

use rune::El;
use rune_kit::Kit;

use super::{Story, page};
use crate::view::commands::{story_open, story_shut, story_sign};

pub(super) fn stories() -> Vec<Story> {
    let story = |id, component, variant, build: fn(&Kit) -> El| Story {
        id,
        component,
        variant,
        states: &[],
        feature: "commands",
        fixture: "fixed values",
        seed: 0,
        controls: &[],
        expected: &[],
        build,
    };
    vec![
        Story {
            states: &["a program is connected", "done", "waits for the user"],
            expected: &[
                ("region", "Commands from other programs"),
                ("list", "Last commands"),
            ],
            ..story("commands.panel.open", "CommandPanel", "open", |kit| {
                page(kit, story_open(kit))
            })
        },
        Story {
            states: &["off"],
            expected: &[("region", "Commands from other programs")],
            ..story("commands.panel.off", "CommandPanel", "off", |kit| {
                page(kit, story_shut(kit))
            })
        },
        Story {
            states: &["a program is connected"],
            expected: &[("button", "Show access")],
            ..story("commands.sign.on", "CommandSign", "on", |kit| {
                page(kit, story_sign(kit))
            })
        },
    ]
}
