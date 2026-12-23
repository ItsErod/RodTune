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
  | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8;

export interface MonitorInfo {
  name: string;
  currentHz: number;
  maxHz: number;
  stuckBelowMax: boolean;
}

export interface DriveInfoSnapshot {
  letter: string;
  label: string;
  freePercent: number;
  freeGb: number;
  totalGb: number;
  isSystemDrive: boolean;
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
}

export interface GuideCard {
  id: string;
  title: string;
  body: string;
}

export interface StartupApp {
  id: string;
  displayName: string;
  location: string;
  hive: string;
  isOffender: boolean;
  isProtected: boolean;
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
    ramType: string;
    xmpLikelyOff: boolean;
    gpuName: string;
    gpuVramGb: number;
    gpuDriverVersion: string;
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
  };
  findings: Finding[];
  guides: GuideCard[];
  startupApps: StartupApp[];
  healthScore: number;
  healthGrade: string;
  appliedFixes: string[];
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
}

export interface SiteConfig {
  autoSendReport: boolean;
  reportEndpoint: string;
  helperDownloadUrl: string;
}

export interface BackupItem {
  id: string;
  fixId: string;
  description: string;
  timestampUtc: string;
  irreversible: boolean;
  requiresAdmin: boolean;
}
