//! The gallery: every part of rune-kit-extended that exists so far, in a window or a browser
//! (`gallery-application@v6`, `docs/gallery.md`).

#[path = "app.rs"]
mod app;
mod host;
#[cfg(not(target_arch = "wasm32"))]
mod native;

use app::Gallery;
use host::run;
use rune::time::Instant;

#[cfg(target_arch = "wasm32")]
fn main() {
    let main_start = Instant::now();
    let mut gallery = Gallery::new();
    gallery.open_browser_address();
    if let Err(error) = run(gallery, main_start, Vec::new()) {
        web_sys::console::error_1(&error.into());
    }
}

#[cfg(not(target_arch = "wasm32"))]
// The measure of start_ms begins here.
#[allow(clippy::disallowed_methods)]
fn main() -> std::process::ExitCode {
    use std::process::ExitCode;
    let main_start = Instant::now();
    let options = match native::parse(std::env::args().skip(1)) {
        Ok(Some(options)) => options,
        Ok(None) => {
            let _ = std::io::Write::write_all(
                &mut std::io::stdout(),
                format!("{}\n", native::USAGE).as_bytes(),
            );
            return ExitCode::SUCCESS;
        }
        Err(error) => {
            native::complain(&format!("{error}\n{}", native::USAGE));
            return ExitCode::from(2);
        }
    };
    let for_rune = options.for_rune();
    let mut gallery = Gallery::new();
    if let Some(path) = &options.record {
        let log = gallery.log().clone();
        if let Err(error) = native::create(&log, path) {
            native::complain(&format!("cannot create {}: {error}", path.display()));
            return ExitCode::from(1);
        }
        gallery.start_recording(options.standard_test, options.host);
        native::record_panics(log.clone());
        native::write_in_background(log);
    }
    let log = gallery.log().clone();
    let result = run(gallery, main_start, for_rune);
    // The window was closed; after a standard test the recording has ended already.
    log.stop(app::Reason::Closed);
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            native::complain(&error);
            ExitCode::from(1)
        }
    }
}
