//! The Design page: the list, the canvas, the sensor trees and their questions.

pub(crate) const NO_PROFILE: &str = "There is no profile to edit.";
pub(crate) const PROFILE: &str = "Profile";
pub(crate) const ACTIVE: &str = "Active";

pub(crate) const RESTORE_TITLE: &str = "Restore Unsaved Changes";
pub(crate) const RESTORE_LATEST: &str = "This profile has changes that were copied \
    automatically and never saved. Restore them?";
pub(crate) const RESTORE_PREVIOUS: &str = "The last automatic copy of this profile cannot \
    be read. The one before it can be restored, without the latest changes.";
pub(crate) const RESTORE_OUTDATED: &str = "The list of this profile was written after \
    the automatic copy was made: restoring the copy may replace newer work with an older \
    list.";
pub(crate) const RESTORE_OVER_CHANGES: &str = "Restoring replaces the changes made \
    since the profile was opened.";
pub(crate) const RESTORE: &str = "Restore";
pub(crate) const DISCARD: &str = "Discard";
pub(crate) const RESTORE_FAILED: &str = "Automatic copy not restored";

pub(crate) const DAMAGED_TITLE: &str = "Damaged profile";
pub(crate) const DAMAGED_MESSAGE: &str = "The items of this profile cannot be read and \
    have no usable backup. You can start an empty list; the damaged file is kept.";
pub(crate) const DAMAGED_PAGE: &str = "The items of this profile are damaged.";
pub(crate) const START_EMPTY: &str = "Start Empty List";
pub(crate) const OPEN_FAILED: &str = "The items could not be read";

pub(crate) const CANVAS: &str = "Canvas";
pub(crate) const ZOOM_IN: &str = "Zoom In";
pub(crate) const ZOOM_OUT: &str = "Zoom Out";
pub(crate) const ZOOM_FIT: &str = "Fit";
pub(crate) const ZOOM_ACTUAL: &str = "100%";

pub(crate) const SEARCH: &str = "Search Items";
pub(crate) const LIST_END: &str = "End of list";
pub(crate) const LOCK: &str = "Lock";
pub(crate) const VISIBLE: &str = "Visible";
pub(crate) const EXPAND: &str = "Expand";
pub(crate) const COLLAPSE: &str = "Collapse";
pub(crate) const DELETE_GROUP: &str = "Delete Group and Children";
pub(crate) const UNGROUP: &str = "Ungroup";
pub(crate) const REJECTED_PATH: &str = "Path refused: network and device paths are not opened.";

pub(crate) const TOP: &str = "Top";
pub(crate) const TOP_HINT: &str = "Push selected item to the top (overlapped by items below)";
pub(crate) const UP: &str = "Up";
pub(crate) const UP_HINT: &str = "Move selected item(s) up (overlapped by items below)";
pub(crate) const DOWN: &str = "Down";
pub(crate) const DOWN_HINT: &str = "Move selected item(s) down (overlap items above)";
pub(crate) const BOTTOM: &str = "Bottom";
pub(crate) const BOTTOM_HINT: &str = "Bring selected item to bottom (overlap items above)";
pub(crate) const DUPLICATE: &str = "Duplicate";
pub(crate) const DUPLICATE_HINT: &str = "Duplicate selected item(s)";
pub(crate) const DELETE: &str = "Delete";
pub(crate) const DELETE_HINT: &str = "Delete selected item(s)";

pub(crate) const SAVE: &str = "Save";
pub(crate) const SAVE_DIRTY: &str = "Save*";
pub(crate) const SAVE_HINT: &str = "Make your changes permanent";
pub(crate) const UNDO: &str = "Undo";
pub(crate) const REDO: &str = "Redo";
pub(crate) const RELOAD: &str = "Reload";
pub(crate) const RELOAD_HINT: &str = "Discard all changes and reload from disk";
pub(crate) const AUTOSAVE_PENDING: &str = "Autosave pending";
pub(crate) const AUTOSAVE_SAVED: &str = "Auto-saved";

pub(crate) const OPEN_GL: &str = "OpenGL";
pub(crate) const PERFORMANCE: &str = "Performance overlay";
pub(crate) const STRICT: &str = "Strict";
pub(crate) const TOPMOST: &str = "Topmost";
pub(crate) const DRAG: &str = "Drag";
pub(crate) const RESIZE: &str = "Resize";

pub(crate) const ADD_TEXT: &str = "+ Text";
pub(crate) const ADD_IMAGE: &str = "+ Image";
pub(crate) const ADD_CLOCK: &str = "+ Clock";
pub(crate) const ADD_CALENDAR: &str = "+ Calendar";
pub(crate) const ADD_SHAPE: &str = "+ Shape";
pub(crate) const ADD_GROUP: &str = "+ Group";
pub(crate) const ADD_GUIDE: &str = "+ Guide";

pub(crate) const HWINFO: &str = "HWiNFO";
pub(crate) const LIBRE: &str = "Libre";
pub(crate) const PLUGINS: &str = "Plugins";
pub(crate) const HWINFO_HELP: &str = "InfoPanel is unable to communicate with HWiNFO via \
    the Shared Memory Interface (SHM). Ensure that HWiNFO is installed and running, and \
    that 'Show sensors on startup' and 'Shared Memory Support' are enabled in its settings.";
pub(crate) const HWINFO_LINK: &str = "https://www.hwinfo.com/download/";
pub(crate) const LIBRE_HELP: &str = "You don't have to download LibreHardwareMonitor. It \
    is disabled in settings. Enable Libre to get started.";
pub(crate) const LIBRE_SETTINGS: &str = "Open Settings";
pub(crate) const NO_PLUGIN_SENSORS: &str = "No plugin publishes sensors.";
pub(crate) const CONNECTION: &str = "Connection";
pub(crate) const SEARCH_SENSORS: &str = "Search Sensors";
pub(crate) const NO_SENSOR: &str = "No sensor selected.";
pub(crate) const VALUE: &str = "Value";
pub(crate) const TABLE_VALUE: &str = "(table)";

pub(crate) const AS_TEXT: &str = "As Text";
pub(crate) const AS_BAR: &str = "As Bar";
pub(crate) const AS_DONUT: &str = "As Donut";
pub(crate) const AS_GRAPH: &str = "As Graph";
pub(crate) const AS_GAUGE: &str = "As Gauge";
pub(crate) const AS_IMAGE: &str = "As Sensor Image";
pub(crate) const AS_WEB_IMAGE: &str = "As Web Image";
pub(crate) const AS_TABLE: &str = "As Table";
pub(crate) const REPLACE: &str = "Replace";
pub(crate) const ADD_NAME: &str = "Add Name";
