//! Day and month names printed by `tools/oracle/dates` (.NET 8, ICU 72.1 of Microsoft).

use std::borrow::Cow;

macro_rules! names {
    ($($name:literal),+ $(,)?) => {
        [$(Cow::Borrowed($name)),+]
    };
}

type Week = [Cow<'static, str>; 7];
type Year = [Cow<'static, str>; 12];

pub(super) const EN_DAYS: Week = names![
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday"
];
pub(super) const EN_SHORT_DAYS: Week = names!["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
pub(super) const EN_MONTHS: Year = names![
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December"
];
pub(super) const EN_SHORT_MONTHS: Year = names![
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"
];
pub(super) const IT_DAYS: Week = names![
    "domenica",
    "lunedì",
    "martedì",
    "mercoledì",
    "giovedì",
    "venerdì",
    "sabato"
];
pub(super) const IT_SHORT_DAYS: Week = names!["dom", "lun", "mar", "mer", "gio", "ven", "sab"];
pub(super) const IT_MONTHS: Year = names![
    "gennaio",
    "febbraio",
    "marzo",
    "aprile",
    "maggio",
    "giugno",
    "luglio",
    "agosto",
    "settembre",
    "ottobre",
    "novembre",
    "dicembre"
];
pub(super) const IT_SHORT_MONTHS: Year = names![
    "gen", "feb", "mar", "apr", "mag", "giu", "lug", "ago", "set", "ott", "nov", "dic"
];
pub(super) const DE_DAYS: Week = names![
    "Sonntag",
    "Montag",
    "Dienstag",
    "Mittwoch",
    "Donnerstag",
    "Freitag",
    "Samstag"
];
pub(super) const DE_SHORT_DAYS: Week = names!["So", "Mo", "Di", "Mi", "Do", "Fr", "Sa"];
pub(super) const DE_MONTHS: Year = names![
    "Januar",
    "Februar",
    "März",
    "April",
    "Mai",
    "Juni",
    "Juli",
    "August",
    "September",
    "Oktober",
    "November",
    "Dezember"
];
pub(super) const DE_SHORT_MONTHS: Year = names![
    "Jan", "Feb", "Mär", "Apr", "Mai", "Jun", "Jul", "Aug", "Sep", "Okt", "Nov", "Dez"
];
pub(super) const DE_SHORT_GENITIVE_MONTHS: Year = names![
    "Jan.", "Feb.", "März", "Apr.", "Mai", "Juni", "Juli", "Aug.", "Sept.", "Okt.", "Nov.", "Dez."
];
pub(super) const FR_DAYS: Week = names![
    "dimanche", "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi"
];
pub(super) const FR_SHORT_DAYS: Week =
    names!["dim.", "lun.", "mar.", "mer.", "jeu.", "ven.", "sam."];
pub(super) const FR_MONTHS: Year = names![
    "janvier",
    "février",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "août",
    "septembre",
    "octobre",
    "novembre",
    "décembre"
];
pub(super) const FR_SHORT_MONTHS: Year = names![
    "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.",
    "déc."
];
