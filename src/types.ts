export type DistroInfo = {
  id: string;
  name: string;
  version: string;
  codename: string;
  family: string;
  variant: string;
};

export type PackageManagerInfo = {
  id: string;
  name: string;
  available: boolean;
  version: string;
  scope: string;
};

export type ToolInfo = {
  id: string;
  name: string;
  version: string;
  path: string;
};

export type RequirementInfo = {
  id: string;
  name: string;
  category: string;
  required: boolean;
  installed: boolean;
  version: string;
  detail: string;
  installable: boolean;
  installHint: string;
  autoInstall: boolean;
};

export type RequirementInstallResult = {
  id: string;
  success: boolean;
  message: string;
  output: string;
};

export type SystemInfo = {
  os: string;
  osName: string;
  architecture: string;
  distro: DistroInfo | null;
  packageManagers: PackageManagerInfo[];
  tools: ToolInfo[];
  detectedAt: string;
};

export type BackupHistoryEntry = {
  id: string;
  path: string;
  savedAt: string;
  packageCount: number;
  configurationCount: number;
};

export type BackupVerification = {
  verified: boolean;
  schemaVersion: number;
  packageCount: number;
  configurationCount: number;
  message: string;
};

export type PackageRecord = {
  name: string;
  version: string;
  manager: string;
  explicitlyInstalled: boolean;
};

export type DotfileEntry = {
  path: string;
  content: string;
  encoding: string;
  size: number;
};

export type DotfileBackup = {
  sourcePath: string;
  entries: DotfileEntry[];
};

export type ScanResult = {
  system: SystemInfo;
  packages: PackageRecord[];
  dotfiles: DotfileBackup[];
  warnings: string[];
};

export type BackupMetadata = {
  schemaVersion: number;
  exportedAt: string;
  sourceSystem: SystemInfo;
  application: string;
};

export type BackupPackageGroup = {
  manager: string;
  packages: PackageRecord[];
};

export type BackupDocument = {
  metadata: BackupMetadata;
  packageGroups: BackupPackageGroup[];
  tools: ToolInfo[];
  dotfiles: DotfileBackup[];
};

export type RestoreItem = {
  originalName: string;
  targetName: string;
  sourceManager: string;
  targetManager: string;
  supported: boolean;
  selected: boolean;
  installed: boolean | null;
  warning: string | null;
  importedVersion: string;
  installedVersion: string | null;
  latestVersion: string | null;
  updateAvailable: boolean;
  resolutionStatus: "available" | "convertible" | "unavailable" | string;
  exclusiveOs: string | null;
};

export type AppBuildInfo = {
  version: string;
  packageFormat: string;
  targetOs: string;
  targetArch: string;
  buildProfile: string;
  uninstallSupported: boolean;
  uninstallHint: string;
};

export type PackageInstallSpec = {
  name: string;
  version?: string | null;
  useLatest?: boolean;
};

export type RestorePreview = {
  items: RestoreItem[];
  warnings: string[];
};

export type CommandPreview = {
  manager: string;
  executable: string;
  args: string[];
  display: string;
};

export type InstallRequest = {
  jobId: string;
  manager: string;
  packages: string[];
  packageSpecs?: PackageInstallSpec[];
};

export type InstallProgress = {
  jobId: string;
  package: string;
  state: "started" | "running" | "succeeded" | "failed" | string;
  message: string;
  completed: number;
  total: number;
};

export type InstallSummary = {
  jobId: string;
  manager: string;
  packages: string[];
  succeeded: boolean;
  exitCode: number | null;
  message: string;
  verifiedPackages: string[];
  status: "succeeded" | "failed" | "partial" | "cancelled";
};

