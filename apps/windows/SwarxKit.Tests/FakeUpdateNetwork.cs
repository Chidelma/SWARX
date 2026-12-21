using System;
using System.IO;
using System.Threading.Tasks;
using Swarx.Kit;

namespace Swarx.Kit.Tests;

public sealed class FakeUpdateNetwork(string packageText = "abc", bool fails = false) : IUpdateNetwork
{
    private const string Download = "https://github.com/Chidelma/SWARX/releases/download/v26.12.04.01/";
    private const string AbcHash = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    private const string ArmPackage = "Swarx-v26.12.04.01-win-arm64.zip";
    private const string IntelPackage = "Swarx-v26.12.04.01-win-x64.zip";

    public Task<string> TextAsync(Uri address) =>
        fails ? Task.FromException<string>(new System.Net.Http.HttpRequestException("offline")) : Task.FromResult(TextFor(address));

    public Task DownloadAsync(Uri address, string path) => File.WriteAllTextAsync(path, packageText);

    private static string TextFor(Uri address) => address.Host == "api.github.com" ? Answer : Checksums;

    private static string Checksums => $"{AbcHash}  {ArmPackage}\n{AbcHash}  {IntelPackage}\n";

    private static string Answer => $$"""
        {"tag_name": "v26.12.04.01", "html_url": "https://github.com/Chidelma/SWARX/releases/tag/v26.12.04.01",
         "assets": [
           {"name": "{{ArmPackage}}", "browser_download_url": "{{Download}}{{ArmPackage}}"},
           {"name": "{{IntelPackage}}", "browser_download_url": "{{Download}}{{IntelPackage}}"},
           {"name": "SHA256SUMS.txt", "browser_download_url": "{{Download}}SHA256SUMS.txt"}
         ]}
        """;
}
