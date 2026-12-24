namespace Oracle;

/// The strings XmlSerializer is asked to read, per element type.
internal static class ReadInputs
{
    public static readonly string[] Numbers =
    [
        "1.5", " 1.5 ", "\t1.5\r\n", "\u00a01.5", "1.5\u00a0", "+1.5", "-1.5", "1,5", "1,000",
        ".5", "5.", "-.5", "+.5", ".", "", "   ", "-", "+", "1e5", "1E+05", "1e-05", "1.e5", ".e5",
        "1e", "1e+", "e5", "1.5e3.0", "INF", "-INF", "+INF", " INF ", " -INF", "inf", "Inf", "-inf",
        "NaN", "nan", "NAN", " NaN ", "-NaN", "+NaN", "Infinity", "-Infinity", "+Infinity",
        "infinity", "INFINITY", "-iNfInItY", "\u221e", "-\u221e", "-0", "-0.0", " -0", "+-1", "--1",
        "0x10", "1_000", "1 000", "- 1", "1.5.5", "1e400", "-1e400", "1e-400", "-1e-400",
        "4.9e-324", "00001", "1d", "1f", "12345678901234567890", "3.4028235e38", "3.4028236e38",
        "3.5e38", "0.1", "1E+15", "16777217", "1.00000017881393432617187499", "\u0661",
        "\u00a0NaN", "\u2003Infinity", "\u00a0-Infinity\u00a0", "\u2028nan", "\u0085+NaN",
        "\u3000-nan", "\u00a0INF", "\u00a0-INF", "\u200bNaN", "\u2003+Infinity\u2003",
    ];

    public static readonly string[] Booleans =
    [
        "true", "false", "1", "0", "True", "FALSE", " true ", "\ttrue\n", " 1 ", "\u00a0true",
        "yes", "", " ", "2", "01", "-1", "t",
    ];

    public static readonly string[] Integers =
    [
        "0", "1", "-1", "+1", "-0", "+0", " 42 ", "42\n", "\t42", "\u00a042", "00012", "1.0", "1.",
        "1e3", "", "  ", "-", "0x1A", "1,000", "- 1", "1 2", "\u0661", "127", "128", "255", "256",
        "2147483647", "2147483648", "-2147483648", "-2147483649", "4294967295", "4294967296",
        "9223372036854775807", "9223372036854775808", "-9223372036854775808",
        "000000000000000000000000000000000000000000007", "99999999999999999999999999999999999999999",
    ];

    public static readonly string[] Guids =
    [
        "b1480583-5510-4f08-9ecb-acc427ab1afe", "B1480583-5510-4F08-9ECB-ACC427AB1AFE",
        " b1480583-5510-4f08-9ecb-acc427ab1afe ", "\tb1480583-5510-4f08-9ecb-acc427ab1afe\r\n",
        "\u00a0b1480583-5510-4f08-9ecb-acc427ab1afe", "b148058355104f089ecbacc427ab1afe",
        "{b1480583-5510-4f08-9ecb-acc427ab1afe}", "(b1480583-5510-4f08-9ecb-acc427ab1afe)",
        "{b1480583-5510-4f08-9ecb-acc427ab1afe)", "{b148058355104f089ecbacc427ab1afe}",
        "urn:uuid:b1480583-5510-4f08-9ecb-acc427ab1afe", "b1480583-5510-4f08-9ecb-acc427ab1af",
        "b1480583-5510-4f08-9ecb-acc427ab1afe0", "g1480583-5510-4f08-9ecb-acc427ab1afe",
        "b14805835-510-4f08-9ecb-acc427ab1afe", "b1480583 5510 4f08 9ecb acc427ab1afe",
        "00000000-0000-0000-0000-000000000000", "", " ",
        // A plus sign or "0x" in front of a group, which .NET reads.
        "+1480583-5510-4f08-9ecb-acc427ab1afe", "0x480583-5510-4f08-9ecb-acc427ab1afe",
        "+0X80583-5510-4f08-9ecb-acc427ab1afe", "b1480583-0x10-4f08-9ecb-acc427ab1afe",
        "b1480583-5510-+f08-9ecb-acc427ab1afe", "b1480583-5510-4f08-+0xb-acc427ab1afe",
        "b1480583-5510-4f08-9ecb-0xc427ab1afe", "b1480583-5510-4f08-9ecb-acc4+7ab1afe",
        "b1480583-5510-4f08-9ecb-acc40xab1afe", "++480583-5510-4f08-9ecb-acc427ab1afe",
        "0x+80583-5510-4f08-9ecb-acc427ab1afe", "0x0x0583-5510-4f08-9ecb-acc427ab1afe",
        "-1480583-5510-4f08-9ecb-acc427ab1afe", "x1480583-5510-4f08-9ecb-acc427ab1afe",
        "{+1480583-0x10-4f08-9ecb-acc427ab1afe}", "(0x480583-5510-4f08-9ecb-acc427ab1afe)",
        "+48058355104f089ecbacc427ab1afe0", "0x48058355104f089ecbacc427ab1afe",
    ];
}
