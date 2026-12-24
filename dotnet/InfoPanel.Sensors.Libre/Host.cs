using System.Reflection;
using LibreHardwareMonitor.Hardware;
using LibreHardwareMonitor.Hardware.Storage;

namespace InfoPanel.Sensors.Libre;

/// <summary>
/// One run: waits for the start command, opens the computer, sends every round. The program
/// going away is noticed on the input only: .NET ignores a broken output pipe.
/// </summary>
internal sealed class Host(TextWriter output, CommandQueue commands)
{
    private readonly HashSet<string> _failed = [];

    public int Run()
    {
        var start = commands.Take();
        if (start.T != "start")
            return start.T == "stop" ? 0 : 2;

        output.WriteLine(Protocol.Hello(LibraryVersion(), Environment.IsPrivilegedProcess));
        // The program compares the version too and gives this helper up.
        if (start.Proto != Protocol.Version)
            return 2;

        Computer computer;
        try
        {
            computer = Open(start);
        }
        catch (Exception e)
        {
            return Fail("open", e);
        }

        try
        {
            Loop(computer, TimeSpan.FromMilliseconds(start.IntervalMs));
            return 0;
        }
        catch (Exception e)
        {
            return Fail("update", e);
        }
        finally
        {
            Close(computer);
        }
    }

    // The settings of InfoPanel/Monitors/LibreMonitor.cs.
    private static Computer Open(Command start)
    {
        StorageDevice.SmartUpdateCycleCount = start.SmartCycles;
        Computer computer = new()
        {
            IsCpuEnabled = true,
            IsGpuEnabled = true,
            IsMemoryEnabled = true,
            IsMotherboardEnabled = true,
            IsControllerEnabled = true,
            IsNetworkEnabled = true,
            IsStorageEnabled = start.Storage,
        };
        computer.Open();
        return computer;
    }

    private void Loop(Computer computer, TimeSpan interval)
    {
        var visitor = new UpdateVisitor(Skipped);
        int generation = 0;
        string? sent = null;
        while (true)
        {
            computer.Accept(visitor);
            var round = Round.Collect(computer);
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
                SwitchStorage(computer, command.On);
        }
    }

    private void SwitchStorage(Computer computer, bool on)
    {
        try
        {
            computer.IsStorageEnabled = on;
        }
        catch (Exception e)
        {
            output.WriteLine(Protocol.Error("storage", e.Message));
        }
    }

    // Once per component: it would otherwise repeat every two seconds.
    private void Skipped(IHardware hardware, Exception e)
    {
        string id = hardware.Identifier.ToString();
        if (_failed.Add(id))
            output.WriteLine(Protocol.Error("update", $"{id}: {e.Message}"));
    }

    private int Fail(string where, Exception e)
    {
        Console.Error.WriteLine(e);
        output.WriteLine(Protocol.Error(where, e.Message));
        return 1;
    }

    private static void Close(Computer computer)
    {
        try
        {
            computer.Close();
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
