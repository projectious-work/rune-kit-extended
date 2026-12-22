//! The clip of the page `video` (`clip`, `GAL-006`). Rune has a player in a browser and on macOS
//! only; elsewhere the page says that the clip cannot be played.

/// A button of `clip.controls`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    /// Start or continue.
    Play,
    /// Hold.
    Pause,
    /// From the beginning.
    Restart,
}

impl Control {
    /// All, in the order of the catalog.
    pub const ALL: [Control; 3] = [Control::Play, Control::Pause, Control::Restart];

    /// The button label.
    pub fn label(self) -> &'static str {
        match self {
            Control::Play => "Play",
            Control::Pause => "Pause",
            Control::Restart => "Restart",
        }
    }

    /// The action of the event `video`.
    pub fn action(self) -> &'static str {
        match self {
            Control::Play => "play",
            Control::Pause => "pause",
            Control::Restart => "restart",
        }
    }
}

#[allow(dead_code)] // Made only where Rune has a player.
/// How the clip stopped by itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stop {
    /// It reached its end.
    Ended,
    /// It cannot be played, and why.
    Failed(String),
}

#[cfg(any(target_os = "macos", target_arch = "wasm32"))]
mod backend {
    use super::{Control, Stop};
    use rune::{El, Player, PlayerState, SurfaceFit, el};

    /// The player, made when the user or the standard test first starts it.
    #[derive(Default)]
    pub struct Video {
        player: Option<Player>,
        told: Option<Stop>,
    }

    #[cfg(target_arch = "wasm32")]
    fn player() -> Player {
        // The web build puts the clip beside the page.
        Player::url("clip.mp4")
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn player() -> Player {
        // Embedded, because an application opened from the Finder does not start in the
        // repository (`clip.native_source`).
        let bytes = std::sync::Arc::from(&include_bytes!("assets/clip.mp4")[..]);
        Player::stream(rune::MediaStream::from_bytes(bytes, "video/mp4", "mp4"))
    }

    impl Video {
        /// Whether this platform is in `clip.platforms`.
        pub const SUPPORTED: bool = true;

        /// Applies a button.
        pub fn press(&mut self, control: Control) {
            self.told = None;
            let player = self.player();
            match control {
                Control::Play => player.play(),
                Control::Pause => player.pause(),
                Control::Restart => {
                    player.seek(0.0);
                    player.play();
                }
            }
        }

        /// Goes to the start of the clip.
        pub fn rewind(&mut self) {
            self.player().seek(0.0);
        }

        /// The player, muted, made at the first use.
        fn player(&mut self) -> &Player {
            self.player.get_or_insert_with(|| {
                let player = player();
                player.set_muted(true);
                player
            })
        }

        /// The picture of the clip, once it has a player.
        pub fn surface(&self) -> Option<El> {
            let player = self.player.as_ref()?;
            Some(el().w_full().h_full().video(player, SurfaceFit::Fit))
        }

        /// Why the clip cannot be played.
        pub fn failure(&self) -> Option<String> {
            match self.player.as_ref()?.state() {
                PlayerState::Failed(reason) => Some(reason),
                _ => None,
            }
        }

        /// Whether the clip plays or is about to.
        pub fn active(&self) -> bool {
            self.player
                .as_ref()
                .is_some_and(|p| matches!(p.state(), PlayerState::Loading | PlayerState::Playing))
        }

        /// The stop that was not told yet.
        pub fn stopped(&mut self) -> Option<Stop> {
            let stop = match self.player.as_ref()?.state() {
                PlayerState::Ended => Stop::Ended,
                PlayerState::Failed(reason) => Stop::Failed(reason),
                _ => return None,
            };
            if self.told.as_ref() == Some(&stop) {
                return None;
            }
            self.told = Some(stop.clone());
            Some(stop)
        }
    }
}

#[cfg(not(any(target_os = "macos", target_arch = "wasm32")))]
mod backend {
    use super::{Control, Stop};
    use rune::El;

    /// No player on this platform.
    #[derive(Default)]
    pub struct Video;

    impl Video {
        /// Whether this platform is in `clip.platforms`.
        pub const SUPPORTED: bool = false;

        /// Does nothing.
        pub fn press(&mut self, _: Control) {}

        /// There is nothing to go back to.
        pub fn rewind(&mut self) {}

        /// There is no picture.
        pub fn surface(&self) -> Option<El> {
            None
        }

        /// The page shows `clip.failure` through [`Video::SUPPORTED`].
        pub fn failure(&self) -> Option<String> {
            None
        }

        /// Nothing plays.
        pub fn active(&self) -> bool {
            false
        }

        /// Nothing stops.
        pub fn stopped(&mut self) -> Option<Stop> {
            None
        }
    }
}

pub use backend::Video;
