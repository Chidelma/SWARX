using System.Collections.Generic;
using System.Linq;
using Swarx.Bridge;

namespace Swarx.Kit;

public sealed record DriveSection(string Title, IReadOnlyList<DriveRow> Rows)
{
    public static DriveSection FromGroup(DriveGroup group, DriveList list) =>
        new(TitleOf(group.Kind), group.Items.Select(item => DriveRow.FromItem(item, list)).ToList());

    public static string TitleOf(DriveKind kind) => kind switch
    {
        DriveKind.Internal => SwarxText.InternalDrives,
        DriveKind.Network => SwarxText.Network,
        _ => SwarxText.ExternalDrives,
    };

    public bool Equals(DriveSection? other) =>
        other is not null && Title == other.Title && Rows.SequenceEqual(other.Rows);

    public override int GetHashCode() => Title.GetHashCode();
}
