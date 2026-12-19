using System;
using System.Threading.Tasks;

namespace Swarx.Kit;

public interface IUpdateNetwork
{
    Task<string> TextAsync(Uri address);

    Task DownloadAsync(Uri address, string path);
}
