//! `profiles.xml`, the list of the profiles, and the `Profile.xml` of an archive, which
//! holds one.

use super::Profile;
use crate::ModelError;
use crate::document::{FileFormat, read_root, write_root};
use crate::item::properties;
use crate::listed::{Listed, Tagged, read_list, write_list};
use crate::xml::XmlContent;

const LIST: &str = "ArrayOfProfile";

/// The profiles, in the order of the program.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Profiles {
    /// The profiles. An opaque one is a profile the program could not read either; its
    /// files must be left alone.
    pub profiles: Vec<Listed<Profile>>,
    /// How to write the file.
    pub format: FileFormat,
}

impl Profiles {
    /// [`Profile::normalize`] on every profile.
    pub fn normalize(&mut self) {
        for listed in &mut self.profiles {
            if let Listed::Known(profile) = listed {
                profile.normalize();
            }
        }
    }
}

/// Reads `profiles.xml`. An error means the document as a whole is damaged, and is never
/// to be taken for an empty list.
pub fn read_profiles(bytes: &[u8]) -> Result<Profiles, ModelError> {
    let (root, format) = read_root(bytes, LIST)?;
    Ok(Profiles {
        profiles: read_list(&root),
        format,
    })
}

/// Writes `profiles.xml` as `XmlSerializer` does.
pub fn write_profiles(list: &Profiles) -> Vec<u8> {
    write_root(LIST, write_list(&list.profiles), &list.format)
}

/// Reads the `Profile.xml` of an archive.
pub fn read_profile(bytes: &[u8]) -> Result<(Profile, FileFormat), ModelError> {
    let (root, format) = read_root(bytes, Profile::TAG)?;
    Ok((properties::read(&root)?, format))
}

/// Writes the `Profile.xml` of an archive.
pub fn write_profile(profile: &Profile, format: &FileFormat) -> Vec<u8> {
    let children = XmlContent::Elements(properties::write(profile));
    write_root(Profile::TAG, children, format)
}
