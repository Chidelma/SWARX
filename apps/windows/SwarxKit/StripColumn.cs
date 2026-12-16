using System.Collections.Generic;

namespace Swarx.Kit;

public sealed record StripColumn(string Icon, IReadOnlyList<StripSegment> Top, IReadOnlyList<StripSegment> Bottom);
