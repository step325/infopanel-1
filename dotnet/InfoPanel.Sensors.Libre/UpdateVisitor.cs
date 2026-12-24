using LibreHardwareMonitor.Hardware;

namespace InfoPanel.Sensors.Libre;

/// <summary>
/// The visitor of InfoPanel/Monitors/LibreMonitor.cs, except that a component whose update
/// throws is reported and skipped instead of ending the whole monitoring.
/// </summary>
internal sealed class UpdateVisitor(Action<IHardware, Exception> failed) : IVisitor
{
    public void VisitComputer(IComputer computer)
    {
        computer.Traverse(this);
    }

    public void VisitHardware(IHardware hardware)
    {
        try
        {
            hardware.Update();
        }
        catch (Exception e)
        {
            failed(hardware, e);
        }

        foreach (IHardware subHardware in hardware.SubHardware) subHardware.Accept(this);
    }

    public void VisitSensor(ISensor sensor) { }

    public void VisitParameter(IParameter parameter) { }
}
