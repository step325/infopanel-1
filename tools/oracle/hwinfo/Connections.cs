/// <summary>Display names that the copied GetAvailableConnections gives to remote PCs.</summary>
internal static class Connections
{
    // Name of the first sensor group of each remote; null means a remote with no group yet.
    private static readonly string?[] FirstGroups =
    [
        "[DESKTOP-1A2B] System: ASUS", "System: ASUS", "[] System", "[a] x", "[abc", "[x]y]z",
        "[[x]] y", " [X] y", "", "[PC di Luca]", null,
    ];

    public static IEnumerable<string> Dump() => HwHashCopy.ConnectionNames(FirstGroups);
}
