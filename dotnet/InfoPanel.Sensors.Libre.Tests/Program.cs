using InfoPanel.Sensors.Libre;

// A component whose update throws must stop showing values, as in the C# program, where the
// exception ends the monitoring and empties its dictionary. Here only its sensors go.
var computer = new SimulatedComputer { IsStorageEnabled = true };
var reports = new List<string>();
var visitor = new UpdateVisitor((hardware, e) => reports.Add($"{hardware.Identifier}: {e.Message}"));
var failures = 0;

const string Fan = "/lpc/simulated/0/fan/0";
const string Load = "/amdcpu/0/load/0";
const string Temperature = "/amdcpu/0/temperature/2";
const string Gpu = "/gpu-nvidia/0/smalldata/1";
const string Disk = "/nvme/0/temperature/0";
string[] all = [Fan, Load, Temperature, Gpu, Disk];

var healthy = Collect();
Check("every sensor of a healthy computer", Ids(healthy).SequenceEqual(all));

computer.Cpu.Fails = true;
var broken = Collect();
Check("the sensors of a failed component leave", Ids(broken).SequenceEqual([Fan, Gpu, Disk]));
Check("the values left are numbered as the catalog",
    broken.Values.Select(v => v.I).SequenceEqual([0, 1, 2]));
Check("the catalog changes with them", broken.Signature() != healthy.Signature());
Check("the failure is reported", reports.SequenceEqual(["/amdcpu/0: device lost"]));

Collect();
Check("an unbroken failure is reported once", reports.Count == 1);

computer.Cpu.Fails = false;
Check("they come back with the first good update", Ids(Collect()).SequenceEqual(all));

computer.Cpu.Fails = true;
Collect();
Check("a new failure is reported again", reports.Count == 2);

computer.Cpu.Fails = false;
computer.Board.Fails = true;
Check("the parts of a failed component that still update stay", Ids(Collect()).SequenceEqual(all));

Console.WriteLine(failures == 0 ? "all checks passed" : $"{failures} checks failed");
return failures == 0 ? 0 : 1;

Round Collect()
{
    computer.Accept(visitor);
    return Round.Collect(computer, visitor.Failed);
}

static IEnumerable<string> Ids(Round round) => round.Sensors.Select(s => s.id);

void Check(string what, bool ok)
{
    if (!ok)
        failures++;
    Console.WriteLine($"{(ok ? "ok  " : "FAIL")} {what}");
}
