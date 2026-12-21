using System.Collections.Generic;

namespace Swarx.Kit;

public sealed record StripColumn(IReadOnlyList<IconShape> Icon, IReadOnlyList<StripSegment> Top, IReadOnlyList<StripSegment> Bottom)
{
    public IReadOnlyList<StripSegment> UnderIcon { get; init; } = [];
}
