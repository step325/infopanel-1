using System.Runtime.InteropServices;
using System.Text;

/// <summary>Builds a HWiNFO-like shared memory block with the original C# structures.</summary>
internal static partial class HwHashCopy
{
    // Larger than the structures on purpose: the reader must honour the header strides.
    private const int GroupStride = 264 + 8;
    private const int ReadingStride = 316 + 12;
    private const int HeaderSize = 44;

    private record Group(uint Id, uint Instance, string Name, string Custom);

    private record Row(uint Type, uint Sensor, uint Id, string Name, string Custom, string Unit, double[] Values);

    private static readonly Group[] Groups =
    [
        new(0xF0000100, 0, "[DESK-1] System: TEST", "System"),
        new(0xF0000300, 0, "CPU [#0]: AMD Ryzen", "My CPU"),
        new(0xF0000300, 1, "GPU [#0]: NVIDIA", "GPU"),
    ];

    private static readonly Row[] Rows =
    [
        new(1, 1, 0x01000000, "CPU (Tctl/Tdie)", "CPU temp", "°C", [45.5, 31.25, 88, 50.125]),
        new(3, 1, 0x03000000, "CPU Fan", "Fan", "RPM", [1200, 600, 2400, 1234.5]),
        new(7, 1, 0x07000000, "Charge d’été", "Été", "%", [12.5, 0, 100, 40]),
        new(1, 1, 0x01000000, "Duplicate name", "Dup", "V", [46.5, 30, 90, 51]),
        new(1, 2, 0x01000000, "CPU Fan", "Same name, other group", "°C", [55, 40, 70, 56]),
        new(2, 2, 0x02000000, new string('A', 128), "no terminator", "ABCDEFGHIJKLMNOP", [1.1, 1.0, 1.2, 1.15]),
        new(4, 2, 0x04000000, "Current", "", "A", [3, 2, 4, 3.5]),
        new(5, 2, 0x05000000, "Power", "", "W", [-0.5, -1, double.MaxValue, 0]),
        new(6, 2, 0x06000000, "Clock", "", "MHz", [3600, 800, 4700, 3000]),
        new(0, 0, 0x00000001, "Nothing", "", "", [0, 0, 0, 0]),
        new(8, 0, 0x08000001, "Other", "", "x", [1, 1, 1, 1]),
        new(9, 0, 0x08000002, "Unknown kind", "", "µV", [2, 2, 2, 2]),
    ];

    public static byte[] Build(Encoding encoding, uint signature)
    {
        var groupsAt = HeaderSize;
        var rowsAt = groupsAt + Groups.Length * GroupStride;
        var block = new byte[rowsAt + Rows.Length * ReadingStride];
        Array.Fill(block, (byte)0xEE);

        var header = new HWINFO_MEM
        {
            Sig = signature, Ver = 2, Rev = 1, PollTime = 0x0102030405060708,
            SS_OFFSET = (uint)groupsAt, SS_SIZE = GroupStride, SS_SensorElements = (uint)Groups.Length,
            OFFSET_Reading = (uint)rowsAt, SIZE_Reading = ReadingStride, TOTAL_ReadingElements = (uint)Rows.Length,
        };
        Put(block, 0, header);

        for (var i = 0; i < Groups.Length; i++)
        {
            var (g, at) = (Groups[i], groupsAt + i * GroupStride);
            Put(block, at, new HWHASH_HEADER { ID = g.Id, Instance = g.Instance, NameDefault = "", NameCustom = "" });
            PutText<HWHASH_HEADER>(block, at, "NameDefault", g.Name, 128, encoding);
            PutText<HWHASH_HEADER>(block, at, "NameCustom", g.Custom, 128, encoding);
        }

        for (var i = 0; i < Rows.Length; i++)
        {
            var (r, at) = (Rows[i], rowsAt + i * ReadingStride);
            Put(block, at, new HWHASH_ELEMENT
            {
                SENSOR_TYPE = (SENSOR_READING_TYPE)r.Type, Index = r.Sensor, ID = r.Id,
                NameDefault = "", NameCustom = "", Unit = "",
                Value = r.Values[0], ValueMin = r.Values[1], ValueMax = r.Values[2], ValueAvg = r.Values[3],
            });
            PutText<HWHASH_ELEMENT>(block, at, "NameDefault", r.Name, 128, encoding);
            PutText<HWHASH_ELEMENT>(block, at, "NameCustom", r.Custom, 128, encoding);
            PutText<HWHASH_ELEMENT>(block, at, "Unit", r.Unit, 16, encoding);
        }

        return block;
    }

    private static void Put<T>(byte[] block, int at, T value) where T : struct
    {
        var size = Marshal.SizeOf<T>();
        var pointer = Marshal.AllocHGlobal(size);
        try
        {
            Marshal.StructureToPtr(value, pointer, false);
            Marshal.Copy(pointer, block, at, size);
        }
        finally
        {
            Marshal.FreeHGlobal(pointer);
        }
    }

    // StructureToPtr would encode with the host's "ANSI" (UTF-8 on Linux): text goes in by hand
    // at the offset the marshaller reports, so that the code page is under control.
    private static void PutText<T>(byte[] block, int at, string field, string text, int size, Encoding encoding)
    {
        var bytes = encoding.GetBytes(text);
        if (bytes.Length > size) throw new InvalidOperationException($"{field} too long: {text}");
        var start = at + (int)Marshal.OffsetOf<T>(field);
        Array.Clear(block, start, size);
        bytes.CopyTo(block, start);
    }
}
