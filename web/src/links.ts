export function linksForFinding(id: string): { href: string; label: string }[] {
  if (id === "windows-search" || id === "windows-search-ok") return [{ href: "#guide-windows-search", label: "Open guide" }];
  if (id === "startup" || id === "startup-ok") return [{ href: "#startup-apps", label: "Choose apps" }];
  if (id === "overlays" || id === "stop-hogs") return [{ href: "#overlays", label: "See details" }, { href: "#guide-overlay", label: "Open guide" }, { href: "#guide-discord", label: "Open Discord guide" }];
  if (id === "display-stability" || id === "display-stability-na" || id === "kernel-power" || id === "display-stability-ok") {
    return [{ href: "#display-stability", label: "See details" }, { href: "#guide-ddu", label: "Open guide" }];
  }
  if (id === "vbs") return [{ href: "#guide-vbs", label: "Open guide" }];
  if (id === "vrr") return [{ href: "#guide-frame-cap", label: "Open guide" }];
  if (id === "gpu-temp" || id === "cpu-temp" || id === "temps-na") return [{ href: "#guide-cooling", label: "Open guide" }, { href: "#guide-ryzen", label: "Open guide" }];
  if (id === "gpu-driver") return [{ href: "#guide-nvidia-panel", label: "Open guide" }, { href: "#guide-amd-panel", label: "Open guide" }];
  if (id.startsWith("game-") || id === "games") return [{ href: "#game-tips", label: "See details" }];
  return [];
}

export function jumpTo(href: string, expandTips: () => void) {
  if (href === "#game-tips") expandTips();
  const id = href.replace("#", "");
  window.setTimeout(() => {
    const node = document.getElementById(id);
    if (!node) return;
    node.scrollIntoView({ behavior: "smooth", block: "start" });
    node.classList.add("anchor-flash");
    window.setTimeout(() => node.classList.remove("anchor-flash"), 1600);
  }, 50);
}
