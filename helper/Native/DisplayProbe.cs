using System.Runtime.InteropServices;
using RodTune.Core.Analysis;
using RodTune.Core.Models;
using RodTune.Services.Scanning;

namespace RodTune.Native;

internal static class DisplayProbe
{
    public static List<MonitorInfo> Scan()
    {
        var fromConfig = ScanDisplayConfig();
        if (fromConfig.Count > 0)
        {
            EnrichWithWmiNames(fromConfig);
            return fromConfig;
        }

        var fallback = ScanEnumDisplayDevices();
        EnrichWithWmiNames(fallback);
        return fallback;
    }

    public static int MaxHzAtCurrentResolution(string deviceName, int width, int height, int currentHz)
    {
        var maxHz = HardwareRules.NormalizeHz(currentHz);
        var mode = NewDevMode();
        for (var i = 0; NativeMethods.EnumDisplaySettings(deviceName, i, ref mode); i++)
        {
            if (mode.dmPelsWidth == width && mode.dmPelsHeight == height)
            {
                maxHz = Math.Max(maxHz, HardwareRules.NormalizeHz(mode.dmDisplayFrequency));
            }

            mode = NewDevMode();
        }

        if (maxHz <= currentHz)
        {
            mode = NewDevMode();
            for (var i = 0; NativeMethods.EnumDisplaySettings(deviceName, i, ref mode); i++)
            {
                maxHz = Math.Max(maxHz, HardwareRules.NormalizeHz(mode.dmDisplayFrequency));
                mode = NewDevMode();
            }
        }

        return Math.Max(maxHz, HardwareRules.NormalizeHz(currentHz));
    }

    public static NativeMethods.DevMode ReadCurrentMode(string deviceName)
    {
        var mode = NewDevMode();
        NativeMethods.EnumDisplaySettings(deviceName, NativeMethods.EnumCurrentSettings, ref mode);
        return mode;
    }

    public static NativeMethods.DevMode NewDevMode() => new()
    {
        dmSize = (short)Marshal.SizeOf<NativeMethods.DevMode>()
    };

    private static List<MonitorInfo> ScanDisplayConfig()
    {
        var results = new List<MonitorInfo>();
        try
        {
            if (GetDisplayConfigBufferSizes(2, out var pathCount, out var modeCount) != 0)
            {
                return results;
            }

            var paths = new DisplayConfigPathInfo[pathCount];
            var modes = new DisplayConfigModeInfo[modeCount];
            if (QueryDisplayConfig(2, ref pathCount, paths, ref modeCount, modes, IntPtr.Zero) != 0)
            {
                return results;
            }

            for (var i = 0; i < pathCount; i++)
            {
                var path = paths[i];
                var gdiName = ReadSourceName(path.SourceInfo.AdapterId, path.SourceInfo.Id);
                var friendly = ReadTargetName(path.TargetInfo.AdapterId, path.TargetInfo.Id);
                var current = ReadCurrentMode(gdiName);
                var currentHz = HardwareRules.NormalizeHz(current.dmDisplayFrequency);
                var configHz = HardwareRules.HzFromRational(path.TargetInfo.RefreshRate.Numerator, path.TargetInfo.RefreshRate.Denominator);
                if (configHz > currentHz)
                {
                    currentHz = configHz;
                }

                var width = current.dmPelsWidth;
                var height = current.dmPelsHeight;
                var maxHz = string.IsNullOrWhiteSpace(gdiName)
                    ? currentHz
                    : MaxHzAtCurrentResolution(gdiName, width, height, currentHz);

                var adapterName = ReadAdapterName(gdiName);
                results.Add(new MonitorInfo
                {
                    Name = string.IsNullOrWhiteSpace(friendly) ? (string.IsNullOrWhiteSpace(gdiName) ? $"Display {i + 1}" : gdiName) : friendly,
                    DeviceName = gdiName,
                    AdapterName = adapterName,
                    IsPrimary = current.dmPositionX == 0 && current.dmPositionY == 0,
                    Width = width,
                    Height = height,
                    CurrentHz = currentHz,
                    MaxHz = maxHz,
                    ConnectedToIntegratedGpu = LooksLikeIntegratedGpu(adapterName)
                });
            }
        }
        catch
        {
            return [];
        }

        return results
            .GroupBy(m => string.IsNullOrWhiteSpace(m.DeviceName) ? m.Name : m.DeviceName, StringComparer.OrdinalIgnoreCase)
            .Select(g => g.First())
            .OrderByDescending(m => m.IsPrimary)
            .ToList();
    }

    private static List<MonitorInfo> ScanEnumDisplayDevices()
    {
        var results = new List<MonitorInfo>();
        var adapter = new NativeMethods.DisplayDevice { cb = Marshal.SizeOf<NativeMethods.DisplayDevice>() };
        for (uint i = 0; NativeMethods.EnumDisplayDevices(null, i, ref adapter, 0); i++)
        {
            if ((adapter.StateFlags & NativeMethods.DisplayDeviceAttached) == 0 ||
                (adapter.StateFlags & NativeMethods.DisplayDeviceMirroring) != 0)
            {
                adapter.cb = Marshal.SizeOf<NativeMethods.DisplayDevice>();
                continue;
            }

            string? friendly = null;
            var monitor = new NativeMethods.DisplayDevice { cb = Marshal.SizeOf<NativeMethods.DisplayDevice>() };
            for (uint m = 0; NativeMethods.EnumDisplayDevices(adapter.DeviceName, m, ref monitor, 0); m++)
            {
                if (!string.IsNullOrWhiteSpace(monitor.DeviceString) &&
                    !monitor.DeviceString.Contains("Generic", StringComparison.OrdinalIgnoreCase))
                {
                    friendly = monitor.DeviceString;
                    break;
                }

                friendly ??= monitor.DeviceString;
                monitor.cb = Marshal.SizeOf<NativeMethods.DisplayDevice>();
            }

            var current = ReadCurrentMode(adapter.DeviceName);
            var currentHz = HardwareRules.NormalizeHz(current.dmDisplayFrequency);
            results.Add(new MonitorInfo
            {
                Name = string.IsNullOrWhiteSpace(friendly) ? adapter.DeviceName : friendly,
                DeviceName = adapter.DeviceName,
                AdapterName = adapter.DeviceString,
                IsPrimary = (adapter.StateFlags & NativeMethods.DisplayDevicePrimary) != 0,
                Width = current.dmPelsWidth,
                Height = current.dmPelsHeight,
                CurrentHz = currentHz,
                MaxHz = MaxHzAtCurrentResolution(adapter.DeviceName, current.dmPelsWidth, current.dmPelsHeight, currentHz),
                ConnectedToIntegratedGpu = LooksLikeIntegratedGpu(adapter.DeviceString)
            });

            adapter.cb = Marshal.SizeOf<NativeMethods.DisplayDevice>();
        }

        return results;
    }

    private static void EnrichWithWmiNames(List<MonitorInfo> monitors)
    {
        var names = new List<string>();
        foreach (var item in Wmi.Query("SELECT UserFriendlyName FROM WmiMonitorID", @"root\wmi"))
        {
            try
            {
                if (item["UserFriendlyName"] is ushort[] chars)
                {
                    var name = new string(chars.TakeWhile(c => c != 0).Select(c => (char)c).ToArray()).Trim();
                    if (!string.IsNullOrWhiteSpace(name))
                    {
                        names.Add(name);
                    }
                }
            }
            catch
            {
                // WMI monitor names are optional.
            }
        }

        for (var i = 0; i < monitors.Count && i < names.Count; i++)
        {
            if (string.IsNullOrWhiteSpace(monitors[i].Name) ||
                monitors[i].Name.Contains("Generic", StringComparison.OrdinalIgnoreCase) ||
                monitors[i].Name.Contains("NVIDIA", StringComparison.OrdinalIgnoreCase) ||
                monitors[i].Name.Contains("AMD", StringComparison.OrdinalIgnoreCase) ||
                monitors[i].Name.StartsWith(@"\\.\DISPLAY", StringComparison.OrdinalIgnoreCase))
            {
                monitors[i].Name = names[i];
            }
        }
    }

    private static string ReadAdapterName(string gdiName)
    {
        if (string.IsNullOrWhiteSpace(gdiName))
        {
            return "";
        }

        var adapter = new NativeMethods.DisplayDevice { cb = Marshal.SizeOf<NativeMethods.DisplayDevice>() };
        for (uint i = 0; NativeMethods.EnumDisplayDevices(null, i, ref adapter, 0); i++)
        {
            if (string.Equals(adapter.DeviceName, gdiName, StringComparison.OrdinalIgnoreCase))
            {
                return adapter.DeviceString;
            }

            adapter.cb = Marshal.SizeOf<NativeMethods.DisplayDevice>();
        }

        return "";
    }

    public static bool LooksLikeIntegratedGpu(string? name)
    {
        if (string.IsNullOrWhiteSpace(name))
        {
            return false;
        }

        var text = name.ToLowerInvariant();
        return text.Contains("intel") && (text.Contains("uhd") || text.Contains("iris") || text.Contains("graphics"))
               || text.Contains("amd radeon graphics")
               || text.Contains("radeon(tm) graphics")
               || text.Contains("microsoft basic");
    }

    private static string ReadTargetName(Luid adapterId, uint id)
    {
        var request = new DisplayConfigTargetDeviceName
        {
            Header = new DisplayConfigDeviceInfoHeader
            {
                Type = 2,
                Size = (uint)Marshal.SizeOf<DisplayConfigTargetDeviceName>(),
                AdapterId = adapterId,
                Id = id
            }
        };

        return DisplayConfigGetDeviceInfo(ref request) == 0
            ? request.MonitorFriendlyDeviceName?.Trim() ?? ""
            : "";
    }

    private static string ReadSourceName(Luid adapterId, uint id)
    {
        var request = new DisplayConfigSourceDeviceName
        {
            Header = new DisplayConfigDeviceInfoHeader
            {
                Type = 1,
                Size = (uint)Marshal.SizeOf<DisplayConfigSourceDeviceName>(),
                AdapterId = adapterId,
                Id = id
            }
        };

        return DisplayConfigGetDeviceInfo(ref request) == 0
            ? request.ViewGdiDeviceName?.Trim() ?? ""
            : "";
    }

    [DllImport("user32.dll")]
    private static extern int GetDisplayConfigBufferSizes(uint flags, out uint numPathArrayElements, out uint numModeInfoArrayElements);

    [DllImport("user32.dll")]
    private static extern int QueryDisplayConfig(
        uint flags,
        ref uint numPathArrayElements,
        [Out] DisplayConfigPathInfo[] pathArray,
        ref uint numModeInfoArrayElements,
        [Out] DisplayConfigModeInfo[] modeInfoArray,
        IntPtr currentTopologyId);

    [DllImport("user32.dll")]
    private static extern int DisplayConfigGetDeviceInfo(ref DisplayConfigTargetDeviceName request);

    [DllImport("user32.dll")]
    private static extern int DisplayConfigGetDeviceInfo(ref DisplayConfigSourceDeviceName request);

    [StructLayout(LayoutKind.Sequential)]
    private struct Luid
    {
        public uint LowPart;
        public int HighPart;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct DisplayConfigRational
    {
        public uint Numerator;
        public uint Denominator;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct DisplayConfigPathSourceInfo
    {
        public Luid AdapterId;
        public uint Id;
        public uint ModeInfoIdx;
        public uint StatusFlags;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct DisplayConfigPathTargetInfo
    {
        public Luid AdapterId;
        public uint Id;
        public uint ModeInfoIdx;
        public uint OutputTechnology;
        public uint Rotation;
        public uint Scaling;
        public DisplayConfigRational RefreshRate;
        public uint ScanLineOrdering;
        public int TargetAvailable;
        public uint StatusFlags;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct DisplayConfigPathInfo
    {
        public DisplayConfigPathSourceInfo SourceInfo;
        public DisplayConfigPathTargetInfo TargetInfo;
        public uint Flags;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct DisplayConfigModeInfo
    {
        public uint InfoType;
        public uint Id;
        public Luid AdapterId;
        public ulong Union0;
        public ulong Union1;
        public ulong Union2;
        public ulong Union3;
        public ulong Union4;
        public ulong Union5;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct DisplayConfigDeviceInfoHeader
    {
        public uint Type;
        public uint Size;
        public Luid AdapterId;
        public uint Id;
    }

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    private struct DisplayConfigTargetDeviceName
    {
        public DisplayConfigDeviceInfoHeader Header;
        public uint Flags;
        public uint OutputTechnology;
        public ushort EdidManufactureId;
        public ushort EdidProductCodeId;
        public uint ConnectorInstance;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 64)]
        public string MonitorFriendlyDeviceName;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 128)]
        public string MonitorDevicePath;
    }

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    private struct DisplayConfigSourceDeviceName
    {
        public DisplayConfigDeviceInfoHeader Header;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)]
        public string ViewGdiDeviceName;
    }
}
