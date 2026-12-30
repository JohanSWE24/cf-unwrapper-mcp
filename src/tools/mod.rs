use crate::{
    error::{bad, Error, Result},
    server::*,
    session::{Session, State},
    util::*,
};
use cf_unwrapper::{container, meta::Config, xml};
use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};
mod unpack;
pub(crate) use unpack::*;
mod cleanup;
pub(crate) use cleanup::*;
mod info;
pub(crate) use info::*;
mod list;
pub(crate) use list::*;
mod metadata;
pub(crate) use metadata::*;
mod module;
pub(crate) use module::*;
mod repack;
pub(crate) use repack::*;
mod form;
pub(crate) use form::*;
mod search;
pub(crate) use search::*;
mod diff;
pub(crate) use diff::*;
fn read(s: &State, p: &Path, f: impl FnOnce(&Path) -> Result) -> Result {
    let session = s.get(p)?;
    let _lock = session.gate.read().map_err(|_| bad("session failed"))?;
    f(&session.path())
}
fn rel(root: &Path, p: &Path) -> String {
    p.strip_prefix(root)
        .unwrap_or(p)
        .to_string_lossy()
        .replace('\\', "/")
}
