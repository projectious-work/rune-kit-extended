//! Reading and writing the files that the user chooses. The library makes and reads bytes; the
//! gallery is the host that asks for a place and touches the file.

use std::cell::RefCell;
use std::rc::Rc;

use rune::{FileDialogOptions, FileHandle, FileHandleResult, Tx};

use super::Gallery;

/// The largest file that is read, in bytes.
const MOST: u64 = 16 * 1024 * 1024;

/// What became of a file: its bytes if it was read, or why nothing came of it.
type Outcome = Result<Vec<u8>, String>;
/// Tells the page. A dialog that the user closed tells nothing.
type Tell = fn(&mut Gallery, Outcome);

/// Outcomes that came outside a frame, as in a browser.
#[derive(Clone, Default)]
pub struct Files(Rc<RefCell<Vec<(Tell, Outcome)>>>);

/// Hands over what came since the last frame; whether there was something.
pub fn arrived(state: &mut Gallery) -> bool {
    let all = std::mem::take(&mut *state.chosen_files.0.borrow_mut());
    let some = !all.is_empty();
    for (tell, outcome) in all {
        tell(state, outcome);
    }
    some
}

fn failed(what: &str, error: &impl std::fmt::Display) -> String {
    format!("The file could not be {what}: {error}")
}

/// Asks where to put the file and writes it.
pub fn save(tx: &mut Tx, name: &str, bytes: Vec<u8>, tell: Tell) {
    let options = FileDialogOptions {
        file_name: Some(name.to_owned()),
        ..FileDialogOptions::default()
    };
    tx.pick_save_file(
        options,
        move |s: &mut Gallery, chosen: FileHandleResult, _| match chosen {
            Ok(Some(file)) => write(s, file, bytes, tell),
            Ok(None) => {}
            Err(error) => tell(s, Err(failed("saved", &error))),
        },
    );
}

/// Asks for a file with one of these endings and reads it.
pub fn open(tx: &mut Tx, kind: &str, endings: &[&str], tell: Tell) {
    let endings = endings.iter().map(|e| (*e).to_owned()).collect();
    let options = FileDialogOptions {
        filters: vec![(kind.to_owned(), endings)],
        ..FileDialogOptions::default()
    };
    tx.pick_file(
        options,
        move |s: &mut Gallery, chosen: FileHandleResult, _| match chosen {
            Ok(Some(file)) if file.size().is_some_and(|size| size > MOST) => {
                tell(s, Err("The file is larger than 16 MB".into()));
            }
            Ok(Some(file)) => read(s, file, tell),
            Ok(None) => {}
            Err(error) => tell(s, Err(failed("opened", &error))),
        },
    );
}

#[cfg(not(target_arch = "wasm32"))]
fn write(state: &mut Gallery, file: FileHandle, bytes: Vec<u8>, tell: Tell) {
    let done = file.write_bytes(&bytes);
    let done = done.map(|()| Vec::new());
    tell(state, done.map_err(|error| failed("saved", &error)));
}

#[cfg(not(target_arch = "wasm32"))]
fn read(state: &mut Gallery, file: FileHandle, tell: Tell) {
    let bytes = file.read_bytes();
    tell(state, bytes.map_err(|error| failed("read", &error)));
}

/// Not `write_bytes`: that needs JSPI, which not every browser has.
#[cfg(target_arch = "wasm32")]
fn write(state: &mut Gallery, file: FileHandle, bytes: Vec<u8>, tell: Tell) {
    let (files, log) = (state.chosen_files.clone(), state.log().clone());
    web_sys::js_sys::futures::spawn_local(async move {
        let done = file.write(&bytes).await.map(|()| Vec::new());
        let done = done.map_err(|error| failed("saved", &error));
        files.0.borrow_mut().push((tell, done));
        log.wake();
    });
}

#[cfg(target_arch = "wasm32")]
fn read(state: &mut Gallery, file: FileHandle, tell: Tell) {
    let (files, log) = (state.chosen_files.clone(), state.log().clone());
    web_sys::js_sys::futures::spawn_local(async move {
        let bytes = file.read().await;
        let bytes = bytes.map_err(|error| failed("read", &error));
        files.0.borrow_mut().push((tell, bytes));
        log.wake();
    });
}
