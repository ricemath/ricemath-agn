using System;
using System.Globalization;
using Ricemath.Agn;

public static class Example
{
    public static void Main()
    {
        double ratio = Agn.EddingtonRatio(1.0e46, 1.0e8);
        Console.WriteLine(string.Create(CultureInfo.InvariantCulture, $"Eddington ratio: {ratio:G6}"));

        Uncertain u = Agn.EddingtonRatioU(new Measured(1.0e46, 2.0e45), new Measured(1.0e8, 1.0e7));
        Console.WriteLine(string.Create(CultureInfo.InvariantCulture, $"With uncertainty: {u.Value:G6} +- {u.StdDev:G3}"));

        try
        {
            Agn.EddingtonRatio(-1.0, 1.0e8);
        }
        catch (AgnException e)
        {
            Console.WriteLine($"Error kind: {e.Kind}, argument: {e.Argument}");
        }
    }
}
