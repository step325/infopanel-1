//! A first load: from the disk or the web, and what is told of an SVG by the helper.

use std::fs::{self, File, Metadata};
use std::io::Read as _;
use std::sync::Arc;

use ip_paths::is_remote_or_device;
use ip_svg::Reader;

use crate::image::Network;
use crate::image::asset::{HEAD, Prepared, is_svg};
use crate::image::source::{NOT_LOCAL, is_url};

/// No picture comes close; a larger file is refused rather than held in memory.
const LARGEST: usize = 256 * 1024 * 1024;
/// Said as the client of the helper says it.
const SVG_TOO_LARGE: &str = "the SVG is too large";

/// A pipe or a device may never end, or never answer.
fn regular(found: std::io::Result<Metadata>) -> Result<(), String> {
    let found = found.map_err(|error| error.to_string())?;
    found
        .is_file()
        .then_some(())
        .ok_or_else(|| "not a regular file".to_owned())
}

fn open(path: &str) -> Result<File, String> {
    // Before opening, which for a pipe already waits; and of what was opened, which may
    // no longer be what was looked at.
    regular(fs::metadata(path))?;
    let file = File::open(path).map_err(|error| error.to_string())?;
    regular(file.metadata())?;
    Ok(file)
}

/// Reads what is left of `file` after `head`, up to `largest` bytes in all.
fn rest(file: &mut File, mut head: Vec<u8>, largest: usize) -> Result<Vec<u8>, String> {
    let left = (largest + 1).saturating_sub(head.len()) as u64;
    let read = file.take(left).read_to_end(&mut head);
    read.map_err(|error| error.to_string())?;
    if head.len() > largest {
        return Err("the file is too large".to_owned());
    }
    Ok(head)
}

/// What a first load has in hand: a raster picture, or an SVG for the helper.
pub(super) enum Read {
    Raster(Vec<u8>),
    /// The file is an SVG: it is read whole only once the helper has a place for it,
    /// so that the loads waiting for one hold no files.
    SvgFile,
    SvgBytes(Vec<u8>),
}

fn head(file: &mut File) -> Result<Vec<u8>, String> {
    let mut head = Vec::with_capacity(HEAD);
    let read = file.take(HEAD as u64).read_to_end(&mut head);
    read.map_err(|error| error.to_string())?;
    Ok(head)
}

pub(super) fn measure_file(path: &str, svg: Option<&Reader>) -> Result<Prepared, String> {
    let whole = || rest(&mut open(path)?, Vec::new(), ip_svg::LARGEST);
    Prepared::measured(whole, svg)
}

pub(super) fn first(
    key: &str,
    from_assets: bool,
    network: Option<&Arc<dyn Network>>,
) -> Result<Read, String> {
    if !is_url(key) {
        // The last check before the disk for what a profile names. The assets folder
        // is where the program put it, a share included.
        if !from_assets && is_remote_or_device(key) {
            return Err(NOT_LOCAL.to_owned());
        }
        let mut file = open(key)?;
        let head = head(&mut file)?;
        if is_svg(&head) {
            return Ok(Read::SvgFile);
        }
        return rest(&mut file, head, LARGEST).map(Read::Raster);
    }
    let bytes = network.ok_or("no network to download from")?.get(key)?;
    if !is_svg(&bytes) {
        return Ok(Read::Raster(bytes));
    }
    // The helper does not read it: no reason to keep it in line.
    if bytes.len() > ip_svg::LARGEST {
        return Err(SVG_TOO_LARGE.to_owned());
    }
    Ok(Read::SvgBytes(bytes))
}
