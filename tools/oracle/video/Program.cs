// Which image paths the original treats as video, and which of those it opens without
// asking the disk for them. Usage: dotnet run -c Release
using System;
using System.Linq;

string[] paths =
[
    @"C:\Videos\clip.mp4", @"C:\Videos\clip.MKV", @"C:\Videos\clip.webm",
    @"C:\Videos\clip.avi", @"C:\Videos\clip.Mov", @"C:\Videos\list.m3u",
    @"C:\Videos\list.m3u8", @"C:\Videos\clip.wmv", @"C:\Videos\clip.gif",
    @"C:\Videos\clip.mp4.png", @"C:\Videos\clip.mp4 ", @"C:\Videos\mp4",
    @"C:\Videos\a#b.mp4", @"C:\Videos\a.mp4#t", @"C:\Videos\a?b.mp4", @"C:\Videos\a.mp4?x=1",
    @"C:\Videos\a b %41.mp4", @"\\server\share\clip.mp4", "/home/user/clip.mp4",
    "/home/user/a?b.mp4", "clip.mp4", @"assets\clip.mp4", "",
    "rtsp://camera/stream", "RTSPS://camera/stream", "rtsp://camera/stream?token=1",
    "rtmp://camera/stream.flv", "http://host/clip.mp4", "http://host/clip.mp4?sig=a.png",
    "https://host/photo.png?name=a.mp4", "https://host/live.m3u8", "https://host/clip.mp4#part",
    "http://host/", "http://host.mp4", "ftp://host/clip.mp4", "http://[bad/clip.mp4",
    // Percent escapes and ports, which .NET reads before it looks at the extension.
    "http://host/clip%2Emp4", "http://host/clip%2emp4", "http://host/clip.%6D%70%34",
    "http://host/a%20b.mp4", "http://host/clip.mp4%3Fx", "http://host/clip.mp4%23a",
    "http://host/clip.mp4%2F", "http://host/a%2Fclip.mp4", "http://host/clip%252Emp4",
    "http://host/clip%2Qmp4.mp4", "http://host/clip.mp4%", "http://host/clip%C3%A9.mp4",
    "http://host/clip.mp4%20", "http://host/clip.%4Dp4", "http://ho%73t/clip.mp4",
    "http://host:/clip.mp4", "http://host:0/clip.mp4", "http://host:8080/clip.mp4",
    "http://host:65535/clip.mp4", "http://host:65536/clip.mp4", "http://host:99999/clip.mp4",
    "http://host:abc/clip.mp4", "http://host:-1/clip.mp4", "http://host:+80/clip.mp4",
    "http://host:00080/clip.mp4", "http://user:abc@host/clip.mp4", "http://a@b@host/clip.mp4",
    "http://[::1]:80/clip.mp4", "http://[::1]/clip.mp4", "http://[::1]x/clip.mp4",
    "http://ho st/clip.mp4", "http://:80/clip.mp4", "http://a:b:80/clip.mp4",
    "rtsp://host:99999/stream", "rtsp://host:abc/stream", "rtsp://[bad/stream",
    "rtsp://user:p@ss@camera:554/stream", "rtsp:///stream",
    // Names of servers and bracketed addresses.
    "http://[zz]/clip.mp4", "http://a..b/clip.mp4", "http://h<st/clip.mp4",
    "http://h>st/clip.mp4", "http://h\"st/clip.mp4", "http://h|st/clip.mp4",
    "http://h^st/clip.mp4", "http://h`st/clip.mp4", "http://h{st/clip.mp4",
    "http://h}st/clip.mp4", @"http://h\st/clip.mp4", "http://h!st/clip.mp4",
    "http://h$st/clip.mp4", "http://h&st/clip.mp4", "http://h'st/clip.mp4",
    "http://h(st/clip.mp4", "http://h)st/clip.mp4", "http://h*st/clip.mp4",
    "http://h+st/clip.mp4", "http://h,st/clip.mp4", "http://h;st/clip.mp4",
    "http://h=st/clip.mp4", "http://h~st/clip.mp4", "http://h_st/clip.mp4",
    "http://h-st/clip.mp4", "http://h]st/clip.mp4", "http://h[st/clip.mp4",
    "http://héllo/clip.mp4", "http://-host/clip.mp4", "http://host-/clip.mp4",
    "http://_host/clip.mp4", "http://.host/clip.mp4", "http://host./clip.mp4",
    "http://host../clip.mp4", "http://./clip.mp4", "http://../clip.mp4",
    "http://192.168.1.10/clip.mp4", "http://999.999.999.999/clip.mp4",
    "http://[fe80::1%25eth0]/clip.mp4", "http://[fe80::1%3]/clip.mp4",
    "http://[1:2:3]/clip.mp4", "http://[::ffff:1.2.3.4]/clip.mp4", "http://[]/clip.mp4",
    "http://[1.2.3.4]/clip.mp4", "http://[v1.a]/clip.mp4", "rtsp://[zz]/stream",
    "rtsp://a..b/stream", "rtsp://h<st/stream", "rtsp://host./stream",
    "rtsp://h!st/stream", "rtsp://h~st/stream", "rtsp://h_st/stream", "rtsp://h*st/stream",
    "rtsp://[::1]:554/stream", "rtsp://[fe80::1%25eth0]/stream", "rtsp://.host/stream",
    // Escapes of a local path.
    @"C:\v\a%2Emp4", @"C:\v\a%2emp4", @"C:\v\a.%6D%70%34", @"C:\v\a.mp4%20",
    @"C:\v\a%252Emp4", @"C:\v\a.mp4%3Fx", @"C:\v\a.mp4%23a", @"\\server\share\a%2Emp4",
    "ftp://host/a%2Emp4", "/home/user/a%2Emp4", "a%2Emp4",
    "clip.mp4.txt",
    // What is taken off the ends (spaces of Unicode are not), and U+3002 as a dot between
    // the labels of a server.
    " \t\r\nhttp://host/clip.mp4 \t\r\n", "\u00a0http://host/clip.mp4",
    "\u3000http://host/clip.mp4", "http://host/clip.mp4\u00a0", "http://host/clip.mp4\u3000",
    "\u000chttp://host/clip.mp4", "http://host/clip.mp4\u000b", "\u00a0rtsp://host/stream",
    "C:\\v\\a.mp4\u00a0", "C:\\v\\a.mp4\u3000", "C:\\v\\a.mp4\u000c", "\u00a0C:\\v\\a.mp4",
    "http://a\u3002b/clip.mp4", "http://a\u3002\u3002b/clip.mp4", "http://a.\u3002b/clip.mp4",
    "http://\u3002host/clip.mp4", "http://host\u3002/clip.mp4",
    "http://host\u3002\u3002/clip.mp4", "http://\u3002/clip.mp4",
];

foreach (var path in paths)
{
    string verdict;
    try { verdict = Classify(path); }
    catch (Exception e) { verdict = "error " + e.GetType().Name; }
    var shown = string.Concat(path.Select(c => c is >= ' ' and < '\u007f' ? c.ToString() : $"\\u{(int)c:x4}"));
    Console.WriteLine($"{verdict}\t{shown}");
}

// InfoPanel/Models/LockedImage.cs, constructor: the condition and the two nested ones as
// they are written there; only what follows them is replaced by a returned word.
static string Classify(string imagePath)
{
    string ImagePath = imagePath;
    var uri = new UriBuilder(imagePath) { Query = "" };
    var strippedUrl = uri.Uri.ToString();
    if (strippedUrl.StartsWith("rtsp://", StringComparison.OrdinalIgnoreCase)
            || strippedUrl.StartsWith("rtsps://", StringComparison.OrdinalIgnoreCase)
            || strippedUrl.EndsWith(".mp4", StringComparison.OrdinalIgnoreCase)
            || strippedUrl.EndsWith(".mkv", StringComparison.OrdinalIgnoreCase)
            || strippedUrl.EndsWith(".webm", StringComparison.OrdinalIgnoreCase)
            || strippedUrl.EndsWith(".avi", StringComparison.OrdinalIgnoreCase)
            || strippedUrl.EndsWith(".mov", StringComparison.OrdinalIgnoreCase)
            || strippedUrl.EndsWith(".m3u", StringComparison.OrdinalIgnoreCase)
            || strippedUrl.EndsWith(".m3u8", StringComparison.OrdinalIgnoreCase))
    {
        if (!ImagePath.StartsWith("rtsp://", StringComparison.OrdinalIgnoreCase)
            && !ImagePath.StartsWith("rtsps://", StringComparison.OrdinalIgnoreCase))
        {
            if (!ImagePath.StartsWith("http://", StringComparison.OrdinalIgnoreCase)
                && !ImagePath.StartsWith("https://", StringComparison.OrdinalIgnoreCase))
            {
                return "file";
            }
        }
        return "network";
    }
    return "not-video";
}
