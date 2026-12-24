// What the linked sources need from the packages that only log.
using System;

namespace Serilog
{
    public interface ILogger
    {
        void Debug(string message, params object?[] values) { }
        void Information(string message, params object?[] values) { }
        void Warning(string message, params object?[] values) { }
        void Warning(Exception error, string message, params object?[] values) { }
        void Error(Exception error, string message, params object?[] values) { }
    }

    public class Silent : ILogger { }

    public static class Log
    {
        private static readonly ILogger Logger = new Silent();
        public static ILogger ForContext<T>() => Logger;
        public static ILogger ForContext(Type type) => Logger;
    }
}
