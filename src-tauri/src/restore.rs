use crate::models::{BackupDocument, PackageRecord, RestoreItem, RestorePreview, SystemInfo};

fn inventory_manager(manager: &str) -> &str {
    match manager {
        "dpkg" => "apt",
        "slackware-local" => "pkgtools-inventory",
        other => other,
    }
}

pub fn mark_installed(
    preview: &mut RestorePreview,
    packages: &[PackageRecord],
    scan_warnings: Vec<String>,
) {
    let reliable = scan_warnings.is_empty();
    preview.warnings.extend(scan_warnings);
    for item in &mut preview.items {
        let manager = inventory_manager(if item.target_manager.is_empty() {
            &item.source_manager
        } else {
            &item.target_manager
        });
        let found = packages.iter().any(|package| {
            inventory_manager(&package.manager) == manager
                && if matches!(manager, "winget" | "choco" | "windows-inventory") {
                    package.name.eq_ignore_ascii_case(&item.target_name)
                } else {
                    package.name == item.target_name
                }
        });
        item.installed = if found {
            Some(true)
        } else if reliable
            && matches!(
                manager,
                "apt"
                    | "pacman"
                    | "dnf"
                    | "zypper"
                    | "apk"
                    | "xbps"
                    | "emerge"
                    | "nix"
                    | "pkgtools-inventory"
                    | "flatpak"
                    | "snap"
                    | "brew"
                    | "winget"
                    | "choco"
                    | "windows-inventory"
            )
        {
            Some(false)
        } else {
            None
        };
        if found {
            item.selected = false;
        }
    }
}

fn available(system: &SystemInfo, manager: &str) -> bool {
    system
        .package_managers
        .iter()
        .any(|candidate| candidate.id == manager && candidate.available)
}

fn preferred_system_manager(system: &SystemInfo) -> Option<String> {
    if system.os == "Windows" {
        // Cross-OS aliases below are WinGet IDs, not Scoop/Chocolatey names.
        return ["winget"]
            .into_iter()
            .find(|manager| available(system, manager))
            .map(ToOwned::to_owned);
    }

    let family = system
        .distro
        .as_ref()
        .map(|distro| distro.family.as_str())
        .unwrap_or("linux");
    let candidates: &[&str] = match family {
        "arch" => &["pacman"],
        "debian" => &["apt"],
        "fedora" => &["dnf"],
        "suse" => &["zypper"],
        "alpine" => &["apk"],
        "void" => &["xbps"],
        "gentoo" => &["emerge"],
        "nixos" => &["nix"],
        "slackware" => &[],
        _ => &[],
    };

    candidates
        .iter()
        .find(|manager| available(system, manager))
        .map(|manager| (*manager).to_string())
}

fn source_is_system_manager(manager: &str) -> bool {
    matches!(
        manager,
        "apt"
            | "dpkg"
            | "dnf"
            | "pacman"
            | "zypper"
            | "apk"
            | "xbps"
            | "emerge"
            | "winget"
            | "scoop"
            | "choco"
            | "nix"
    )
}

fn target_manager_for(source: &str, system: &SystemInfo) -> Option<String> {
    if source == "pkgtools-inventory" {
        return (system
            .distro
            .as_ref()
            .is_some_and(|distro| distro.family == "slackware")
            && available(system, "slackware-local"))
        .then(|| "slackware-local".to_string());
    }
    if matches!(
        source,
        "flatpak" | "snap" | "brew" | "pipx" | "cargo" | "uv" | "npm" | "pnpm"
    ) {
        return if available(system, source) {
            Some(source.to_string())
        } else {
            None
        };
    }
    let family = system.distro.as_ref().map(|distro| distro.family.as_str());
    if source == "nix" {
        return (family == Some("nixos") && available(system, "nix")).then(|| "nix".to_string());
    }
    if family == Some("nixos") || family == Some("slackware") {
        return None;
    }
    if (source == "emerge" && family != Some("gentoo"))
        || (family == Some("gentoo") && source != "emerge")
    {
        return None;
    }

    if source_is_system_manager(source) {
        if system.os == "Windows" && matches!(source, "winget" | "choco") {
            return available(system, source).then(|| source.to_string());
        }
        if source == "scoop" {
            return None;
        }
        preferred_system_manager(system)
    } else {
        None
    }
}

fn windows_to_linux_alias(name: &str) -> Option<&'static str> {
    match name.to_ascii_lowercase().as_str() {
        "git.git" => Some("git"),
        "github.desktop" => Some("github-desktop"),
        "microsoft.visualstudiocode" => Some("code"),
        "vlc.vlc" => Some("vlc"),
        "obsidian.obsidian" => Some("obsidian"),
        "discord.discord" => Some("discord"),
        "spotify.client" => Some("spotify"),
        "7zip.7zip" => Some("p7zip-full"),
        "python.python" | "python.python.3" | "python.python.3.12" | "python.python.3.13"
        | "python.python.3.14" => Some("python3"),
        "openjs.nodejs.lts" => Some("nodejs"),
        _ => None,
    }
}

fn linux_to_windows_alias(name: &str) -> Option<&'static str> {
    match name {
        "git" => Some("Git.Git"),
        "code" => Some("Microsoft.VisualStudioCode"),
        "vlc" => Some("VLC.VLC"),
        "obsidian" => Some("Obsidian.Obsidian"),
        "discord" => Some("Discord.Discord"),
        "spotify" => Some("Spotify.Client"),
        "python3" => Some("Python.Python.3.13"),
        "nodejs" => Some("OpenJS.NodeJS.LTS"),
        "7zip" | "p7zip-full" => Some("7zip.7zip"),
        _ => None,
    }
}

fn map_package_name(name: &str, source: &str, target: &SystemInfo) -> (String, Option<String>) {
    if !source_is_system_manager(source) {
        return (name.to_string(), None);
    }
    let family = target
        .distro
        .as_ref()
        .map(|distro| distro.family.as_str())
        .unwrap_or("linux");

    if target.os == "Windows" {
        if matches!(source, "winget" | "scoop" | "choco") {
            return (name.to_string(), None);
        }
        if let Some(alias) = linux_to_windows_alias(name) {
            return (
                alias.to_string(),
                Some(format!("Mapped `{name}` to `{alias}` for Windows.")),
            );
        }
        return (
            name.to_string(),
            Some("No verified Windows package mapping is available for this name.".into()),
        );
    }

    if matches!(source, "winget" | "scoop" | "choco") {
        if let Some(alias) = windows_to_linux_alias(name) {
            let alias = match (alias, family) {
                ("python3", "arch") => "python",
                ("p7zip-full", "arch" | "fedora" | "suse" | "alpine") => "7zip",
                _ => alias,
            };
            return (
                alias.to_string(),
                Some(format!(
                    "Mapped `{name}` to `{alias}`. Availability still depends on enabled repositories."
                )),
            );
        }
        return (
            name.to_string(),
            Some("No verified Linux package mapping is available for this identifier.".into()),
        );
    }

    let mapped = match (source, family) {
        ("apt" | "dpkg", "arch") => match name {
            "python3" => "python",
            "python3-pip" => "python-pip",
            "pip" | "python-pip" => "pip",
            "docker.io" => "docker",
            _ => name,
        },
        ("apt" | "dpkg", "fedora") => match name {
            "python3" => "python3",
            "python3-pip" => "python3-pip",
            "docker.io" => "docker",
            _ => name,
        },
        ("pacman", "debian") => match name {
            "python" => "python3",
            "python-pip" | "pip" => "python3-pip",
            "docker" => "docker.io",
            _ => name,
        },
        ("pacman", "fedora") => match name {
            "python" => "python3",
            "python-pip" | "pip" => "python3-pip",
            _ => name,
        },
        ("dnf", "debian") => match name {
            "python3" => "python3",
            "python3-pip" => "python3-pip",
            "docker" => "docker.io",
            _ => name,
        },
        _ => name,
    };

    let mapped = mapped
        .strip_suffix(":amd64")
        .or_else(|| mapped.strip_suffix(":arm64"))
        .unwrap_or(mapped);

    if mapped == name {
        (name.to_string(), None)
    } else {
        (
            mapped.to_string(),
            Some(format!(
                "Mapped `{name}` to `{mapped}` for this distribution."
            )),
        )
    }
}

pub fn prepare_restore(document: &BackupDocument, target: &SystemInfo) -> RestorePreview {
    let mut items = Vec::new();
    let mut warnings = Vec::new();

    for group in &document.package_groups {
        let Some(target_manager) = target_manager_for(&group.manager, target) else {
            warnings.push(format!(
                "No compatible target package manager was found for `{}` packages.",
                group.manager
            ));
            for package in &group.packages {
                items.push(RestoreItem {
                    original_name: package.name.clone(),
                    target_name: package.name.clone(),
                    source_manager: group.manager.clone(),
                    target_manager: String::new(),
                    supported: false,
                    selected: false,
                    installed: None,
                    warning: Some(if group.manager == "windows-inventory" {
                        "Inventory display name only; no installable package ID is available."
                            .into()
                    } else if group.manager == "pkgtools-inventory" {
                        "No unique matching local Slackware archive was found for this package."
                            .into()
                    } else {
                        "Install this manager on the target system first.".into()
                    }),
                });
            }
            continue;
        };

        for package in &group.packages {
            if group.manager == "pkgtools-inventory" {
                let archive_exists =
                    crate::packages::slackware_archive_for(&package.name).is_some();
                let target_manager = if archive_exists {
                    "slackware-local".to_string()
                } else {
                    String::new()
                };
                items.push(RestoreItem {
                    original_name: package.name.clone(), target_name: package.name.clone(),
                    source_manager: group.manager.clone(), target_manager,
                    supported: archive_exists, selected: false,
                    installed: None,
                    warning: Some(if archive_exists {
                        "A matching local archive was found. Review its source and integrity before installing; DistroMigrator does not verify Slackware archive signatures.".into()
                    } else {
                        "No unique matching local Slackware package archive was found; installation is unavailable for this item.".into()
                    }),
                });
                continue;
            }
            let (target_name, mapping_warning) =
                map_package_name(&package.name, &group.manager, target);
            let unknown_linux_id = target.os == "Windows"
                && source_is_system_manager(&group.manager)
                && !matches!(group.manager.as_str(), "winget" | "scoop" | "choco")
                && linux_to_windows_alias(&package.name).is_none();
            let unknown_windows_id = target.os != "Windows"
                && matches!(group.manager.as_str(), "winget" | "scoop" | "choco")
                && windows_to_linux_alias(&package.name).is_none();
            let warning = match mapping_warning {
                Some(message) => Some(message),
                None if target_manager != group.manager && group.manager != "dpkg" => {
                    Some(format!(
                        "`{}` packages will be restored with `{target_manager}`.",
                        group.manager
                    ))
                }
                None => None,
            };

            items.push(RestoreItem {
                original_name: package.name.clone(),
                target_name,
                source_manager: group.manager.clone(),
                target_manager: target_manager.clone(),
                supported: !unknown_windows_id && !unknown_linux_id,
                // A backup is input data, not approval to install. Users select each item.
                selected: false,
                installed: None,
                warning,
            });
        }
    }

    RestorePreview { items, warnings }
}

#[cfg(test)]
mod tests {
    use super::{mark_installed, prepare_restore, target_manager_for};
    use crate::models::{
        BackupDocument, BackupMetadata, BackupPackageGroup, DistroInfo, PackageManagerInfo,
        PackageRecord, SystemInfo,
    };

    #[test]
    fn installed_detection_uses_mapped_target_names_and_matching_managers() {
        let host = target("Linux", "debian", &["apt"]);
        let mut result = preview("winget", &["Git.Git", "VLC.VLC"], &host);
        let installed = vec![
            PackageRecord {
                name: "git".into(),
                version: "2.0".into(),
                manager: "dpkg".into(),
                explicitly_installed: true,
            },
            PackageRecord {
                name: "vlc".into(),
                version: String::new(),
                manager: "snap".into(),
                explicitly_installed: true,
            },
        ];
        mark_installed(&mut result, &installed, vec![]);
        assert_eq!(result.items[0].installed, Some(true));
        assert!(!result.items[0].selected);
        assert_eq!(result.items[1].installed, Some(false));
    }

    #[test]
    fn a_failed_inventory_never_claims_packages_are_missing() {
        let mut result = preview("apt", &["git"], &target("Linux", "debian", &["apt"]));
        mark_installed(&mut result, &[], vec!["APT scan failed".into()]);
        assert_eq!(result.items[0].installed, None);
        assert!(
            result
                .warnings
                .iter()
                .any(|warning| warning == "APT scan failed")
        );
    }

    #[test]
    fn windows_package_ids_are_compared_without_case() {
        let mut result = preview("winget", &["Git.Git"], &target("Windows", "", &["winget"]));
        let installed = vec![PackageRecord {
            name: "git.git".into(),
            version: String::new(),
            manager: "winget".into(),
            explicitly_installed: true,
        }];
        mark_installed(&mut result, &installed, vec![]);
        assert_eq!(result.items[0].installed, Some(true));
    }

    #[test]
    fn windows_restore_keeps_the_original_manager_when_available() {
        let target = SystemInfo {
            os: "Windows".into(),
            os_name: "windows".into(),
            architecture: "x86_64".into(),
            distro: None,
            package_managers: ["winget", "scoop"]
                .iter()
                .map(|id| PackageManagerInfo {
                    id: (*id).into(),
                    name: (*id).into(),
                    available: true,
                    version: String::new(),
                    scope: "system".into(),
                })
                .collect(),
            tools: vec![],
            detected_at: String::new(),
        };
        assert_eq!(target_manager_for("scoop", &target), None);
        assert_eq!(target_manager_for("choco", &target), None);
    }

    #[test]
    fn slackware_inventory_requires_a_local_archive_manager() {
        let with_archives = target("Linux", "slackware", &["installpkg", "slackware-local"]);
        assert_eq!(
            target_manager_for("pkgtools-inventory", &with_archives).as_deref(),
            Some("slackware-local")
        );
        let no_archives = target("Linux", "slackware", &["installpkg"]);
        assert_eq!(target_manager_for("pkgtools-inventory", &no_archives), None);
    }
    fn target(os: &str, family: &str, managers: &[&str]) -> SystemInfo {
        SystemInfo {
            os: os.into(),
            os_name: os.to_lowercase(),
            architecture: "x86_64".into(),
            distro: (os == "Linux").then(|| DistroInfo {
                id: family.into(),
                name: family.into(),
                family: family.into(),
                version: String::new(),
                codename: String::new(),
                variant: String::new(),
            }),
            package_managers: managers
                .iter()
                .map(|id| PackageManagerInfo {
                    id: (*id).into(),
                    name: (*id).into(),
                    available: true,
                    version: String::new(),
                    scope: "system".into(),
                })
                .collect(),
            tools: vec![],
            detected_at: String::new(),
        }
    }

    fn preview(source: &str, names: &[&str], target: &SystemInfo) -> crate::models::RestorePreview {
        let document = BackupDocument {
            metadata: BackupMetadata {
                schema_version: 1,
                exported_at: String::new(),
                source_system: target.clone(),
                application: "DistroMigrator".into(),
            },
            package_groups: vec![BackupPackageGroup {
                manager: source.into(),
                packages: names
                    .iter()
                    .map(|name| PackageRecord {
                        name: (*name).into(),
                        version: String::new(),
                        manager: source.into(),
                        explicitly_installed: true,
                    })
                    .collect(),
            }],
            tools: vec![],
            dotfiles: vec![],
        };
        prepare_restore(&document, target)
    }

    #[test]
    fn linux_to_windows_maps_known_ids_and_leaves_unknown_names_unselected() {
        let result = preview(
            "apt",
            &["git", "python3", "linux-headers"],
            &target("Windows", "", &["winget"]),
        );
        assert_eq!(result.items[0].target_name, "Git.Git");
        assert_eq!(result.items[1].target_name, "Python.Python.3.13");
        assert!(!result.items[0].selected);
        assert!(!result.items[2].selected);
        // WinGet IDs must never be passed to Scoop.
        assert!(!preview("apt", &["git"], &target("Windows", "", &["scoop"])).items[0].supported);
    }

    #[test]
    fn windows_to_linux_uses_family_names_and_leaves_unknown_ids_unselected() {
        let result = preview(
            "winget",
            &["Git.Git", "Python.Python.3.13", "Vendor.Unknown"],
            &target("Linux", "arch", &["pacman"]),
        );
        assert_eq!(result.items[0].target_name, "git");
        assert_eq!(result.items[1].target_name, "python");
        assert!(!result.items[0].selected);
        assert!(!result.items[2].selected);
    }

    #[test]
    fn portable_package_names_and_windows_native_ids_are_preserved() {
        let windows = target("Windows", "", &["winget", "scoop", "npm"]);
        assert_eq!(
            preview("npm", &["code"], &windows).items[0].target_name,
            "code"
        );
        assert_eq!(
            preview("scoop", &["git"], &windows).items[0].target_name,
            "git"
        );
        assert!(!preview("windows-inventory", &["Git"], &windows).items[0].supported);
    }

    #[test]
    fn linux_family_migration_previews_use_target_managers() {
        for (family, manager, python) in [
            ("debian", "apt", "python3"),
            ("fedora", "dnf", "python3"),
            ("arch", "pacman", "python"),
            ("suse", "zypper", "python3"),
            ("alpine", "apk", "python3"),
            ("void", "xbps", "python3"),
        ] {
            let result = preview(
                "winget",
                &["Git.Git", "Python.Python.3.13"],
                &target("Linux", family, &[manager]),
            );
            assert_eq!(result.items[0].target_manager, manager);
            assert_eq!(result.items[1].target_name, python);
            crate::installer::preview_package_install(
                manager,
                &result
                    .items
                    .iter()
                    .map(|item| item.target_name.clone())
                    .collect::<Vec<_>>(),
            )
            .unwrap();
        }
    }

    #[test]
    fn unknown_linux_family_does_not_guess_a_system_manager() {
        let result = preview("winget", &["Git.Git"], &target("Linux", "other", &["apk"]));
        assert!(result.items[0].target_manager.is_empty());
        assert!(!result.items[0].supported);
    }

    #[test]
    fn unverified_cross_platform_names_cannot_be_selected() {
        let windows = preview(
            "apt",
            &["linux-headers"],
            &target("Windows", "", &["winget"]),
        );
        assert!(!windows.items[0].supported);
        assert!(!windows.items[0].selected);

        let linux = preview(
            "winget",
            &["Vendor.Unknown"],
            &target("Linux", "debian", &["apt"]),
        );
        assert!(!linux.items[0].supported);
        assert!(!linux.items[0].selected);
    }

    #[test]
    fn safe_items_are_never_preselected_from_backup_data() {
        let result = preview(
            "apt",
            &["git", "curl"],
            &target("Linux", "debian", &["apt"]),
        );
        assert!(
            result
                .items
                .iter()
                .all(|item| item.supported && !item.selected)
        );
    }

    #[test]
    fn gentoo_atoms_stay_on_portage_while_portable_packages_can_follow() {
        let gentoo = target("Linux", "gentoo", &["emerge", "flatpak"]);
        let native = preview("emerge", &["app-vcs/git"], &gentoo);
        assert_eq!(native.items[0].target_manager, "emerge");
        assert!(!native.items[0].selected);
        assert!(native.items[0].supported);
        assert!(!preview("apt", &["git"], &gentoo).items[0].supported);
        assert!(preview("flatpak", &["org.mozilla.firefox"], &gentoo).items[0].supported);
    }
}
