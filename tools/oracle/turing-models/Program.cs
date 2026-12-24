using InfoPanel.TuringPanel;

// The serial rows of the database: enum name and name shown to the user.
foreach (var info in TuringPanelModelDatabase.Models.Values.Where(m => !m.IsUsbDevice))
{
    Console.WriteLine($"{info.Model} {info.Width} {info.Height} {info.VendorId:x4} {info.ProductId:x4} {info.Name}");
}
