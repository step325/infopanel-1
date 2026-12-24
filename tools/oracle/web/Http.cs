// A bare HTTP client, so that methods and paths reach the server exactly as written.
using System;
using System.IO;
using System.Net.Sockets;
using System.Text;

namespace OracleWeb;

internal sealed record Answer(int Status, string Headers, byte[] Body);

internal static class Http
{
    public static Answer Send(int port, string method, string path, string extra = "")
    {
        var request = $"{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\nContent-Length: 0\r\n{extra}\r\n";
        return Raw(port, request);
    }

    // The bytes exactly as given, for requests that must have a precise size or no Host.
    public static Answer Raw(int port, string request)
    {
        using var client = new TcpClient("127.0.0.1", port);
        using var stream = client.GetStream();
        stream.Write(Encoding.ASCII.GetBytes(request));
        var all = new MemoryStream();
        stream.CopyTo(all);
        return Parse(all.ToArray());
    }

    private static Answer Parse(byte[] raw)
    {
        var end = raw.AsSpan().IndexOf("\r\n\r\n"u8);
        var head = Encoding.ASCII.GetString(raw, 0, end);
        var body = raw.AsSpan(end + 4).ToArray();
        if (head.Contains("Transfer-Encoding: chunked")) body = Unchunk(body);
        var status = int.Parse(head.Split(' ')[1]);
        var headers = head.Substring(head.IndexOf("\r\n", StringComparison.Ordinal) + 2);
        return new Answer(status, headers, body);
    }

    private static byte[] Unchunk(byte[] body)
    {
        var output = new MemoryStream();
        var at = 0;
        while (true)
        {
            var line = body.AsSpan(at).IndexOf("\r\n"u8);
            var size = Convert.ToInt32(Encoding.ASCII.GetString(body, at, line), 16);
            if (size == 0) return output.ToArray();
            output.Write(body, at + line + 2, size);
            at += line + 2 + size + 2;
        }
    }
}
