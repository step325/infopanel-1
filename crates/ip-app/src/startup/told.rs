//! What reading a file gave, told to the log and, when the user has to know, kept for
//! the interface to say.

use ip_store::{Loaded, Peeked, Store};
use ip_ui::Warning;

use super::SOURCE;
use crate::logging::Log;

/// What was read, telling the log, and in `warnings` the user, who knows it as `shown`,
/// when it did not come whole from its file.
pub(super) fn told<T>(
    loaded: Loaded<T>,
    (what, shown): (&str, &str),
    log: &Log,
    warnings: &mut Vec<Warning>,
) -> Option<T> {
    warnings.extend(Warning::from_loaded(shown, &loaded));
    match &loaded {
        Loaded::Restored { damaged, .. } => {
            let kept = damaged.as_deref().map_or_else(String::new, |path| {
                format!(", the damaged file is {}", path.display())
            });
            log.warning(SOURCE, &format!("{what} restored from its backup{kept}"));
        }
        Loaded::Damaged { aside, damage } => {
            let aside = aside.display();
            log.warning(
                SOURCE,
                &format!("{what} is damaged ({damage:?}), kept in {aside}"),
            );
        }
        Loaded::Missing | Loaded::Read(_) => {}
    }
    loaded.value()
}

/// The same for a command, which leaves every file where it is.
pub(super) fn looked<T>(peeked: Peeked<T>, what: &str, log: &Log) -> Option<T> {
    match peeked {
        Peeked::Read(value) => Some(value),
        Peeked::Backup(value) => {
            log.warning(SOURCE, &format!("{what} read from its backup"));
            Some(value)
        }
        Peeked::Damaged(damage) => {
            log.warning(SOURCE, &format!("{what} is damaged ({damage:?})"));
            None
        }
        Peeked::Missing => None,
    }
}

/// The user is to be told of a damaged copy of the list of profiles still kept: until
/// it is dismissed nothing is cleaned up.
pub(crate) fn damaged_list(store: &Store, log: &Log, warnings: &mut Vec<Warning>) {
    match store.damaged_list_copy() {
        Ok(copy) => warnings.extend(copy.map(Warning::DamagedList)),
        Err(error) => log.warning(SOURCE, &format!("damaged lists not looked for: {error}")),
    }
}
