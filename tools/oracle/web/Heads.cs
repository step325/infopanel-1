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
    }
}
