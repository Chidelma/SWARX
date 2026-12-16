using System;
using System.Collections.Generic;
using System.Linq;

namespace Swarx.Kit;

public sealed record StripFit(int Count, int Gap, int Width)
{
    public static StripFit For(IReadOnlyList<int> widths, StripGaps gaps, int room)
    {
        var count = FittingCount(widths, gaps.Smallest, room);
        var gap = GapFor(widths.Take(count).Sum(), count, gaps, room);
        return new StripFit(count, gap, TotalWidth(widths, count, gap));
    }

    private static int FittingCount(IReadOnlyList<int> widths, int smallestGap, int room)
    {
        var count = widths.Count;
        while (count > 1 && TotalWidth(widths, count, smallestGap) > room)
        {
            count--;
        }
        return count;
    }

    private static int GapFor(int columnsWidth, int count, StripGaps gaps, int room)
    {
        if (count < 2)
        {
            return gaps.Wanted;
        }
        return Math.Clamp((room - columnsWidth) / (count - 1), gaps.Smallest, gaps.Wanted);
    }

    private static int TotalWidth(IReadOnlyList<int> widths, int count, int gap) =>
        widths.Take(count).Sum() + (gap * Math.Max(count - 1, 0));
}
