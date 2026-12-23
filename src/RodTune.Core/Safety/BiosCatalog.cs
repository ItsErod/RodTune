namespace RodTune.Core.Safety;

public static class BiosCatalog
{
    public const string FirmwareTrick =
        "If the PC boots too fast to mash keys, use Shift + Restart, then Troubleshoot, Advanced options, UEFI Firmware Settings.";

    public static string DetectVendor(string? manufacturer, string? product)
    {
        var text = $"{manufacturer} {product}".ToLowerInvariant();
        if (text.Contains("asus") || text.Contains("rog") || text.Contains("tuf") || text.Contains("strix"))
        {
            return "asus";
        }

        if (text.Contains("msi") || text.Contains("micro-star") || text.Contains("micro star"))
        {
            return "msi";
        }

        if (text.Contains("gigabyte") || text.Contains("aorus"))
        {
            return "gigabyte";
        }

        if (text.Contains("asrock"))
        {
            return "asrock";
        }

        if (text.Contains("dell") || text.Contains("alienware") || text.Contains("hp") || text.Contains("omen") ||
            text.Contains("lenovo") || text.Contains("legion") || text.Contains("biostar") || text.Contains("evga"))
        {
            return "oem";
        }

        return "generic";
    }

    public static List<(string Id, string Label, string Body)> GuidesFor(string topic)
    {
        return topic switch
        {
            "xmp" =>
            [
                ("asus", "ASUS", "Press Del or F2. On EZ Mode, set D.O.C.P., EXPO, or XMP to the profile that matches the kit, then save and reboot. " + FirmwareTrick),
                ("msi", "MSI", "Press Del. On EZ Mode, enable A-XMP or EXPO, then save and reboot. " + FirmwareTrick),
                ("gigabyte", "Gigabyte / AORUS", "Press Del. On Easy Mode, enable X.M.P. or EXPO, then save and reboot. " + FirmwareTrick),
                ("asrock", "ASRock", "Press F2 or Del. Open OC Tweaker, DRAM Profile Configuration, choose XMP or EXPO, then save and reboot. " + FirmwareTrick),
                ("oem", "Prebuilt / OEM", "Dell and Alienware usually use F2. HP OMEN usually uses F10. Lenovo Legion usually uses F1 or F2. Some OEM BIOS menus lock XMP or EXPO. If the profile is missing, the kit may stay at JEDEC speed. " + FirmwareTrick),
                ("generic", "Other boards", "Enter BIOS with Del or F2, find XMP, EXPO, or DOCP, enable the kit profile, save, and reboot. " + FirmwareTrick)
            ],
            "rebar" =>
            [
                ("asus", "ASUS", "Press Del or F2, then F7 for Advanced Mode. Open Advanced, PCI Subsystem Settings, enable Above 4G Decoding and Re-Size BAR Support, then save and reboot. " + FirmwareTrick),
                ("msi", "MSI", "Press Del, then F7 for Advanced. Open Settings, Advanced, PCIe/PCI Subsystem Settings, enable Above 4G Memory and Re-Size BAR Support, then save and reboot. " + FirmwareTrick),
                ("gigabyte", "Gigabyte / AORUS", "Press Del, then F2 for Advanced. Open Settings, IO Ports, set Above 4G Decoding and Re-Size BAR Support to Auto or Enabled, then save and reboot. " + FirmwareTrick),
                ("asrock", "ASRock", "Press F2 or Del. Open Advanced, PCI Configuration, enable Above 4G Decoding and C.A.M. (Clever Access Memory), then save and reboot. " + FirmwareTrick),
                ("oem", "Prebuilt / OEM", "Dell and Alienware: F2. HP OMEN: F10. Lenovo Legion: F1 or F2. Some OEM BIOS menus hide or lock Above 4G Decoding and Resizable BAR. If the option is missing, the firmware may not allow the change. " + FirmwareTrick),
                ("generic", "Other boards", "Enter BIOS, enable Above 4G Decoding and Resizable BAR, Smart Access Memory, or Re-Size BAR, then save and reboot. " + FirmwareTrick)
            ],
            "curve" =>
            [
                ("asus", "ASUS", "Press Del or F2, then F7. Open Ai Tweaker or Advanced, AMD Overclocking, Precision Boost Overdrive, Curve Optimizer. Change one step at a time and test stability. " + FirmwareTrick),
                ("msi", "MSI", "Press Del, then F7. Open OC, Advanced CPU Configuration, AMD Overclocking, Precision Boost Overdrive, Curve Optimizer. Change one step at a time. " + FirmwareTrick),
                ("gigabyte", "Gigabyte / AORUS", "Press Del, then F2. Open Tweaker or Settings, AMD Overclocking, Precision Boost Overdrive, Curve Optimizer. Change one step at a time. " + FirmwareTrick),
                ("asrock", "ASRock", "Press F2 or Del. Open Advanced, AMD Overclocking, Precision Boost Overdrive, Curve Optimizer. Change one step at a time. " + FirmwareTrick),
                ("oem", "Prebuilt / OEM", "Many Dell, HP, and Lenovo BIOS menus hide Curve Optimizer. If AMD Overclocking is missing, skip this tip. " + FirmwareTrick),
                ("generic", "Other boards", "If the BIOS exposes AMD Overclocking, open Precision Boost Overdrive and Curve Optimizer. Change one step at a time and test stability. " + FirmwareTrick)
            ],
            _ => []
        };
    }
}
