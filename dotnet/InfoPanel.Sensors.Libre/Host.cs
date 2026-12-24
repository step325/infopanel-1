using System.Reflection;
using LibreHardwareMonitor.Hardware;

namespace InfoPanel.Sensors.Libre;

/// <summary>
/// One run: waits for the start command, opens the computer, sends every round. The program
/// going away is noticed on the input only: .NET ignores a broken output pipe.
/// </summary>
internal sealed class Host(TextWriter output, CommandQueue commands, bool simulate)
{
    public int Run()
    {
        var start = commands.Take();
        if (start.T != "start")
            return start.T == "stop" ? 0 : 2;

        string library = simulate ? "simulated" : LibraryVersion();
        output.WriteLine(Protocol.Hello(library, Environment.IsPrivilegedProcess));
        // The program compares the version too and gives this helper up.
        if (start.Proto != Protocol.Version)
            return 2;

        Source source;
        try
        {
            source = simulate ? Source.Simulated(start) : Source.Library(start);
        }
        catch (Exception e)
        {
            return Fail("open", e);
        }

        try
        {
            Loop(source, TimeSpan.FromMilliseconds(start.IntervalMs));
            return 0;
        }
        catch (Exception e)
        {
            return Fail("update", e);
        }
        finally
        {
            Close(source);
        }
    }

    private void Loop(Source source, TimeSpan interval)
    {
        var visitor = new UpdateVisitor(Skipped);
        int generation = 0;
        string? sent = null;
        while (true)
        {
            source.Computer.Accept(visitor);
            var round = Round.Collect(source.Computer, visitor.Failed);
            string signature = round.Signature();
            if (signature != sent)
            {
                output.WriteLine(Protocol.Catalog(++generation, round.Hardware, round.Sensors));
                sent = signature;
            }

            output.WriteLine(Protocol.Values(generation, round.Values));

            var command = commands.Wait(interval);
            if (command?.T == "stop")
                return;
            if (command?.T == "storage")
                SwitchStorage(source, command.On);
        }
    }

    private void SwitchStorage(Source source, bool on)
    {
        try
        {
            source.SwitchStorage(on);
        }
        catch (Exception e)
        {
            output.WriteLine(Protocol.Error("storage", e.Message));
        }
    }

    private void Skipped(IHardware hardware, Exception e) =>
        output.WriteLine(Protocol.Error("update", $"{hardware.Identifier}: {e.Message}"));

    private int Fail(string where, Exception e)
    {
        Console.Error.WriteLine(e);
        output.WriteLine(Protocol.Error(where, e.Message));
        return 1;
    }

    private static void Close(Source source)
    {
        try
        {
            source.Close();
        }
        catch (Exception e)
        {
            Console.Error.WriteLine($"close failed: {e.Message}");
        }
    }

    private static string LibraryVersion() =>
        typeof(Computer).Assembly.GetCustomAttribute<AssemblyInformationalVersionAttribute>()
            ?.InformationalVersion.Split('+')[0] ?? "";
}
