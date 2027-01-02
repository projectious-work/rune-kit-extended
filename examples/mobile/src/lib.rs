//! The gallery of rune-kit-extended as an app for iOS and Android (`mobile-gallery@v1`). The pages,
//! the frame and the measurements are those of `examples/gallery`; here is only the start.

#[path = "../../gallery/app.rs"]
mod app;
#[path = "../../gallery/host.rs"]
mod host;
#[path = "../../gallery/native.rs"]
#[allow(dead_code)] // An app has no command line and no file to write.
mod native;

use rune::time::Instant;

/// Opens the gallery. The recording stays in memory until the user shares it.
// The measure of start_ms begins here.
#[allow(clippy::disallowed_methods)]
pub fn start() {
    let main_start = Instant::now();
    let gallery = app::Gallery::new();
    let log = gallery.log().clone();
    native::record_panics(log.clone());
    native::write_in_background(log);
    if let Err(error) = host::run(gallery, main_start, Vec::new()) {
        native::complain(&error);
    }
}

rune::android_main!(start);
