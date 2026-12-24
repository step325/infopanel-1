//! A first load: from the disk or the web, and through the SVG helper when it is one.

use std::fs::{self, File, Metadata};
use std::io::Read;
use std::sync::Arc;

use ip_paths::is_remote_or_device;
use ip_svg::{Reader, Request};

use crate::image::Network;
use crate::image::asset::{HEAD, NO_READER, Prepared, is_svg};
use crate::image::source::{NOT_LOCAL, is_url};

/// No picture comes close; a larger file is refused rather than held in memory.
const LARGEST: usize = 256 * 1024 * 1024;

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

/// A file of the disk. An SVG is read whole only once the helper has a place for it, so
/// that the loads waiting for one hold no files.
fn file(path: &str, svg: Option<&Reader>) -> Result<Prepared, String> {
    let mut file = open(path)?;
    let mut head = Vec::with_capacity(HEAD);
    let read = (&mut file).take(HEAD as u64).read_to_end(&mut head);
    read.map_err(|error| error.to_string())?;
    if !is_svg(&head) {
        return rest(&mut file, head, LARGEST).map(Prepared::Raster);
    }
    let svg = svg.ok_or(NO_READER)?;
    let whole = || rest(&mut file, head, ip_svg::LARGEST);
    let (bytes, picture) = svg.draw_from(whole, Request::Natural)?;
    Ok(Prepared::Svg {
        bytes: Arc::from(bytes),
        picture,
    })
}

pub(super) fn first(
    key: &str,
    from_assets: bool,
    network: Option<&Arc<dyn Network>>,
    svg: Option<&Reader>,
) -> Result<Prepared, String> {
    if !is_url(key) {
        // The last check before the disk for what a profile names. The assets folder
        // is where the program put it, a share included.
        if !from_assets && is_remote_or_device(key) {
            return Err(NOT_LOCAL.to_owned());
        }
        return file(key, svg);
    }
    let bytes = network.ok_or("no network to download from")?.get(key)?;
    Prepared::new(bytes, svg)
}
