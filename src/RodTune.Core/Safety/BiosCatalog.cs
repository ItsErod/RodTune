namespace RodTune.Core.Safety;

public static class BiosCatalog
{
    public const string FirmwareTrick =
        "If the PC boots too fast to mash keys, use Shift + Restart, then Troubleshoot, Advanced options, UEFI Firmware Settings.";

    public static readonly string[] BrandIds = ["asus", "msi", "gigabyte", "asrock", "dell", "hp", "lenovo", "acer", "oem", "generic"];

    public static string DetectVendor(string? manufacturer, string? product)
    {
        var text = $"{manufacturer} {product}".ToLowerInvariant();
        if (text.Contains("asus") || text.Contains("asustek") || text.Contains("rog") || text.Contains("tuf") || text.Contains("strix"))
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

        if (text.Contains("dell") || text.Contains("alienware"))
        {
            return "dell";
        }

        if (text.Contains("hewlett") || text.Contains("hp ") || text.StartsWith("hp") || text.Contains("omen") || text.Contains(" hp"))
        {
            return "hp";
        }

        if (text.Contains("lenovo") || text.Contains("legion"))
        {
            return "lenovo";
        }

        if (text.Contains("acer") || text.Contains("predator"))
        {
            return "acer";
        }

        if (text.Contains("biostar") || text.Contains("evga"))
        {
            return "oem";
        }

        return "generic";
    }

    public static string BrandLabel(string brand) => brand switch
    {
        "asus" => "ASUS",
        "msi" => "MSI",
        "gigabyte" => "Gigabyte / AORUS",
        "asrock" => "ASRock",
        "dell" => "Dell / Alienware",
        "hp" => "HP",
        "lenovo" => "Lenovo",
        "acer" => "Acer",
        "oem" => "Prebuilt / other",
        _ => "Other boards"
    };

    public static string BiosKey(string brand) => brand switch
    {
        "asus" => "Del or F2",
        "msi" => "Del",
        "gigabyte" => "Del",
        "asrock" => "F2 or Del",
        "dell" => "F2",
        "hp" => "F10, or Esc then F10",
        "lenovo" => "F1 or F2, or the Novo button",
        "acer" => "F2 or Del",
        _ => "Del or F2"
    };

    public static List<(string Id, string Label, string Body)> GuidesFor(string topic)
    {
        return BrandIds.Select(id => (id, BrandLabel(id), GuideBody(topic, id))).Where(item => item.Item3.Length > 0).ToList();
    }

    public static string GuideBody(string topic, string brand)
    {
        var key = BiosKey(brand);
        var steps = topic switch
        {
            "xmp" => brand switch
            {
                "asus" => "On EZ Mode, set D.O.C.P., EXPO, or XMP to the profile that matches the kit.",
                "msi" => "On EZ Mode, enable A-XMP or EXPO.",
                "gigabyte" => "On Easy Mode, enable X.M.P. or EXPO.",
                "asrock" => "Open OC Tweaker, DRAM Profile Configuration, and choose XMP or EXPO.",
                "dell" => "Open Memory or Performance and enable XMP or the memory profile if the menu shows it. Some Alienware boards lock this.",
                "hp" => "Open Advanced or Performance and look for XMP or Memory Profile. Many HP BIOS menus hide it.",
                "lenovo" => "Open Configuration or Advanced and look for Memory Profile, XMP, or EXPO. Legion boards sometimes show it under Overclocking.",
                "acer" => "Open Advanced or OC and enable XMP or EXPO if the option is present.",
                _ => "Find XMP, EXPO, or DOCP and enable the kit profile."
            },
            "rebar" => brand switch
            {
                "asus" => "Press F7 for Advanced Mode. Open Advanced, PCI Subsystem Settings, and enable Above 4G Decoding and Re-Size BAR Support.",
                "msi" => "Press F7 for Advanced. Open Settings, Advanced, PCIe/PCI Subsystem Settings, and enable Above 4G Memory and Re-Size BAR Support.",
                "gigabyte" => "Press F2 for Advanced. Open Settings, IO Ports, and set Above 4G Decoding and Re-Size BAR Support to Enabled.",
                "asrock" => "Open Advanced, PCI Configuration, and enable Above 4G Decoding and C.A.M.",
                "dell" => "Look under Video, Performance, or Advanced for Above 4G Decoding and Resizable BAR. Some Dell BIOS menus lock these.",
                "hp" => "Look under Advanced or Device Options for Above 4G Decoding and Resizable BAR.",
                "lenovo" => "Look under Devices, Video, or Advanced for Above 4G Decoding and Resizable BAR.",
                "acer" => "Look under Advanced or PCI for Above 4G Decoding and Resizable BAR.",
                _ => "Enable Above 4G Decoding and Resizable BAR, Smart Access Memory, or Re-Size BAR."
            },
            "curve" => brand switch
            {
                "asus" => "Press F7. Open Ai Tweaker or Advanced, AMD Overclocking, Precision Boost Overdrive, Curve Optimizer. Change one step at a time.",
                "msi" => "Press F7. Open OC, Advanced CPU Configuration, AMD Overclocking, Precision Boost Overdrive, Curve Optimizer.",
                "gigabyte" => "Press F2. Open Tweaker or Settings, AMD Overclocking, Precision Boost Overdrive, Curve Optimizer.",
                "asrock" => "Open Advanced, AMD Overclocking, Precision Boost Overdrive, Curve Optimizer.",
                _ => "If AMD Overclocking is visible, open Precision Boost Overdrive and Curve Optimizer. Many OEM BIOS menus hide it. RodTune will not change this for you. A milder start is about -15."
            },
            "pbo" => "Open AMD Overclocking, then Precision Boost Overdrive. Leave it on Auto unless you are deliberately tuning. RodTune does not change PBO.",
            "svm" => "Find SVM Mode, AMD-V, or Intel Virtualization and leave it enabled if you use virtualization or some anti-cheat features. RodTune does not change it.",
            "fans" => "Open the fan or Q-Fan, Smart Fan, or hardware monitor page. Set a smoother curve so the CPU is not stuck at a high idle temperature. RodTune does not write fan firmware.",
            "bios-update" => "Download the BIOS for this exact board from the manufacturer support page, then use the board's EZ Flash, M-Flash, Q-Flash, or Instant Flash tool. Do not power off during the flash.",
            "ftpm" => "Find fTPM, AMD fTPM switch, or PTT. Leave it enabled if Windows asks for TPM. RodTune does not change it.",
            _ => ""
        };

        if (string.IsNullOrWhiteSpace(steps))
        {
            return "";
        }

        return $"Enter BIOS with {key}. {steps} Save and reboot. {FirmwareTrick}";
    }
}
