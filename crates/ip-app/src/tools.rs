//! The commands that show something and end: a picture of a profile, the sensors, the
//! devices. They do not claim the data folder, so they work while the program runs, and
//! they write nothing in it but the log, once it is there.

mod devices;
mod render_once;
mod sensors;

use ip_eval::Locale;
use ip_store::DataDir;

use crate::app::Wiring;
use crate::logging::{Limits, Log};

pub use devices::list_devices;
pub use render_once::render_once;
pub use sensors::dump_sensors;

/// The log of a command: none before there is a data folder, so that a command never
/// makes one.
fn log_of(wiring: &Wiring, data: &DataDir) -> Log {
    if wiring.folders.data.is_dir() {
        Log::in_data(data.clone(), &wiring.folders.logs, Limits::default())
    } else {
        Log::silent()
    }
}

/// The language of the user, telling the log when it or its calendar is not reproduced.
pub(crate) fn locale(log: &Log) -> Locale {
    let name = crate::locale::system_name();
    #[cfg(windows)]
    if let Some(found) = crate::system::user_locale(&name) {
        if let Some(calendar) = found.calendar_given_up {
            let why = format!("calendar {calendar} not reproduced: dates are Gregorian");
            log.warning("locale", &format!("language {name:?}: {why}"));
        }
        return found.locale;
    }
    let (locale, reproduced) = crate::locale::for_name(&name);
    if !reproduced {
        let near = crate::locale::stand_in(&name);
        let why = format!("dates and numbers are written as in {near}");
        log.warning("locale", &format!("language {name:?}: {why}"));
    }
    locale
}
