using System;

static class Program
{
    // The body of CustomStepIndexConverter.Convert, unchanged; the count and the index
    // stand for customDisplayItem.Images.Count and Images.IndexOf(imageDisplayItem).
    static string Convert(int count, int index)
    {
        var step = 100.0 / (count - 1);

        int startValue = (int)Math.Ceiling(index * step);
        int endValue = startValue + (int)(step);

        if (index == count - 1)
        {
            return $"≤100%";
        }
        else
        {
            return $"≤{endValue - 1}%";
        }
    }

    static void Main(string[] args)
    {
        Console.OutputEncoding = System.Text.Encoding.UTF8;
        foreach (var arg in args)
        {
            var count = int.Parse(arg);
            var labels = new string[count];
            for (var index = 0; index < count; index++)
            {
                labels[index] = Convert(count, index);
            }
            Console.WriteLine($"{count}: {string.Join(' ', labels)}");
        }
    }
}
