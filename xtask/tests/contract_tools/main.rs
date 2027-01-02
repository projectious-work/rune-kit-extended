//! Contract tests of the tools of the repository, written from the contracts and the public
//! interface alone (`SDD-035`): the program `xtask`, run on copies of the repository, and the script
//! that makes the evidence of a release.
#![cfg(unix)]
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod compatibility_record;
mod release_evidence;
mod repository;
mod upstream_inventory;
mod workspace_and_checks;
