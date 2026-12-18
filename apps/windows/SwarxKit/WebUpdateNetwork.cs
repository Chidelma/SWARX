using System;
using System.IO;
using System.Net.Http;
using System.Threading.Tasks;

namespace Swarx.Kit;

public sealed class WebUpdateNetwork : IUpdateNetwork
{
    private const string AgentName = "Swarx";
    private static readonly HttpClient Client = CreateClient();

    public Task<string> TextAsync(Uri address) => Client.GetStringAsync(address);

    public async Task DownloadAsync(Uri address, string path)
    {
        await using var download = await Client.GetStreamAsync(address);
        await using var file = File.Create(path);
        await download.CopyToAsync(file);
    }

    private static HttpClient CreateClient()
    {
        var client = new HttpClient();
        client.DefaultRequestHeaders.UserAgent.ParseAdd(AgentName);
        return client;
    }
}
