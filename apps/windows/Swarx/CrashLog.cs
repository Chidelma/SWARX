using System;
using System.IO;

namespace Swarx;

public static class CrashLog
{
    private const string FolderName = "Swarx";
    private const string FileName = "crash.log";

    public static void Write(object? error)
    {
        try
        {
            AppendLine($"{DateTime.Now:O} {error}{Environment.NewLine}");
        }
        catch (IOException)
        {
        }
    }

    private static void AppendLine(string line)
    {
        var folder = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), FolderName);
        Directory.CreateDirectory(folder);
        File.AppendAllText(Path.Combine(folder, FileName), line);
    }
}
