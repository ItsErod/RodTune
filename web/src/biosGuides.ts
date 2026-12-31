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

export function biosSteps(topic: string, brand: string): string {
  const key = biosKey(brand);
  const table: Record<string, Record<string, string>> = {
    xmp: {
      asus: "On EZ Mode, set D.O.C.P., EXPO, or XMP to the profile that matches the kit.",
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
    ? "Find XMP, EXPO, or DOCP and enable the kit profile."
    : topic === "rebar"
      ? "Enable Above 4G Decoding and Resizable BAR if the menu shows them."
      : topic === "curve" || topic === "pbo"
        ? "If AMD Overclocking is visible, open Precision Boost Overdrive and Curve Optimizer. FPSTune will not change this. A milder start is about -15."
        : topic === "fans"
          ? "Open the fan or hardware monitor page and set a smoother curve."
          : topic === "svm"
            ? "Find SVM, AMD-V, or Intel Virtualization. FPSTune does not change it."
            : topic === "ftpm"
              ? "Find fTPM or PTT. FPSTune does not change it."
              : "Download the BIOS for this exact board from the manufacturer and use that board's flash tool.";
  return `Enter BIOS with ${key}. ${specific || fallback} Save and reboot. ${TRICK}`;
}

export function guideShareUrl(topic: string, brand: string): string {
  return `https://fpstune.erod.dev/g/${topic}?brand=${brand}`;
}

export type GuideStep = { title: string; sentence: string; diagram: string };

export function guideSteps(topic: string, brand: string): GuideStep[] {
  const key = biosKey(brand);
  const label = BIOS_BRANDS.find((item) => item.id === brand)?.label || "Other boards";
  const steps: GuideStep[] = [
    { title: "Enter BIOS", sentence: `Restart and tap ${key} until the ${label} BIOS screen appears.`, diagram: "boot-key" }
  ];
  if (topic === "rebar") {
    if (brand === "asus") {
      steps.push(
        { title: "Open Advanced Mode", sentence: "Press F7 to open Advanced Mode.", diagram: "asus-f7" },
        { title: "Open PCI settings", sentence: "Open Advanced, then PCI Subsystem Settings.", diagram: "asus-pci" },
        { title: "Turn both options on", sentence: "Enable Above 4G Decoding and Re-Size BAR Support.", diagram: "asus-rebar" }
      );
    } else if (brand === "msi") {
      steps.push(
        { title: "Open Advanced", sentence: "Press F7 for Advanced mode.", diagram: "msi-f7" },
        { title: "Open PCIe settings", sentence: "Open Settings, Advanced, then PCIe/PCI Subsystem Settings.", diagram: "msi-pci" },
        { title: "Turn both options on", sentence: "Enable Above 4G Memory and Re-Size BAR Support.", diagram: "msi-rebar" }
      );
    } else if (brand === "gigabyte") {
      steps.push(
        { title: "Open Advanced", sentence: "Press F2 for Advanced mode.", diagram: "gigabyte-f2" },
        { title: "Open IO Ports", sentence: "Open Settings, then IO Ports.", diagram: "gigabyte-io" },
        { title: "Turn both options on", sentence: "Set Above 4G Decoding and Re-Size BAR Support to Enabled.", diagram: "gigabyte-rebar" }
      );
    } else if (brand === "asrock") {
      steps.push(
        { title: "Open Advanced", sentence: "Open the Advanced tab.", diagram: "asrock-adv" },
        { title: "Open PCI Configuration", sentence: "Open PCI Configuration.", diagram: "asrock-pci" },
        { title: "Turn both options on", sentence: "Enable Above 4G Decoding and C.A.M.", diagram: "asrock-rebar" }
      );
    } else {
      steps.push({ title: "Find Resizable BAR", sentence: "Enable Above 4G Decoding and Resizable BAR if the menu shows them.", diagram: "generic-rebar" });
    }
  } else if (topic === "secureboot") {
    steps.push(
      { title: "Find Secure Boot", sentence: "Open the Boot or Security page and find Secure Boot.", diagram: "secure-boot" },
      { title: "Leave Windows keys", sentence: "FPSTune never writes BIOS settings. Change Secure Boot only if you choose to.", diagram: "secure-keys" }
    );
  } else if (brand === "asus") {
    steps.push(
      { title: "Open EZ Mode", sentence: "Stay on EZ Mode if you see it. The memory profile control is on that first screen.", diagram: "asus-ez" },
      { title: "Open Ai Overclock Tuner", sentence: "Open Ai Overclock Tuner, the same control some boards call D.O.C.P. or EXPO.", diagram: "asus-aico" },
      { title: "Pick the kit profile", sentence: "Choose the XMP, EXPO, or D.O.C.P. profile that matches the RAM kit.", diagram: "asus-profile" }
    );
  } else if (brand === "msi") {
    steps.push(
      { title: "Stay on EZ Mode", sentence: "MSI EZ Mode shows the memory buttons along the top.", diagram: "msi-ez" },
      { title: "Turn on A-XMP or EXPO", sentence: "Tap A-XMP or EXPO so it switches from Off to the kit profile.", diagram: "msi-axmp" }
    );
  } else if (brand === "gigabyte") {
    steps.push(
      { title: "Stay on Easy Mode", sentence: "Gigabyte Easy Mode shows X.M.P. or EXPO near the memory info.", diagram: "gigabyte-easy" },
      { title: "Enable X.M.P. or EXPO", sentence: "Set X.M.P. or EXPO to the profile for this RAM kit.", diagram: "gigabyte-xmp" }
    );
  } else if (brand === "asrock") {
    steps.push(
      { title: "Open OC Tweaker", sentence: "Open the OC Tweaker tab.", diagram: "asrock-oc" },
      { title: "Open DRAM profile", sentence: "Open DRAM Profile Configuration.", diagram: "asrock-dram" },
      { title: "Choose XMP or EXPO", sentence: "Pick the XMP or EXPO profile that matches the kit.", diagram: "asrock-profile" }
    );
  } else {
    steps.push({ title: "Find the memory profile", sentence: "Look for XMP, EXPO, or DOCP and enable the kit profile.", diagram: "generic-xmp" });
  }
  steps.push({ title: "Save and leave", sentence: "Save the change, then exit BIOS so Windows can start again.", diagram: "save-exit" });
  return steps;
}
