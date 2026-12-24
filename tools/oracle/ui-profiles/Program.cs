// The process list: copied from InfoPanel/Views/Components/ProcessPickerControl.xaml.cs,
// LoadProcesses (without the process enumeration) and ApplyFilter.
static List<string> Listed(IEnumerable<string> running)
{
    var names = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
    foreach (var name in running)
    {
        if (string.IsNullOrWhiteSpace(name)) continue;
        names.Add(name);
    }
    return names.OrderBy(n => n, StringComparer.OrdinalIgnoreCase).ToList();
}

static List<string> Filtered(List<string> all, string? text)
{
    var filter = text?.Trim();
    if (string.IsNullOrEmpty(filter))
    {
        return all;
    }
    return all.Where(p => p.Contains(filter, StringComparison.OrdinalIgnoreCase)).ToList();
}

// Copied from InfoPanel/Views/Pages/ProfilesPage.xaml.cs, AppendTriggerProcessName, on the
// text instead of the profile.
static string Append(string? current, string name)
{
    var existing = current?.Trim();
    if (!string.IsNullOrEmpty(existing))
        return existing + ", " + name;
    else
        return name;
}

static string Quote(string? text) => text is null ? "null" : "\"" + text + "\"";

static void Show(string label, IEnumerable<string> values) =>
    Console.WriteLine($"{label}: [{string.Join(", ", values.Select(Quote))}]");

string[] running =
    ["chrome", "Explorer", "explorer", "  ", "", "_helper", "Zed", "abc", "ABD", "steam", "éclair", "Code"];
var all = Listed(running);
Show("listed", all);
foreach (var filter in new[] { "", "  ex ", "E", "É", "nothing" })
{
    Show($"filter {Quote(filter)}", Filtered(all, filter));
}
foreach (var current in new[] { null, "", "   ", "game.exe", "  a, b  ", "a," })
{
    Console.WriteLine($"append {Quote(current)} -> {Quote(Append(current, "chrome"))}");
}
