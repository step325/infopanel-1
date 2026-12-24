//! The shape of a line, that of the original.

use ip_dotnet::DateTimeValue;

use super::Level;

pub(super) fn line(time: DateTimeValue, level: Level, source: &str, message: &str) -> String {
    let sign = if time.offset_minutes < 0 { '-' } else { '+' };
    let offset = time.offset_minutes.unsigned_abs();
    let thread = std::thread::current();
    // The number is only in the debug text of the identifier.
    let id = format!("{:?}", thread.id());
    let id: String = id.chars().filter(char::is_ascii_digit).collect();
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{:03} {sign}{:02}:{:02} [{}] [{id}] [{}] - \
         [{source}] {message}\n",
        time.year,
        time.month,
        time.day,
        time.hour,
        time.minute,
        time.second,
        time.ticks / 10_000,
        offset / 60,
        offset % 60,
        level.letters(),
        thread.name().unwrap_or_default(),
    )
}
