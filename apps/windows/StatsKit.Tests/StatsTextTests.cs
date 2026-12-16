using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Reflection;
using System.Resources;
using Microsoft.VisualStudio.TestTools.UnitTesting;
using Stats.Kit;

namespace Stats.Kit.Tests;

[TestClass]
public sealed class StatsTextTests
{
    private static readonly ResourceManager Table = new(StatsText.TableName, typeof(StatsText).Assembly);

    private static readonly CultureInfo French = CultureInfo.GetCultureInfo("fr");

    public static IEnumerable<object[]> TextNames =>
        typeof(StatsText).GetMembers(BindingFlags.Public | BindingFlags.Static)
            .Where(member => member is PropertyInfo || (member is MethodInfo method && !method.IsSpecialName))
            .Select(member => new object[] { member.Name });

    [TestMethod]
    [DynamicData(nameof(TextNames))]
    public void TheTableHasTheText(string name) => Assert.IsNotNull(Table.GetString(name, CultureInfo.InvariantCulture));

    [TestMethod]
    [DynamicData(nameof(TextNames))]
    public void TheFrenchTableHasTheText(string name) =>
        Assert.IsNotNull(Table.GetResourceSet(French, true, false)?.GetString(name));

    [TestMethod]
    public void FrenchTextComesFromTheFrenchTable() =>
        Assert.AreEqual("Ouvrir à la connexion", Table.GetString(nameof(StatsText.LaunchAtLogin), French));

    [TestMethod]
    public void AFormatPutsTheValueIntoTheText() => Assert.AreEqual("CPU use", StatsText.MeterUse("CPU"));

    [TestMethod]
    public void APlainTextComesBackInEnglish() => Assert.AreEqual("Launch at login", StatsText.LaunchAtLogin);
}
