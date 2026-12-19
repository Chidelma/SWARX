using System;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Linq;
using Microsoft.UI.Xaml;

namespace Swarx;

public static class ZipUpdateInstaller
{
    private const string ScriptName = "install-update.ps1";
    private const string ShellName = "powershell.exe";
    private const string Script = """
        param([int]$ProcessId, [string]$Archive, [string]$Target)
        Wait-Process -Id $ProcessId -Timeout 60 -ErrorAction SilentlyContinue
        try {
            Expand-Archive -LiteralPath $Archive -DestinationPath $Target -Force
            Remove-Item -LiteralPath $Archive -ErrorAction SilentlyContinue
        } finally {
            Start-Process -FilePath (Join-Path $Target 'Swarx.exe')
        }
        """;

    public static void Start(string archive)
    {
        var script = Path.Combine(Path.GetDirectoryName(archive)!, ScriptName);
        File.WriteAllText(script, Script);
        Process.Start(StartInfo(script, archive));
        Application.Current.Exit();
    }

    private static ProcessStartInfo StartInfo(string script, string archive)
    {
        var info = new ProcessStartInfo(ShellName) { CreateNoWindow = true, UseShellExecute = false };
        string[] arguments =
        [
            "-NoProfile", "-ExecutionPolicy", "Bypass", "-WindowStyle", "Hidden", "-File", script,
            "-ProcessId", Environment.ProcessId.ToString(CultureInfo.InvariantCulture),
            "-Archive", archive,
            "-Target", AppContext.BaseDirectory.TrimEnd(Path.DirectorySeparatorChar),
        ];
        arguments.ToList().ForEach(info.ArgumentList.Add);
        return info;
    }
}
