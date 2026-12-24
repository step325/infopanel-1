//! The data folder of a program that is not elevated, which the hosts write in: no link
//! and no file with another name may stand where they do.

use std::fs::{self, File};
use std::io;
use std::path::Path;

use ip_plugins::host_settings_folder;

use super::{PROBE, Places, text};

impl Places {
    /// Elsewhere they keep them in the data folder, which other programs of the user
    /// write too: a link left there would send their writes elsewhere.
    pub(super) fn vet_data(&self) -> Result<(), String> {
        let root = self.data.root();
        let logs = root.join("InfoPanel").join("logs");
        for folder in [host_settings_folder(root), logs] {
            self.data.prepare_write(&folder.join(PROBE)).map_err(text)?;
            let entries = match fs::read_dir(&folder) {
                Ok(entries) => entries,
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                Err(error) => return Err(format!("{}: {error}", folder.display())),
            };
            for entry in entries {
                self.plain(&entry.map_err(text)?.path())?;
            }
        }
        Ok(())
    }

    /// Refuses a link, and a file that has another name somewhere else.
    fn plain(&self, path: &Path) -> Result<(), String> {
        self.data.check_no_link(path).map_err(text)?;
        if !path.is_file() {
            return Ok(());
        }
        let file = File::open(path).map_err(|error| format!("{}: {error}", path.display()))?;
        if ip_platform::has_other_names(&file).map_err(text)? {
            let name = path.display();
            return Err(format!(
                "{name} has another name elsewhere: delete it and start the program again"
            ));
        }
        Ok(())
    }
}
