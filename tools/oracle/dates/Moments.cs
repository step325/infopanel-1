namespace Oracle;

/// A local time and the IANA zone it is read in.
internal sealed record Moment(
    string Zone, int Year, int Month, int Day, int Hour, int Minute, int Second, long Ticks);

internal static class Moments
{
    private const string Rome = "Europe/Rome";
    private const string Newfoundland = "America/St_Johns";
    private const string Nepal = "Asia/Kathmandu";

    // A fixed +03:00. On 0001-01-01 a format without d, M or y makes .NET write the offset
    // of today instead of the one of the value, so only a fixed zone gives stable tables.
    private const string Fixed = "Etc/GMT-3";

    public static readonly Moment[] Edges =
    [
        new(Rome, 2026, 12, 24, 15, 7, 9, 1_234_567),
        new(Rome, 2024, 1, 5, 0, 0, 0, 0),
        new(Rome, 2024, 7, 14, 12, 0, 0, 5_000_000),
        new(Newfoundland, 2005, 3, 1, 23, 59, 59, 9_999_999),
        new("UTC", 1999, 9, 9, 9, 9, 9, 900_000),
        new(Nepal, 9, 2, 3, 4, 5, 6, 70_000),
        new(Fixed, 1, 1, 1, 0, 30, 0, 100),
        new(Newfoundland, 9999, 12, 31, 23, 30, 0, 1),
        // The universal time of these falls on another day, month or year.
        new(Rome, 2025, 1, 1, 0, 30, 0, 0),
        new(Rome, 2024, 3, 1, 0, 15, 0, 0),
        new(Newfoundland, 2023, 2, 28, 22, 45, 0, 0),
        new(Newfoundland, 2100, 12, 31, 23, 0, 0, 0),
    ];

    /// One day in every month of a year, covering all seven weekdays.
    public static readonly Moment[] Months =
        Enumerable.Range(1, 12).Select(m => new Moment(Rome, 2025, m, m + 3, m, 2, 3, 0)).ToArray();

    public static readonly Moment[] Random = [Edges[0], Edges[5]];
}
