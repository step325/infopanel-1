// How large the head of a request can be before Kestrel refuses it.
using System;
using System.Linq;

namespace OracleWeb;

internal static class Heads
{
    public static void Probe(int port)
    {
        Console.WriteLine("--- GET / with a Cookie of n characters");
        foreach (var n in new[] { 8000, 9000, 20000, 30000, 32000, 33000, 40000 })
        {
            var cookie = $"Cookie: a={new string('x', n)}\r\n";
            Console.WriteLine($"{n} {Http.Send(port, "GET", "/", cookie).Status}");
        }

        // Host, Connection and Content-Length are three headers already.
        Console.WriteLine("--- GET / with n headers in all");
        foreach (var n in new[] { 64, 65, 99, 100, 101 })
        {
            var more = string.Concat(Enumerable.Repeat("X: 1\r\n", n - 3));
            Console.WriteLine($"{n} {Http.Send(port, "GET", "/", more).Status}");
        }

        Sizes(port);
        BlankLines(port);
        Hosts(port);
    }

    // Which bytes each limit counts.
    private static void Sizes(int port)
    {
        const string Line = "GET / HTTP/1.1\r\n";
        Console.WriteLine("--- header lines of n bytes in all, the empty one included");
        foreach (var n in new[] { 32768, 32769, 32770, 32771 })
        {
            const string Fixed = "Host: x\r\nConnection: close\r\nX: \r\n\r\n";
            var headers = Fixed.Replace("X: ", "X: " + new string('a', n - Fixed.Length));
            Console.WriteLine($"{n} {Http.Raw(port, Line + headers).Status}");
        }

        Console.WriteLine("--- request line of n bytes, CR LF included");
        foreach (var n in new[] { 8191, 8192, 8193, 9016 })
            Console.WriteLine($"{n} {Http.Raw(port, LineOf(n) + "Host: x\r\nConnection: close\r\n\r\n").Status}");

        var both = LineOf(3016) + $"Host: x\r\nConnection: close\r\nCookie: a={new string('x', 30000)}\r\n\r\n";
        Console.WriteLine($"--- request line of 3016 and Cookie of 30000: {Http.Raw(port, both).Status}");
    }

    // Whether blank lines ahead of the request count with its line.
    private static void BlankLines(int port)
    {
        Console.WriteLine("--- k blank lines, then a request line of n bytes");
        (int, int)[] cases =
            [(1, 8192), (2, 8192), (1, 8193), (2, 8193), (100, 17), (4096, 17), (5000, 8192), (100000, 17)];
        foreach (var (k, n) in cases)
        {
            var request = string.Concat(Enumerable.Repeat("\r\n", k)) + LineOf(n)
                + "Host: x\r\nConnection: close\r\n\r\n";
            try { Console.WriteLine($"{k} {n} {Http.Raw(port, request).Status}"); }
            catch (Exception error) { Console.WriteLine($"{k} {n} {error.GetType().Name}"); }
        }
    }

    private static string LineOf(int bytes) =>
        $"GET /?{new string('a', bytes - "GET /? HTTP/1.1\r\n".Length)} HTTP/1.1\r\n";

    private static void Hosts(int port)
    {
        (string, string)[] cases =
        [
            ("HTTP/1.1 without Host", "GET / HTTP/1.1\r\nConnection: close\r\n\r\n"),
            ("HTTP/1.1 with two Host", "GET / HTTP/1.1\r\nHost: x\r\nHost: x\r\nConnection: close\r\n\r\n"),
            ("HTTP/1.0 without Host", "GET / HTTP/1.0\r\n\r\n"),
        ];
        foreach (var (name, request) in cases)
            Console.WriteLine($"--- {name}: {Http.Raw(port, request).Status}");
    }
}
