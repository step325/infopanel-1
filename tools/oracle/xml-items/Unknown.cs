// A file as a later version might write it: unknown elements, attributes and types.
using System.Xml;

internal static class Unknown
{
    private const string Xsi = "http://www.w3.org/2001/XMLSchema-instance";

    public static void Write(string path, string newline)
    {
        using var w = XmlWriter.Create(path, Files.Settings(newline));
        w.WriteStartDocument();
        w.WriteStartElement("ArrayOfDisplayItem");
        w.WriteAttributeString("xmlns", "xsi", null, Xsi);
        w.WriteAttributeString("xmlns", "xsd", null, "http://www.w3.org/2001/XMLSchema");
        Item(w, "TextDisplayItem", () =>
        {
            w.WriteElementString("Before", "first");
            w.WriteElementString("Name", "kept");
            w.WriteStartElement("Binding");
            w.WriteAttributeString("kind", "a&b<c>d\"e'f\tg\r\nh\ni\rj");
            w.WriteElementString("Chip", "x & y\nz");
            w.WriteElementString("Empty", "");
            w.WriteStartElement("Nil");
            w.WriteAttributeString("nil", Xsi, "true");
            w.WriteEndElement();
            w.WriteStartElement("Full"); w.WriteFullEndElement();
            w.WriteEndElement();
            w.WriteElementString("Hidden", "true");
            w.WriteElementString("SensorType", "Hwmon");
        });
        Item(w, "FutureDisplayItem", () => { w.WriteElementString("Name", "from the future"); });
        Item(w, "SensorDisplayItem", () =>
        {
            w.WriteElementString("SensorType", "Quantum");
            w.WriteElementString("ValueType", "MEDIAN");
        });
        w.WriteStartElement("Stranger"); w.WriteString("x"); w.WriteEndElement();
        w.WriteEndElement();
    }

    private static void Item(XmlWriter w, string type, System.Action body)
    {
        w.WriteStartElement("DisplayItem");
        w.WriteAttributeString("type", Xsi, type);
        body();
        w.WriteEndElement();
    }
}
