// FormatMemory is copied verbatim from InfoPanel/ViewModels/PluginsViewModel.cs, the
// regex of IsLianLiDeviceId from InfoPanel/LianLiPanel/LianLiPanelModelDatabase.cs and the
// loop of LoadLogs from InfoPanel/ViewModels/LogsViewModel.cs.
using System.Text;
using System.Text.RegularExpressions;
namespace Oracle;

static class Other
{
        public static string FormatMemory(long bytes)
        {
            const double MB = 1024 * 1024;
            const double GB = 1024 * 1024 * 1024;
            if (bytes >= GB)
                return $"{bytes / GB:F1} GB";
            return $"{bytes / MB:F1} MB";
        }

    public static readonly Regex VidPid = new(@"VID_([0-9A-Fa-f]{4})&PID_([0-9A-Fa-f]{4})");

    public static string Session(TextReader reader, DateTimeOffset sessionStart)
    {
        var sb = new StringBuilder();
        bool inSession = false;

                string? line;
                while ((line = reader.ReadLine()) != null)
                {
                    // Log lines start with "yyyy-MM-dd HH:mm:ss.fff zzz" (29 chars)
                    // Non-timestamp lines (e.g. exception stack traces) inherit the current session state
                    if (line.Length >= 29 && DateTimeOffset.TryParse(line[..29], out var lineTime))
                    {
                        inSession = lineTime >= sessionStart;
                    }

                    if (inSession)
                    {
                        sb.AppendLine(line);
                    }
                }
        return sb.ToString();
    }
}
