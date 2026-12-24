namespace Oracle;

/// The numbers every table is built from: hand picked edge cases and seeded random ones.
internal static class Values
{
    public static readonly double[] Edges =
    [
        0.0, -0.0, 1.0, -1.0, 0.5, -0.5, 1.5, -1.5, 2.5, -2.5, 3.5,
        0.05, 0.15, 0.25, 0.35, 0.45, 0.125, -0.125, 0.375, 2.675, 1.005, 12.345,
        -0.4, -0.04, -0.001, -0.005, -0.006, 0.004, 0.005, 0.006, 0.0005, 0.00005,
        0.1 + 0.2, 1.33, 12.3, 99.95, 99.995, 100.0, -100.0, 999.995, 999.5, 1000.0, -1000.0,
        1234.5, 1234567.891, -1234567.891, 100000.0, 10000000.0, 1234567890123.45,
        0.49999999999999994, -0.49999999999999994, 4503599627370495.5, 4503599627370497.0,
        999999999999999.0, 1e15, 1e16, -1e16, 1e17, 1e21, 1e22, 123456789012345678.0,
        1000000000000005.0, 1000000000000015.0, 9999999999999995.0,
        0.0001, 0.00001, 0.000001, 1.5e-5, 1e-7, 1e-10, 1e-300, 1e300,
        1.234567890123456, 0.1234567890123456, 100.00000000000001,
        2147483647.0, 2147483647.5, 2147483648.0, -2147483648.0, -2147483648.9, -2147483649.0,
        4294967295.0, 4294967296.0, 9.223372036854775807e18, -9.223372036854775808e18, 1e19,
        255.0, 255.9, 256.0, 300.0, -1.9, 1e10, -1e10,
        float.MaxValue, double.MaxValue, double.MinValue, double.Epsilon, 2.2250738585072014e-308,
        double.NaN, double.PositiveInfinity, double.NegativeInfinity,
    ];

    /// Random values of the shapes a sensor produces, plus raw bit patterns.
    public static IEnumerable<double> Random(int count)
    {
        var random = new System.Random(20261224);
        for (var i = 0; i < count; i++)
        {
            var sign = random.Next(2) == 0 ? 1.0 : -1.0;
            yield return (i % 6) switch
            {
                0 => BitConverter.Int64BitsToDouble(random.NextInt64(long.MinValue, long.MaxValue)),
                1 => sign * random.NextDouble() * Math.Pow(10, random.Next(-6, 20)),
                2 => sign * random.Next(0, 2_000_000) / 1000.0,
                3 => sign * random.Next(0, 100_000) / Math.Pow(2, random.Next(1, 12)),
                4 => (float)(sign * random.NextDouble() * 5000.0),
                _ => sign * (random.Next(0, 400_000) + 0.5) / Math.Pow(10, random.Next(0, 5)),
            };
        }
    }
}
