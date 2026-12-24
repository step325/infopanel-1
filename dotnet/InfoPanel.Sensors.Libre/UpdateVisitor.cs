using LibreHardwareMonitor.Hardware;

namespace InfoPanel.Sensors.Libre;

/// <summary>
/// The visitor of InfoPanel/Monitors/LibreMonitor.cs, except that a component whose update
/// throws is remembered and skipped instead of ending the whole monitoring.
/// </summary>
internal sealed class UpdateVisitor(Action<IHardware, Exception> failed) : IVisitor
{
    private readonly HashSet<string> _failed = [];

    /// <summary>
    /// Identifiers of the components whose last update threw: what they still hold is old.
    /// </summary>
    public IReadOnlySet<string> Failed => _failed;

    public void VisitComputer(IComputer computer)
    {
        computer.Traverse(this);
    }

    public void VisitHardware(IHardware hardware)
    {
        string id = hardware.Identifier.ToString();
        try
        {
            hardware.Update();
            _failed.Remove(id);
        }
        catch (Exception e)
        {
            // Once until it recovers: it would otherwise repeat every two seconds.
            if (_failed.Add(id))
                failed(hardware, e);
        }

        foreach (IHardware subHardware in hardware.SubHardware) subHardware.Accept(this);
    }

    public void VisitSensor(ISensor sensor) { }

    public void VisitParameter(IParameter parameter) { }
}
