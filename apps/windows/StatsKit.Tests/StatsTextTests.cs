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

    public static IEnumerable<object[]> TextNames =>
        typeof(StatsText).GetMembers(BindingFlags.Public | BindingFlags.Static)
            .Where(member => member is PropertyInfo || (member is MethodInfo method && !method.IsSpecialName))
            .Select(member => new object[] { member.Name });

    [TestMethod]
    [DynamicData(nameof(TextNames))]
    public void TheTableHasTheText(string name) => Assert.IsNotNull(Table.GetString(name, CultureInfo.InvariantCulture));

    [TestMethod]
    public void AFormatPutsTheValueIntoTheText() => Assert.AreEqual("CPU use", StatsText.MeterUse("CPU"));

    [TestMethod]
    public void APlainTextComesBackInEnglish() => Assert.AreEqual("Launch at login", StatsText.LaunchAtLogin);
}
