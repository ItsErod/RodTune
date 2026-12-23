using System.Net.Http.Headers;
using System.Text.Json;
using RodTune.Core.Safety;

namespace RodTune.Services.Update;

internal sealed class HelperUpdateStatus
{
    public string CurrentVersion { get; set; } = "";
    public string? LatestVersion { get; set; }
    public string State { get; set; } = "unknown";
    public string Message { get; set; } = "";
}

internal static class HelperUpdater
{
    private static readonly HttpClient Http = CreateClient();
    public static HelperUpdateStatus LastStatus { get; private set; } = new()
    {
        CurrentVersion = CurrentVersion(),
        State = "unknown",
        Message = "Helper update has not been checked yet."
    };

    public static string CurrentVersion()
    {
        return typeof(HelperUpdater).Assembly.GetName().Version?.ToString(3) ?? "0.0.0";
    }

    public static async Task<HelperUpdateStatus> CheckAsync(bool allowInstall, Func<bool> isBusy, int port, string token, string? localUrl)
    {
        var status = new HelperUpdateStatus { CurrentVersion = CurrentVersion() };
        try
        {
            using var cts = new CancellationTokenSource(TimeSpan.FromSeconds(4));
            using var response = await Http.GetAsync(HelperUpdate.LatestReleaseApi, cts.Token).ConfigureAwait(false);
            if (!response.IsSuccessStatusCode)
            {
                status.State = "unavailable";
                status.Message = "Could not check for a helper update.";
                LastStatus = status;
                return status;
            }

            using var doc = JsonDocument.Parse(await response.Content.ReadAsStringAsync(cts.Token).ConfigureAwait(false));
            var tag = doc.RootElement.GetProperty("tag_name").GetString() ?? "";
            status.LatestVersion = tag.TrimStart('v', 'V');
            if (!HelperUpdate.IsNewer(status.CurrentVersion, status.LatestVersion))
            {
                status.State = "current";
                status.Message = "Helper is up to date.";
                LastStatus = status;
                return status;
            }

            status.State = "available";
            status.Message = $"Updating helper to v{status.LatestVersion}";
            if (!allowInstall || isBusy())
            {
                status.Message = isBusy()
                    ? $"Helper v{status.LatestVersion} is available after the current scan or fix finishes."
                    : status.Message;
                LastStatus = status;
                return status;
            }

            var exeUrl = FindAsset(doc.RootElement, "RodTune-Helper.exe");
            var hashUrl = FindAsset(doc.RootElement, "RodTune-Helper.exe.sha256");
            if (exeUrl is null || hashUrl is null || !HelperUpdate.IsAllowedDownloadUrl(exeUrl) || !HelperUpdate.IsAllowedDownloadUrl(hashUrl))
            {
                status.State = "failed";
                status.Message = "The latest release is missing a helper download or hash file.";
                LastStatus = status;
                return status;
            }

            var installed = await DownloadAndSwapAsync(exeUrl, hashUrl, port, token, localUrl).ConfigureAwait(false);
            status.State = installed ? "restarting" : "failed";
            status.Message = installed ? $"Updating helper to v{status.LatestVersion}" : "Helper update failed. Still running the current version.";
            LastStatus = status;
            return status;
        }
        catch
        {
            status.State = "unavailable";
            status.Message = "Could not check for a helper update.";
            LastStatus = status;
            return status;
        }
    }

    public static void DeleteOldExe()
    {
        try
        {
            var exe = Environment.ProcessPath;
            if (string.IsNullOrWhiteSpace(exe))
            {
                return;
            }

            var old = exe + ".old";
            if (File.Exists(old))
            {
                File.Delete(old);
            }
        }
        catch
        {
            // The previous exe can be removed on a later start.
        }
    }

    private static async Task<bool> DownloadAndSwapAsync(string exeUrl, string hashUrl, int port, string token, string? localUrl)
    {
        var current = Environment.ProcessPath;
        if (!HelperSelfDelete.IsHelperExe(current))
        {
            return false;
        }

        var dir = Path.GetDirectoryName(current)!;
        var temp = Path.Combine(dir, "RodTune-Helper.exe.new");
        var old = current + ".old";
        try
        {
            var hashText = await DownloadTextAsync(hashUrl).ConfigureAwait(false);
            var bytes = await DownloadBytesAsync(exeUrl).ConfigureAwait(false);
            if (bytes is null || !HelperUpdate.HashMatches(bytes, hashText))
            {
                return false;
            }

            await File.WriteAllBytesAsync(temp, bytes).ConfigureAwait(false);
            if (File.Exists(old))
            {
                File.Delete(old);
            }

            File.Move(current!, old);
            File.Move(temp, current!);
            var args = $"--port {port} --token {token} --no-browser";
            if (!string.IsNullOrWhiteSpace(localUrl))
            {
                args += $" --local-url {localUrl}";
            }

            System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo
            {
                FileName = current!,
                Arguments = args,
                UseShellExecute = false
            });
            Environment.Exit(0);
            return true;
        }
        catch
        {
            try
            {
                if (File.Exists(temp))
                {
                    File.Delete(temp);
                }

                if (!File.Exists(current!) && File.Exists(old))
                {
                    File.Move(old, current!);
                }
            }
            catch
            {
                // Keep the current process running if the swap cannot finish.
            }

            return false;
        }
    }

    private static string? FindAsset(JsonElement release, string name)
    {
        if (!release.TryGetProperty("assets", out var assets))
        {
            return null;
        }

        foreach (var asset in assets.EnumerateArray())
        {
            if (asset.GetProperty("name").GetString() == name)
            {
                return asset.GetProperty("browser_download_url").GetString();
            }
        }

        return null;
    }

    private static async Task<byte[]?> DownloadBytesAsync(string url)
    {
        if (!HelperUpdate.IsAllowedDownloadUrl(url))
        {
            return null;
        }

        using var cts = new CancellationTokenSource(TimeSpan.FromSeconds(30));
        using var response = await Http.GetAsync(url, cts.Token).ConfigureAwait(false);
        if (!response.IsSuccessStatusCode || (response.RequestMessage?.RequestUri is { } final && !HelperUpdate.IsAllowedDownloadUrl(final.ToString())))
        {
            return null;
        }

        return await response.Content.ReadAsByteArrayAsync(cts.Token).ConfigureAwait(false);
    }

    private static async Task<string?> DownloadTextAsync(string url)
    {
        var bytes = await DownloadBytesAsync(url).ConfigureAwait(false);
        return bytes is null ? null : System.Text.Encoding.UTF8.GetString(bytes);
    }

    private static HttpClient CreateClient()
    {
        var client = new HttpClient { Timeout = TimeSpan.FromSeconds(8) };
        client.DefaultRequestHeaders.UserAgent.Add(new ProductInfoHeaderValue("RodTune", CurrentVersion()));
        client.DefaultRequestHeaders.Accept.Add(new MediaTypeWithQualityHeaderValue("application/vnd.github+json"));
        return client;
    }
}
