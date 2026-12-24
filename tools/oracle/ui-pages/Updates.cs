// ParseSummary, PopulateChangelogInlines and AddInlineText are copied verbatim from
// InfoPanel/Views/Pages/UpdatesPage.xaml.cs; IsNewerVersion and SplitVersion from
// InfoPanel/Services/UpdateChecker.cs. The WPF text types are stubbed.
using System.Text.RegularExpressions;
namespace Oracle;

static class FontWeights { public const string SemiBold = "SemiBold"; }
class Inline { }
class LineBreak : Inline { }
class Run : Inline { public string Text; public string? FontWeight; public double FontSize; public Run(string text) { Text = text; } }
class TextBlock { public List<Inline> Inlines = new(); }

static class Updates
{
        public static (string? summary, string details) ParseSummary(string changelog)
        {
            const string summaryHeader = "## Summary";

            // Normalize line endings to \n for reliable parsing
            var normalized = changelog.Replace("\r\n", "\n");

            var summaryIndex = normalized.IndexOf(summaryHeader, StringComparison.Ordinal);
            if (summaryIndex < 0)
                return (null, changelog);

            var afterHeader = normalized[(summaryIndex + summaryHeader.Length)..];

            // Look for a line that is just "---"
            var separatorIndex = afterHeader.IndexOf("\n---\n", StringComparison.Ordinal);
            if (separatorIndex < 0)
                return (null, changelog);

            var summary = afterHeader[..separatorIndex].Trim();
            var details = afterHeader[(separatorIndex + 5)..].Trim(); // 5 = "\n---\n".Length

            if (string.IsNullOrEmpty(summary))
                return (null, changelog);

            return (summary, details);
        }

        public static void PopulateChangelogInlines(TextBlock textBlock, string markdown)
        {
            textBlock.Inlines.Clear();
            if (string.IsNullOrWhiteSpace(markdown)) return;

            var lines = markdown.Split('\n');
            bool firstLine = true;

            foreach (var line in lines)
            {
                var trimmed = line.Trim();
                if (string.IsNullOrEmpty(trimmed)) continue;

                if (trimmed.StartsWith("# ") && !trimmed.StartsWith("## "))
                {
                    // Top-level header (e.g. "# InfoPanel v1.3.1 Release Notes") — skip
                    continue;
                }

                if (!firstLine)
                    textBlock.Inlines.Add(new LineBreak());

                if (trimmed.StartsWith("## "))
                {
                    // Category header — bold, slightly larger
                    if (!firstLine)
                        textBlock.Inlines.Add(new LineBreak()); // extra spacing before header

                    var header = trimmed[3..];
                    textBlock.Inlines.Add(new Run(header) { FontWeight = FontWeights.SemiBold, FontSize = 13 });
                }
                else if (trimmed.StartsWith("- ") || trimmed.StartsWith("* "))
                {
                    // Bullet item
                    var text = trimmed[2..];
                    AddInlineText(textBlock, $"  \u2022 {text}");
                }
                else
                {
                    AddInlineText(textBlock, trimmed);
                }

                firstLine = false;
            }
        }

        public static readonly Regex BoldPattern = new(@"\*\*(.+?)\*\*", RegexOptions.Compiled);

        public static void AddInlineText(TextBlock textBlock, string text)
        {
            var matches = BoldPattern.Matches(text);
            if (matches.Count == 0)
            {
                textBlock.Inlines.Add(new Run(text));
                return;
            }

            int pos = 0;
            foreach (Match match in matches)
            {
                if (match.Index > pos)
                    textBlock.Inlines.Add(new Run(text[pos..match.Index]));

                textBlock.Inlines.Add(new Run(match.Groups[1].Value) { FontWeight = FontWeights.SemiBold });
                pos = match.Index + match.Length;
            }

            if (pos < text.Length)
                textBlock.Inlines.Add(new Run(text[pos..]));
        }

    public static bool IsNewerVersion(string latest, string current)
    {
        var (latestBase, latestPre) = SplitVersion(latest);
        var (currentBase, currentPre) = SplitVersion(current);

        var cmp = Version.Parse(latestBase).CompareTo(Version.Parse(currentBase));
        if (cmp != 0) return cmp > 0;

        // Same base version: stable > prerelease
        if (currentPre != null && latestPre == null) return true;
        if (currentPre == null && latestPre != null) return false;
        return false;
    }

    public static (string baseVersion, string? prerelease) SplitVersion(string version)
    {
        version = version.TrimStart('v');
        var idx = version.IndexOf('-');
        return idx >= 0 ? (version[..idx], version[(idx + 1)..]) : (version, null);
    }

}
