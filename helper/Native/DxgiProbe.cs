using System.Runtime.InteropServices;

namespace RodTune.Native;

internal static class DxgiProbe
{
    private static readonly Guid Factory1Guid = new("770aae78-f26f-4dba-a829-253c83d1b387");

    public static List<DxgiAdapterInfo> EnumerateAdapters()
    {
        var results = new List<DxgiAdapterInfo>();
        var iid = Factory1Guid;
        if (NativeMethods.CreateDXGIFactory1(ref iid, out var factoryPtr) != 0 || factoryPtr == IntPtr.Zero)
        {
            return results;
        }

        try
        {
            var factory = (IDXGIFactory1)Marshal.GetObjectForIUnknown(factoryPtr);
            for (uint i = 0; ; i++)
            {
                var hr = factory.EnumAdapters1(i, out var adapter);
                if (hr != 0 || adapter is null)
                {
                    break;
                }

                try
                {
                    if (adapter.GetDesc1(out var desc) == 0)
                    {
                        const uint software = 2;
                        if ((desc.Flags & software) != 0)
                        {
                            continue;
                        }

                        results.Add(new DxgiAdapterInfo
                        {
                            Description = desc.Description?.Trim() ?? "GPU",
                            VendorId = desc.VendorId,
                            DedicatedVideoMemory = desc.DedicatedVideoMemory.ToUInt64()
                        });
                    }
                }
                finally
                {
                    Marshal.ReleaseComObject(adapter);
                }
            }

            Marshal.ReleaseComObject(factory);
        }
        catch
        {
            // DXGI is best effort. WMI still fills GPU name.
        }
        finally
        {
            Marshal.Release(factoryPtr);
        }

        return results;
    }

    [ComImport]
    [Guid("770aae78-f26f-4dba-a829-253c83d1b387")]
    [InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    private interface IDXGIFactory1
    {
        void SetPrivateData();
        void SetPrivateDataInterface();
        void GetPrivateData();
        void GetParent();
        void EnumAdapters();
        void MakeWindowAssociation();
        void GetWindowAssociation();
        void CreateSwapChain();
        void CreateSoftwareAdapter();
        [PreserveSig]
        int EnumAdapters1(uint adapter, out IDXGIAdapter1 ppAdapter);
        [PreserveSig]
        int IsCurrent();
    }

    [ComImport]
    [Guid("29038f61-3839-4626-91fd-086879011a05")]
    [InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    private interface IDXGIAdapter1
    {
        void SetPrivateData();
        void SetPrivateDataInterface();
        void GetPrivateData();
        void GetParent();
        void EnumOutputs();
        void GetDesc();
        void CheckInterfaceSupport();
        [PreserveSig]
        int GetDesc1(out DxgiAdapterDesc1 desc);
    }

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    private struct DxgiAdapterDesc1
    {
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 128)]
        public string Description;
        public uint VendorId;
        public uint DeviceId;
        public uint SubSysId;
        public uint Revision;
        public UIntPtr DedicatedVideoMemory;
        public UIntPtr DedicatedSystemMemory;
        public UIntPtr SharedSystemMemory;
        public long AdapterLuid;
        public uint Flags;
    }
}

internal sealed class DxgiAdapterInfo
{
    public string Description { get; set; } = "";
    public uint VendorId { get; set; }
    public ulong DedicatedVideoMemory { get; set; }
}
