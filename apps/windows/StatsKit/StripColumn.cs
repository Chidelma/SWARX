using System.Collections.Generic;

namespace Stats.Kit;

public sealed record StripColumn(string Icon, IReadOnlyList<StripSegment> Value);
