using System.Collections.Generic;
using System.Linq;
using Swarx.Bridge;

namespace Swarx.Kit;

public sealed record DriveListPresentation(IReadOnlyList<DriveSection> Sections, string Message)
{
    public static DriveListPresentation Waiting { get; } = new([], string.Empty);

    public bool HasDrives => Sections.Count > 0;

    public bool ShowsMessage => Message.Length > 0;

    public static DriveListPresentation FromList(DriveList list) =>
        new(list.Groups.Select(group => DriveSection.FromGroup(group, list)).ToList(), string.Empty);

    public static DriveListPresentation FromFailure(string message) => new([], message);

    public bool Equals(DriveListPresentation? other) =>
        other is not null && Message == other.Message && Sections.SequenceEqual(other.Sections);

    public override int GetHashCode() => Message.GetHashCode();
}
