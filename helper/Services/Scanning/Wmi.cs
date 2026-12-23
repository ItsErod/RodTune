using System.Management;

namespace RodTune.Services.Scanning;

internal static class Wmi
{
    public static List<ManagementObject> Query(string wql, string scope = @"root\cimv2")
    {
        var list = new List<ManagementObject>();
        try
        {
            using var searcher = new ManagementObjectSearcher(scope, wql);
            foreach (ManagementObject obj in searcher.Get())
            {
                list.Add(obj);
            }
        }
        catch
        {
            // WMI can fail on locked-down PCs. Callers treat missing data as Unknown.
        }

        return list;
    }

    public static string? String(ManagementBaseObject obj, string property)
    {
        try
        {
            return obj[property]?.ToString()?.Trim();
        }
        catch
        {
            return null;
        }
    }

    public static int Int(ManagementBaseObject obj, string property)
    {
        try
        {
            return obj[property] is null ? 0 : Convert.ToInt32(obj[property]);
        }
        catch
        {
            return 0;
        }
    }

    public static long Long(ManagementBaseObject obj, string property)
    {
        try
        {
            return obj[property] is null ? 0 : Convert.ToInt64(obj[property]);
        }
        catch
        {
            return 0;
        }
    }

    public static DateTime? CimDate(string? value)
    {
        if (string.IsNullOrWhiteSpace(value))
        {
            return null;
        }

        try
        {
            return ManagementDateTimeConverter.ToDateTime(value);
        }
        catch
        {
            return DateTime.TryParse(value, out var parsed) ? parsed : null;
        }
    }
}
