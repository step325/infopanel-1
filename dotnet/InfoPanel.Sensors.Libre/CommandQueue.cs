using System.Collections.Concurrent;

namespace InfoPanel.Sensors.Libre;

/// <summary>
/// Reads the commands on its own thread. A stop command, or the end of the input, which means
/// the program is gone, also ends the process if it has not ended by itself in time.
/// </summary>
internal sealed class CommandQueue
{
    private static readonly TimeSpan LastResort = TimeSpan.FromSeconds(5);
    private static readonly Command Stop = new("stop", Protocol.Version, false, 1, 0, false);

    private readonly BlockingCollection<Command> _commands = new();
    private Timer? _exit;

    public CommandQueue(TextReader input)
    {
        new Thread(() => Read(input)) { IsBackground = true, Name = "commands" }.Start();
    }

    public Command Take() => _commands.Take();

    public Command? Wait(TimeSpan limit) => _commands.TryTake(out var command, limit) ? command : null;

    private void Read(TextReader input)
    {
        try
        {
            while (input.ReadLine() is string line)
            {
                var command = Protocol.Parse(line);
                if (command is null)
                    continue;
                if (command.T == Stop.T)
                    break;
                _commands.Add(command);
            }
        }
        catch (IOException e)
        {
            Console.Error.WriteLine($"input lost: {e.Message}");
        }

        _commands.Add(Stop);
        // Opening the computer, or an update, may be stuck.
        _exit = new Timer(_ => Environment.Exit(0), null, LastResort, Timeout.InfiniteTimeSpan);
    }
}
