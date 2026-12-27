export const BIOS_BRANDS = [
  { id: "asus", label: "ASUS" },
  { id: "msi", label: "MSI" },
  { id: "gigabyte", label: "Gigabyte / AORUS" },
  { id: "asrock", label: "ASRock" },
  { id: "dell", label: "Dell / Alienware" },
  { id: "hp", label: "HP" },
  { id: "lenovo", label: "Lenovo" },
  { id: "acer", label: "Acer" },
  { id: "oem", label: "Prebuilt / other" },
  { id: "generic", label: "Other boards" }
];

const KEYS: Record<string, string> = {
  asus: "Del or F2",
  msi: "Del",
  gigabyte: "Del",
  asrock: "F2 or Del",
  dell: "F2",
  hp: "F10, or Esc then F10",
  lenovo: "F1 or F2, or the Novo button",
  acer: "F2 or Del",
  oem: "Del or F2",
  generic: "Del or F2"
};

const TRICK = "If the PC boots too fast to mash keys, use Shift + Restart, then Troubleshoot, Advanced options, UEFI Firmware Settings.";

export function biosKey(brand: string): string {
  return KEYS[brand] || KEYS.generic;
}

const TITLES: Record<string, string> = {
  xmp: "Make your memory run at full speed",
  rebar: "Turn on Resizable BAR",
  curve: "Tune an AMD processor",
  pbo: "Tune an AMD processor",
  fans: "Set your fan speeds",
  svm: "Find the virtualization setting",
  ftpm: "Find the security chip setting"
};

export function biosTitle(topic: string): string {
  return TITLES[topic] || "Update your BIOS";
}

export function biosBrandLabel(brand: string): string {
  return BIOS_BRANDS.find((item) => item.id === brand)?.label || "Other boards";
}

// The part that happens inside BIOS, one step per line, for reading on a phone.
export function biosInsideSteps(topic: string, brand: string): string[] {
  return [
    biosSetting(topic, brand),
    "Save and exit. On most PCs, press F10 and then Enter. Your PC restarts by itself.",
    "If the screen stays black, wait a few minutes. The first start can be slow, and most PCs go back to the old setting by themselves if they don't like the new one."
  ];
}

function biosSetting(topic: string, brand: string): string {
  const table: Record<string, Record<string, string>> = {
    xmp: {
      asus: "On the first screen, find the setting called XMP, EXPO, or D.O.C.P. Change it from Disabled to the first profile in the list.",
      msi: "On EZ Mode, enable A-XMP or EXPO.",
      gigabyte: "On Easy Mode, enable X.M.P. or EXPO.",
      asrock: "Open OC Tweaker, DRAM Profile Configuration, and choose XMP or EXPO.",
      dell: "Open Memory or Performance and enable XMP or the memory profile if the menu shows it.",
      hp: "Open Advanced or Performance and look for XMP or Memory Profile.",
      lenovo: "Open Configuration or Advanced and look for Memory Profile, XMP, or EXPO.",
      acer: "Open Advanced or OC and enable XMP or EXPO if the option is present."
    },
    rebar: {
      asus: "Press F7 for Advanced Mode. Open Advanced, PCI Subsystem Settings, and enable Above 4G Decoding and Re-Size BAR Support.",
      msi: "Press F7 for Advanced. Open Settings, Advanced, PCIe/PCI Subsystem Settings, and enable Above 4G Memory and Re-Size BAR Support.",
      gigabyte: "Press F2 for Advanced. Open Settings, IO Ports, and set Above 4G Decoding and Re-Size BAR Support to Enabled.",
      asrock: "Open Advanced, PCI Configuration, and enable Above 4G Decoding and C.A.M."
    },
    curve: {
      asus: "Press F7. Open Ai Tweaker or Advanced, AMD Overclocking, Precision Boost Overdrive, Curve Optimizer. Change one step at a time.",
      msi: "Press F7. Open OC, Advanced CPU Configuration, AMD Overclocking, Precision Boost Overdrive, Curve Optimizer.",
      gigabyte: "Press F2. Open Tweaker or Settings, AMD Overclocking, Precision Boost Overdrive, Curve Optimizer.",
      asrock: "Open Advanced, AMD Overclocking, Precision Boost Overdrive, Curve Optimizer."
    }
  };
  const specific = table[topic]?.[brand];
  const fallback = topic === "xmp"
    ? "Find the setting called XMP, EXPO, or DOCP. Change it from Disabled to the first profile in the list."
    : topic === "rebar"
      ? "Enable Above 4G Decoding and Resizable BAR if the menu shows them."
      : topic === "curve" || topic === "pbo"
        ? "If AMD Overclocking is visible, open Precision Boost Overdrive and Curve Optimizer. RodTune will not change this. A milder start is about -15."
        : topic === "fans"
          ? "Open the fan or hardware monitor page and set a smoother curve."
          : topic === "svm"
            ? "Find SVM, AMD-V, or Intel Virtualization. RodTune does not change it."
            : topic === "ftpm"
              ? "Find fTPM or PTT. RodTune does not change it."
              : "Download the BIOS for this exact board from the manufacturer and use that board's flash tool.";
  return specific || fallback;
}

export function bootKeyTip(brand: string): string {
  return `To get there by hand, tap ${biosKey(brand)} as soon as the PC turns on. ${TRICK}`;
}

export function guideShareUrl(topic: string, brand: string): string {
  return `https://rodtune.erod.dev/g/${topic}?brand=${brand}`;
}
