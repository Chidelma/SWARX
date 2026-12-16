using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;

namespace Swarx.Kit;

public static class PercentList
{
    private const double Percent = 100;
    private const string Separator = ", ";

    public static string Describe(IReadOnlyList<double> fractions) =>
        string.Join(Separator, fractions.Select(Format));

    private static string Format(double fraction) =>
        string.Create(CultureInfo.InvariantCulture, $"{Math.Round(fraction * Percent):0}%");
}
