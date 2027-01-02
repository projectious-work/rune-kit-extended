//! The texts about scripts and agents that use the application (`host-commands`).

use rune_kit::{Kit, KitExt};

use super::texts::texts;

texts! {
    /// What the components say about programs that send commands. The `Kit` carries them, so a host
    /// replaces them once with `Kit::with_ext`.
    CommandMessages {
        /// The name of the settings.
        title: "Commands from other programs",
        /// The name of the switch.
        reach: "What programs may do",
        /// The first step of the switch.
        off: "Off",
        /// The second step of the switch, and what a connected program may do.
        read: "Read",
        /// The third step of the switch, and what a connected program may do.
        change: "Read and change",
        /// What the first step means.
        about_off: "No program can connect.",
        /// What the second step means.
        about_read: "Programs on this device can read. They change nothing.",
        /// What the third step means.
        about_change: "Programs on this device can read and change. Some commands ask you first.",
        /// How many commands wait for the user; knows `{count}`.
        wait: "Commands that wait for you: {count}",
        /// The button that shows the next of them.
        read_next: "Read the next one",
        /// The list of commands.
        offered: "Commands on offer",
        /// There are none.
        none_offered: "This application offers no commands",
        /// A command that changes nothing.
        reads: "Reads",
        /// A command that changes something.
        changes: "Changes",
        /// A command that needs a yes each time.
        asks: "Asks you each time",
        /// A command that programs may use now.
        open: "open",
        /// A command that programs may not use now.
        shut: "closed",
        /// The line below the title of a command; knows `{effect}` and `{state}`.
        facts: "{effect}, {state}",
        /// The list of programs.
        programs: "Connected programs",
        /// What a program is.
        program: "Program",
        /// A program that did not say its name.
        unnamed: "Program without a name",
        /// None is there.
        no_program: "No program is connected",
        /// The list of commands that came.
        last: "Last commands",
        /// A command that the application does not know.
        unknown: "Unknown command",
        /// The line below a command that came; knows `{program}` and `{outcome}`.
        record: "{program}: {outcome}",
        /// The application is at it.
        running: "running",
        /// It waits for a person.
        waiting: "waits for you",
        /// It was done.
        done: "done",
        /// The application could not do it.
        failed: "failed",
        /// A person said no.
        rejected: "rejected",
        /// It was taken back before it began.
        withdrawn: "taken back",
        /// It was not allowed.
        refused: "refused",
        /// The line of a window while programs may read.
        on_read: "Programs can read",
        /// The line of a window while programs may change something.
        on_change: "Programs can read and change",
        /// Who is connected; knows `{programs}`.
        connected: "Connected: {programs}",
        /// The button that leads to the settings.
        show: "Show access",
    }
}
