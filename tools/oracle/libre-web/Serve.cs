// A web server with the authentication and the data.json path of HttpServer.cs.
using System.Net;
using System.Security.Cryptography;
using System.Text;

namespace LibreWebOracle;

internal static class Serve
{
    public static void Run(string port, string user, string password, Func<byte[]> data)
    {
        var listener = new HttpListener { Realm = "Libre Hardware Monitor" };
        listener.Prefixes.Add($"http://127.0.0.1:{port}/");
        listener.AuthenticationSchemes = user.Length > 0 ? AuthenticationSchemes.Basic : AuthenticationSchemes.Anonymous;
        listener.Start();
        var hash = Sha256(password);
        _ = Task.Run(() =>
        {
            while (true)
                Answer(listener.GetContext(), user, hash, data);
        });
        Console.WriteLine("ready");
        Console.In.ReadToEnd(); // Ends when the test closes the pipe.
    }

    private static void Answer(HttpListenerContext context, string user, string hash, Func<byte[]> data)
    {
        var authenticated = true;
        if (user.Length > 0)
        {
            var identity = context.User?.Identity as HttpListenerBasicIdentity;
            authenticated = identity != null && identity.Name == user && Sha256(identity.Password) == hash;
        }

        var ok = authenticated && context.Request.RawUrl.Substring(1) == "data.json";
        context.Response.StatusCode = ok ? 200 : authenticated ? 404 : 401;
        var body = ok ? data() : [];
        context.Response.ContentType = "application/json";
        context.Response.ContentLength64 = body.Length;
        context.Response.OutputStream.Write(body);
        context.Response.Close();
    }

    private static string Sha256(string text) =>
        Convert.ToHexString(SHA256.HashData(Encoding.UTF8.GetBytes(text)));
}
