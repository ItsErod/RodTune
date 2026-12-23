using System.Diagnostics;
using System.Text;

namespace RodTune.Services.Scanning;

internal static class ProcessRunner
{
    public static string Run(string fileName, string arguments, int timeoutMs = 15000)
    {
        try
        {
            var psi = new ProcessStartInfo
            {
                FileName = fileName,
                Arguments = arguments,
                RedirectStandardOutput = true,
                RedirectStandardError = true,
                UseShellExecute = false,
                CreateNoWindow = true,
                StandardOutputEncoding = Encoding.UTF8
            };

            using var process = Process.Start(psi);
            if (process is null)
            {
                return "";
            }

            var output = process.StandardOutput.ReadToEnd();
            process.WaitForExit(timeoutMs);
            return output;
        }
        catch
        {
            return "";
        }
    }
}
