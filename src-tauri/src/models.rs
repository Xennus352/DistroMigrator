use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DistroInfo {
    pub id: String,
    pub name: String,
    pub version: String,
    pub codename: String,
    pub family: String,
    pub variant: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackageManagerInfo {
    pub id: String,
    pub name: String,
    pub available: bool,
    pub version: String,
    pub scope: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolInfo {
    pub id: String,
    pub name: String,
    pub version: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemInfo {
    pub os: String,
    pub os_name: String,
    pub architecture: String,
    pub distro: Option<DistroInfo>,
    pub package_managers: Vec<PackageManagerInfo>,
    pub tools: Vec<ToolInfo>,
    pub detected_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackageRecord {
    pub name: String,
    pub version: String,
    pub manager: String,
    pub explicitly_installed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DotfileEntry {
    pub path: String,
    pub content: String,
    pub encoding: String,
    pub size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DotfileBackup {
    pub source_path: String,
    pub entries: Vec<DotfileEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult {
    pub system: SystemInfo,
    pub packages: Vec<PackageRecord>,
    pub dotfiles: Vec<DotfileBackup>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupMetadata {
    pub schema_version: u32,
    pub exported_at: String,
    pub source_system: SystemInfo,
    pub application: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupPackageGroup {
    pub manager: String,
    pub packages: Vec<PackageRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupDocument {
    pub metadata: BackupMetadata,
    pub package_groups: Vec<BackupPackageGroup>,
    pub tools: Vec<ToolInfo>,
    pub dotfiles: Vec<DotfileBackup>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreItem {
    pub original_name: String,
    pub target_name: String,
    pub source_manager: String,
    pub target_manager: String,
    pub supported: bool,
    pub selected: bool,
    pub installed: Option<bool>,
    pub warning: Option<String>,
    #[serde(default)]
    pub imported_version: String,
    #[serde(default)]
    pub installed_version: Option<String>,
    #[serde(default)]
    pub latest_version: Option<String>,
    #[serde(default)]
    pub update_available: bool,
    #[serde(default)]
    pub resolution_status: String,
    #[serde(default)]
    pub exclusive_os: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppBuildInfo {
    pub version: String,
    pub package_format: String,
    pub target_os: String,
    pub target_arch: String,
    pub build_profile: String,
    pub uninstall_supported: bool,
    pub uninstall_hint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestorePreview {
    pub items: Vec<RestoreItem>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandPreview {
    pub manager: String,
    pub executable: String,
    pub args: Vec<String>,
    pub display: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackageInstallSpec {
    pub name: String,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub use_latest: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallRequest {
    pub job_id: String,
    pub manager: String,
    pub packages: Vec<String>,
    #[serde(default)]
    pub package_specs: Vec<PackageInstallSpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallProgress {
    pub job_id: String,
    pub package: String,
    pub state: String,
    pub message: String,
    pub completed: u32,
    pub total: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallSummary {
    pub job_id: String,
    pub manager: String,
    pub packages: Vec<String>,
    pub succeeded: bool,
    pub exit_code: Option<i32>,
    pub message: String,
    pub verified_packages: Vec<String>,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemDetails {
    pub hostname: String,
    pub username: String,
    pub os: String,
    pub os_version: String,
    pub kernel: String,
    pub arch: String,
    pub cpu: String,
    pub cpu_cores: usize,
    pub cpu_threads: usize,
    pub cpu_freq: String,
    pub memory_total: String,
    pub memory_used: String,
    pub memory_percent: f32,
    pub shell: String,
    pub shell_version: String,
    pub uptime: String,
}
