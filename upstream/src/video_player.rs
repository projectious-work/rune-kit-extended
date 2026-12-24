//! Video playback inside an element. Class V: decoding and drawing need a media decoder and are
//! only compiled. No gap.

#[cfg(test)]
mod tests {
    use rune::{El, Player, SurfaceFit, el};

    /// Compiles the element; drawing it would start the decoder.
    fn _show(player: &Player) -> El {
        el().video(player, SurfaceFit::Fit)
    }

    #[test]
    fn a_new_player_is_silent_and_at_rest() {
        // Creating a player only checks the syntax of its source; nothing is opened.
        let player = Player::file("clip.mp4");

        assert!(!player.is_playing());
        assert_eq!(player.time(), 0.0);
        assert!(player.duration().is_none());
    }
}
