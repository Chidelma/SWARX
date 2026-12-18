using System;
using System.IO;
using System.Reflection;

namespace Swarx.Utils;

public static class AppVersion
{
    private const string UnknownVersion = "0";
    private const string FolderName = "Swarx";
    private const string UpdatesFolderName = "Updates";

    public static string Current =>
        Assembly.GetEntryAssembly()?.GetCustomAttribute<AssemblyInformationalVersionAttribute>()?.InformationalVersion ?? UnknownVersion;

    public static string UpdateFolder =>
        Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), FolderName, UpdatesFolderName);
}
