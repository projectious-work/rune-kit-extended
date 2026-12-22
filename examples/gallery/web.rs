//! Saving a recording in a browser (`GAL-032`, `recording.controls.save`).

use super::{Gallery, file_name};
use rune::{FileDialogOptions, FileHandleResult, Tx};

/// "Save recording": the file dialog, or a download where the browser has none.
pub fn save(state: &mut Gallery, tx: &mut Tx) {
    let Some(text) = state.recording_text() else {
        return;
    };
    let mut options = FileDialogOptions::default();
    options.file_name = Some(file_name());
    tx.pick_save_file(
        options,
        move |state: &mut Gallery, chosen: FileHandleResult, _| {
            let log = state.log().clone();
            log.set_message(None);
            match chosen {
                Ok(Some(file)) => {
                    web_sys::js_sys::futures::spawn_local(async move {
                        // Not `write_bytes`: that needs JSPI, which not every browser has.
                        if let Err(error) = file.write(text.as_bytes()).await {
                            log.set_message(Some(failed(&error.to_string())));
                            log.wake();
                        }
                    });
                }
                // The user closed the dialog; the recording is still kept.
                Ok(None) => {}
                Err(error) => log.set_message(Some(failed(&error.to_string()))),
            }
        },
    );
}

fn failed(error: &str) -> String {
    format!("The recording could not be saved: {error}. It is still kept.")
}
