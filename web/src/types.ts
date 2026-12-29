export type FindingSeverity = "Good" | "Info" | "Warning" | "ActionNeeded" | 0 | 1 | 2 | 3;

export type FixKind =
  | "None"
  | "EnableHighPerformancePowerPlan"
  | "EnableGameMode"
  | "EnableHags"
  | "DisableGameDvr"
  | "DisableMouseAcceleration"
  | "CleanCaches"
  | "AddDefenderExclusions"
  | "DisableStartupApps"
  | "SetMonitorMaxHz"
  | "DisableEthernetPowerSaving"
  | "DisablePcieAspm"
  | "DisableNicInterruptModeration"
  | "DisableNicFlowControl"
  | "StopBackgroundHogs"
  | "RaiseTdrDelay"
  | "DisableFastStartup"
  | "RepairWindowsSearch"
  | "RebuildSearchIndex"
  | "EnableNvidiaMaxPerformance"
  | "EnableNvidiaLowLatency"
  | "SetNvidiaShaderCacheUnlimited"
  | "EnableAmdAntiLag"
  | "DisableFullscreenOptimizations"
  | "DisableMpo"
  | "EnableTimerResolutionRequests"
  | "SetVisualEffectsPerformance"
  | "DisableGameBarCapture"
  | "RepairStartMenu"
  | "RepairTaskbar"
  | "EnableNetworkAdapter"
  | "FlushDns"
  | "ResetNetworkStack"
  | "RepairAudio"
  | "SyncClock"
  | "RepairSystemFiles"
  | "RestartPendingUpdate"
  | number;

export interface MonitorInfo {
  name: string;
  deviceName?: string;
  adapterName?: string;
  isPrimary: boolean;
  currentHz: number;
  maxHz: number;
  stuckBelowMax: boolean;
  connectedToIntegratedGpu?: boolean;
}

export interface DriveInfoSnapshot {
  letter: string;
  label: string;
  freePercent: number;
  freeGb: number;
  totalGb: number;
  isSystemDrive: boolean;
  mediaType?: string;
}

export interface Finding {
  id: string;
  title: string;
  detail: string;
  severity: FindingSeverity;
  fix: FixKind;
  requiresAdmin: boolean;
  requiresReboot: boolean;
  category: string;
  biosOnly?: boolean;
  fpsImpact?: string;
  plainTitle?: string;
  plainSummary?: string;
  jargonHint?: string;
  section?: string;
  recommended?: boolean;
  guideSteps?: string[];
}

export interface GuideCard {
  id: string;
  title: string;
  body: string;
  selectedVendor?: string;
  vendors?: { id: string; label: string; body: string }[];
}

export interface StartupApp {
  id: string;
  displayName: string;
  valueName: string;
  location: string;
  hive: string;
  publisher?: string;
  source?: string;
  kind?: string;
  enabled?: boolean;
  isOffender: boolean;
  isProtected: boolean;
  locked?: boolean;
  keepByDefault?: boolean;
  requiresAdmin?: boolean;
  selected?: boolean;
}

export interface ScanReport {
  scannedAtUtc: string;
  hardware: {
    cpuName: string;
    cpuCores: number;
    cpuThreads: number;
    motherboard: string;
    biosVersion: string;
    biosDate: string;
    powerPlanName: string;
    totalRamGb: number;
    ramStickCount: number;
    ramLayout: string;
    ramConfiguredMhz: number;
    ramConfiguredMts?: number;
    ramClockMhz?: number;
    ramRatedMts?: number;
    xmpState?: string;
    ramSpeedDisplay?: string;
    ramType: string;
    xmpLikelyOff: boolean;
    gpuName: string;
    gpuVramGb: number;
    gpuVramMib?: number;
    gpuDriverVersion: string;
    gpuDriverDisplay?: string;
    gpuVendor?: string;
    gpuDriverDate: string;
    resizableBarStatus: string;
    monitors: MonitorInfo[];
    drives: DriveInfoSnapshot[];
    caches: {
      nvidiaDxCacheBytes: number;
      amdDxCacheBytes: number;
      userTempBytes: number;
      windowsTempBytes: number;
      totalBytes: number;
    };
  };
  windows: {
    gameModeEnabled: boolean | null;
    hagsEnabled: boolean | null;
    gameDvrEnabled: boolean;
    mouseAccelerationEnabled: boolean;
    vrrEnabled?: boolean | null;
  };
  findings: Finding[];
  guides: GuideCard[];
  startupApps: StartupApp[];
  detectedGames?: DetectedGame[];
  gameTips?: GameTip[];
  overlays?: OverlayProcess[];
  thermals?: { gpuCelsius?: number | null; cpuCelsius?: number | null; gpuSource: string; cpuSource: string };
  network?: { adapterName: string; adapterType: string; linkSpeed: string; dnsServers: string[]; dnsLabel: string; energyEfficientEthernetEnabled: boolean; realtekGaming25GbE?: boolean };
  pcie?: { currentWidth?: number | null; maxWidth?: number | null; currentGeneration?: number | null; maxGeneration?: number | null; belowMaxLink: boolean };
  uptime?: { hours: number; needsRestart: boolean };
  displayStability?: { tdrCount: number; nvidiaDriverErrorCount: number; amdDriverErrorCount: number; kernelPowerCount: number; mostRecentUtc?: string | null; mostRecentHangUtc?: string | null; mostRecentKernelPowerUtc?: string | null; readable: boolean; recentEvents?: { source: string; eventId: number; timeUtc: string; excerpt: string; kernelPower: boolean }[] };
  biosVendor?: string;
  biosVersion?: string;
  pcName?: string;
  healthScore: number;
  healthGrade: string;
  appliedFixes: string[];
  startupKeepIds?: string[];
  audit?: HealthAudit;
}

export interface HealthAudit {
  summary: string;
  problemCount: number;
  okCount: number;
  problems: Finding[];
  passed: Finding[];
}

export interface HelperCommand {
  id: string;
  title: string;
  plain: string;
  jargonHint?: string;
  needsAdmin: boolean;
  section: string;
  confirm?: string;
}

export interface JobStatus {
  running: boolean;
  kind: string;
  id: string;
  percent: number;
  message: string;
  result?: { success: boolean; message: string };
}

export interface DetectedGame {
  id: string;
  name: string;
  driveLetter: string;
  mediaType: string;
  onHdd: boolean;
}

export interface GameTip {
  gameId: string;
  gameName: string;
  tips: string[];
  settings?: string[];
}

export interface OverlayProcess {
  name: string;
  processName: string;
  note: string;
  safeToClose: boolean;
  canClose?: boolean;
  guideOnly?: boolean;
  kept?: boolean;
}

export interface ReportPayload {
  displayName: string;
  kind: "scan" | "updated";
  healthScore: number;
  healthGrade: string;
  cpu: string;
  gpu: string;
  ram: string;
  powerPlan: string;
  monitors: string[];
  issues: string[];
  appliedFixes: string[];
  scannedAtUtc: string;
  beforeAfter: string[];
  displayStability: string;
  undoneFixes?: string[];
}

export interface HistoryScan {
  id: string;
  scannedAt: string;
  healthScore: number;
  healthGrade: string;
  kind: string;
  payload: ReportPayload;
}

export interface HistoryDevice {
  historyKey: string;
  displayName: string;
  latestScore: number;
  latestGrade: string;
  scanCount: number;
  lastSeen: string;
}

export interface HelperIdentity {
  historyKey: string;
  detectedName: string;
  nameSource: string;
  savedName?: string | null;
  discordUserId?: string | null;
  theme?: string | null;
}

export interface SiteConfig {
  autoSendReport: boolean;
  reportEndpoint: string;
  helperDownloadUrl: string;
  discordClientId?: string;
  historyEndpoint?: string;
  adminEndpoint?: string;
  latestHelperVersion?: string;
}

export interface BackupItem {
  id: string;
  fixId: string;
  description: string;
  timestampUtc: string;
  irreversible: boolean;
  requiresAdmin: boolean;
}
