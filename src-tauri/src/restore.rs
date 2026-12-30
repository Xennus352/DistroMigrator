use std::{
    collections::{HashMap, HashSet},
    process::Stdio,
    sync::OnceLock,
    time::Duration,
};

use tokio::{sync::Mutex, time::timeout};

use crate::models::{BackupDocument, PackageRecord, RestoreItem, RestorePreview, SystemInfo};

fn inventory_manager(manager: &str) -> &str {
    match manager {
        "dpkg" => "apt",
        "yay" | "paru" => "pacman",
        "slackware-local" => "pkgtools-inventory",
        other => other,
    }
}

/// Compare two version strings (semver / distro versions like `2.43.0-1ubuntu7.1` vs `2.45.2-1`).
/// Returns `true` if `latest` is strictly newer than `current`.
pub fn is_version_newer(current: &str, latest: &str) -> bool {
    let cur = normalize_version_core(current);
    let lat = normalize_version_core(latest);
    if cur.is_empty() || lat.is_empty() || cur == lat {
        return false;
    }
    let cur_parts = version_segments(&cur);
    let lat_parts = version_segments(&lat);
    let max_len = cur_parts.len().max(lat_parts.len());
    for i in 0..max_len {
        let c = cur_parts.get(i).copied().unwrap_or(0);
        let l = lat_parts.get(i).copied().unwrap_or(0);
        if l > c {
            return true;
        }
        if l < c {
            return false;
        }
    }
    false
}

fn normalize_version_core(version: &str) -> String {
    let trimmed = version.trim().trim_start_matches(['v', 'V']);
    // Strip Debian/RPM epoch like "1:"
    let without_epoch = trimmed
        .split_once(':')
        .map(|(_, rest)| rest)
        .unwrap_or(trimmed);
    // Strip build metadata "+..." or "~..."
    let core = without_epoch
        .split(['+', '~'])
        .next()
        .unwrap_or(without_epoch);
    core.trim().to_string()
}

fn version_segments(version: &str) -> Vec<u64> {
    version
        .split(|c: char| !c.is_ascii_digit())
        .filter(|part| !part.is_empty())
        .filter_map(|part| part.parse::<u64>().ok())
        .collect()
}

/// Normalize a display name (especially from `windows-inventory` or mixed sources)
/// into `(canonical_slug, extracted_version)`.
pub fn normalize_display_name(raw: &str) -> (String, Option<String>) {
    let trimmed = raw.trim();
    // Extract embedded version like "7-Zip 19.00 (x64)" or "KeyMagic version 2.0.0.6"
    let mut extracted_version: Option<String> = None;
    let cleaned_parens = strip_parenthetical_arch_and_version(trimmed, &mut extracted_version);

    let mut tokens: Vec<&str> = cleaned_parens.split_whitespace().collect();
    // Strip trailing architecture or edition markers and version numbers
    while let Some(&last) = tokens.last() {
        let lower = last.to_ascii_lowercase();
        if matches!(
            lower.as_str(),
            "x64"
                | "x86"
                | "x86_64"
                | "arm64"
                | "64-bit"
                | "32-bit"
                | "(x64)"
                | "(x86)"
                | "(64-bit)"
                | "(32-bit)"
        ) {
            tokens.pop();
            continue;
        }
        let stripped = last.trim_start_matches(['v', 'V']);
        if looks_like_version(stripped) {
            if extracted_version.is_none() {
                extracted_version = Some(stripped.to_string());
            }
            tokens.pop();
            // Also strip preceding "version" or "ver"
            if let Some(&prev) = tokens.last()
                && matches!(prev.to_ascii_lowercase().as_str(), "version" | "ver" | "v")
            {
                tokens.pop();
            }
            continue;
        }
        break;
    }

    let base = tokens.join(" ").trim().to_ascii_lowercase();
    (base, extracted_version)
}

fn strip_parenthetical_arch_and_version(input: &str, version_out: &mut Option<String>) -> String {
    let mut result = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(open) = rest.find('(') {
        result.push_str(&rest[..open]);
        if let Some(close) = rest[open..].find(')') {
            let inside = rest[open + 1..open + close].trim();
            let lower = inside.to_ascii_lowercase();
            let is_arch = matches!(
                lower.as_str(),
                "x64"
                    | "x86"
                    | "arm64"
                    | "64-bit"
                    | "32-bit"
                    | "x86_64"
                    | "user"
                    | "machine"
                    | "system"
            );
            if !is_arch && looks_like_version(inside.trim_start_matches(['v', 'V'])) {
                if version_out.is_none() {
                    *version_out = Some(inside.trim_start_matches(['v', 'V']).to_string());
                }
            } else if !is_arch && !lower.contains("bit") && !lower.contains("en-us") {
                // Keep meaningful parentheticals like "(R)" only if needed, otherwise drop
            }
            rest = &rest[open + close + 1..];
        } else {
            result.push_str(&rest[open..]);
            rest = "";
        }
    }
    result.push_str(rest);
    result
}

fn looks_like_version(token: &str) -> bool {
    if token.is_empty() {
        return false;
    }
    let first = token.chars().next().unwrap_or(' ');
    if !first.is_ascii_digit() {
        return false;
    }
    // Reject package IDs like "7zip.7zip" where the major segment contains letters
    if let Some((major, rest)) = token.split_once('.') {
        if major.is_empty() || !major.chars().all(|c| c.is_ascii_digit()) {
            return false;
        }
        return !rest.is_empty()
            && rest
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'));
    }
    token.chars().all(|c| c.is_ascii_digit())
}

/// Step 2: Exclusivity gate. Returns a short reason/OS tag ONLY for packages/apps that are
/// genuinely exclusive to a single/limited OS, hardware drivers skipped for safety, discontinued,
/// or the DistroMigrator self-entry.
pub fn exclusive_os_for(
    raw_name: &str,
    source_manager: &str,
    target: &SystemInfo,
) -> Option<&'static str> {
    let lower = raw_name.trim().to_ascii_lowercase();
    let (normalized, _) = normalize_display_name(raw_name);

    // Self-entry: DistroMigrator is already running on the target machine
    if lower == "distromigrator" || normalized == "distromigrator" {
        return Some("This app");
    }

    // Discontinued software with no active cross-OS repository package
    if lower.contains("picasa") || normalized.contains("picasa") {
        return Some("Discontinued");
    }

    // Hardware / GPU / OEM drivers skipped for safety on cross-OS migrations
    if target.os != "Windows" {
        let driver_patterns = [
            "driversetuputility",
            "intel(r) rapid storage technology",
            "intel rapid storage technology",
            "intel(r) management engine",
            "intel(r) graphics",
            "intel(r) wireless",
            "intel(r) bluetooth",
            "realtek high definition audio",
            "realtek audio",
            "realtek ethernet",
            "realtek pcie",
            "nvidia graphics driver",
            "nvidia hd audio",
            "nvidia frameview",
            "amd chipset",
        ];
        if driver_patterns
            .iter()
            .any(|p| lower.contains(p) || normalized.contains(p))
        {
            return Some("Driver");
        }
    }

    // Windows-exclusive runtimes and proprietary Windows-only software
    if target.os != "Windows" {
        let windows_only_exact_or_prefix = [
            "nvidia physx",
            "nvidia.physx",
            "nvidia geforce experience",
            "amd software",
            "microsoft visual c++",
            "microsoft edge webview2",
            "microsoft .net windows desktop runtime",
            "microsoft windows desktop runtime",
            "microsoft update health tools",
            "microsoft onedrive",
            "microsoft.onedrive",
            "microsoft office",
            "microsoft 365",
            "microsoft.365copilot",
            "microsoft.outlook",
            "microsoft.appinstaller",
            "microsoft.ui.xaml",
            "microsoft.vclibs",
            "microsoft.windowsappruntime",
            "microsoft.dotnet.native",
            "microsoft.windowspchealthcheck",
            "mozilla maintenance service",
            "update for windows",
            "windows software development kit",
            "windows driver kit",
            "windows pc health check",
            "directx",
            "adobe acrobat",
            "adobe pagemaker",
            "adobe reader",
            "adobe photoshop",
            "adobe illustrator",
            "adobe premiere",
            "adobe after effects",
            "adobe creative cloud",
            "ccleaner",
            "piriform.ccleaner",
            "formatfactory",
            "format factory",
            "gom player",
            "gomlab.gomplayer",
            "mavis beacon",
            "keymagic",
            "keyman desktop",
            "internet download manager",
            "nero ",
            "nero 9",
            "smadav",
            "usb disk security",
            "whizzo dictionary",
            "rufus",
            "hwinfo",
            "cpu-z",
            "gpu-z",
            "msi afterburner",
            "autohotkey",
            "powertoys",
            "microsoft.powertoys",
            "microsoft.vc++",
            "microsoft.vcredist",
            "microsoft.directx",
            "microsoft.edgewebview2runtime",
            "adobe.acrobat",
        ];
        for pattern in windows_only_exact_or_prefix {
            if lower.contains(pattern) || normalized.contains(pattern) {
                return Some("Windows");
            }
        }
        // Generic OEM driver/utility heuristics for windows-inventory
        if source_manager == "windows-inventory" {
            let driver_markers = [
                " driver",
                "drivers",
                "chipset",
                "bios update",
                "firmware update",
            ];
            if driver_markers.iter().any(|marker| lower.contains(marker)) {
                return Some("Driver");
            }
            if lower.contains("redistributable") || lower.contains("webview2") {
                return Some("Windows");
            }
        }
    }

    // macOS-exclusive software
    if target.os != "macOS" {
        let macos_only = [
            "xcode",
            "final cut pro",
            "logic pro",
            "keynote",
            "garageband",
        ];
        if macos_only
            .iter()
            .any(|pattern| normalized == *pattern || lower.starts_with(pattern))
        {
            return Some("macOS");
        }
    }

    // Linux-kernel/distro-exclusive packages on Windows
    if target.os == "Windows" {
        let linux_only = [
            "linux-headers",
            "linux-image",
            "linux-firmware",
            "systemd",
            "dbus",
            "glibc",
            "initramfs",
            "grub",
            "xorg",
            "wayland",
            "hyprland",
            "sway",
            "i3",
            "ufw",
            "iptables",
            "nftables",
            "networkmanager",
            "bluez",
            "pipewire",
            "pulseaudio",
            "alsa-utils",
        ];
        if linux_only
            .iter()
            .any(|pattern| lower == *pattern || lower.starts_with(&format!("{pattern}-")))
        {
            return Some("Linux");
        }
    }

    None
}

/// Cross-OS canonical package entry.
struct CanonicalApp {
    /// Aliases matched case-insensitively against raw name, normalized name, or WinGet/Choco ID.
    aliases: &'static [&'static str],
    debian: Option<&'static str>,
    arch: Option<&'static str>,
    fedora: Option<&'static str>,
    suse: Option<&'static str>,
    alpine: Option<&'static str>,
    void: Option<&'static str>,
    flatpak: Option<&'static str>,
    snap: Option<&'static str>,
    winget: Option<&'static str>,
    brew: Option<&'static str>,
}

const CANONICAL_APPS: &[CanonicalApp] = &[
    // Rust / Cargo conversion (explicitly requested: cargo => rust)
    CanonicalApp {
        aliases: &[
            "cargo",
            "rust",
            "rustc",
            "rustup",
            "rustlang.rustup",
            "rustlang.rust.msvc",
            "rustlang.rust.gnu",
        ],
        debian: Some("cargo"),
        arch: Some("rust"),
        fedora: Some("rust"),
        suse: Some("rust"),
        alpine: Some("rust"),
        void: Some("rust"),
        flatpak: None,
        snap: None,
        winget: Some("Rustlang.Rustup"),
        brew: Some("rust"),
    },
    CanonicalApp {
        aliases: &["git", "git.git", "git for windows"],
        debian: Some("git"),
        arch: Some("git"),
        fedora: Some("git"),
        suse: Some("git"),
        alpine: Some("git"),
        void: Some("git"),
        flatpak: None,
        snap: None,
        winget: Some("Git.Git"),
        brew: Some("git"),
    },
    CanonicalApp {
        aliases: &["7-zip", "7zip", "7zip.7zip", "p7zip", "p7zip-full"],
        debian: Some("p7zip-full"),
        arch: Some("7zip"),
        fedora: Some("p7zip"),
        suse: Some("7zip"),
        alpine: Some("7zip"),
        void: Some("7zip"),
        flatpak: None,
        snap: None,
        winget: Some("7zip.7zip"),
        brew: Some("sevenzip"),
    },
    CanonicalApp {
        aliases: &[
            "google chrome",
            "google.chrome",
            "google.chrome.exe",
            "google-chrome",
            "google-chrome-stable",
            "com.google.chrome",
        ],
        debian: Some("chromium"),
        arch: Some("chromium"),
        fedora: Some("chromium"),
        suse: Some("chromium"),
        alpine: Some("chromium"),
        void: Some("chromium"),
        flatpak: Some("com.google.Chrome"),
        snap: Some("chromium"),
        winget: Some("Google.Chrome"),
        brew: Some("google-chrome"),
    },
    CanonicalApp {
        aliases: &[
            "microsoft edge",
            "microsoft.edge",
            "microsoft-edge",
            "microsoft-edge-stable",
            "com.microsoft.edge",
        ],
        debian: None,
        arch: None,
        fedora: None,
        suse: None,
        alpine: None,
        void: None,
        flatpak: Some("com.microsoft.Edge"),
        snap: None,
        winget: Some("Microsoft.Edge"),
        brew: Some("microsoft-edge"),
    },
    CanonicalApp {
        aliases: &[
            "firefox",
            "mozilla firefox",
            "mozilla.firefox",
            "org.mozilla.firefox",
        ],
        debian: Some("firefox"),
        arch: Some("firefox"),
        fedora: Some("firefox"),
        suse: Some("MozillaFirefox"),
        alpine: Some("firefox"),
        void: Some("firefox"),
        flatpak: Some("org.mozilla.firefox"),
        snap: Some("firefox"),
        winget: Some("Mozilla.Firefox"),
        brew: Some("firefox"),
    },
    CanonicalApp {
        aliases: &["brave", "brave browser", "brave.brave", "com.brave.browser"],
        debian: None,
        arch: None,
        fedora: None,
        suse: None,
        alpine: None,
        void: None,
        flatpak: Some("com.brave.Browser"),
        snap: Some("brave"),
        winget: Some("Brave.Brave"),
        brew: Some("brave-browser"),
    },
    CanonicalApp {
        aliases: &[
            "arduino",
            "arduino ide",
            "arduinosa.ide.stable",
            "arduino.ide",
            "cc.arduino.ide2",
        ],
        debian: Some("arduino"),
        arch: Some("arduino-avr-core"),
        fedora: Some("arduino"),
        suse: Some("arduino"),
        alpine: None,
        void: None,
        flatpak: Some("cc.arduino.IDE2"),
        snap: Some("arduino"),
        winget: Some("ArduinoSA.IDE.stable"),
        brew: Some("arduino-ide"),
    },
    CanonicalApp {
        aliases: &[
            "visual studio code",
            "vscode",
            "code",
            "microsoft visual studio code",
            "microsoft.visualstudiocode",
            "com.visualstudio.code",
        ],
        debian: Some("code"),
        arch: Some("code"),
        fedora: Some("code"),
        suse: Some("code"),
        alpine: None,
        void: Some("vscode"),
        flatpak: Some("com.visualstudio.code"),
        snap: Some("code"),
        winget: Some("Microsoft.VisualStudioCode"),
        brew: Some("visual-studio-code"),
    },
    CanonicalApp {
        aliases: &[
            "vlc",
            "vlc media player",
            "vlc.vlc",
            "videolan.vlc",
            "org.videolan.vlc",
        ],
        debian: Some("vlc"),
        arch: Some("vlc"),
        fedora: Some("vlc"),
        suse: Some("vlc"),
        alpine: Some("vlc"),
        void: Some("vlc"),
        flatpak: Some("org.videolan.VLC"),
        snap: Some("vlc"),
        winget: Some("VideoLAN.VLC"),
        brew: Some("vlc"),
    },
    CanonicalApp {
        aliases: &["obsidian", "obsidian.obsidian", "md.obsidian.obsidian"],
        debian: None,
        arch: Some("obsidian"),
        fedora: None,
        suse: None,
        alpine: None,
        void: None,
        flatpak: Some("md.obsidian.Obsidian"),
        snap: Some("obsidian"),
        winget: Some("Obsidian.Obsidian"),
        brew: Some("obsidian"),
    },
    CanonicalApp {
        aliases: &["discord", "discord.discord", "com.discordapp.discord"],
        debian: None,
        arch: Some("discord"),
        fedora: None,
        suse: None,
        alpine: None,
        void: None,
        flatpak: Some("com.discordapp.Discord"),
        snap: Some("discord"),
        winget: Some("Discord.Discord"),
        brew: Some("discord"),
    },
    CanonicalApp {
        aliases: &[
            "spotify",
            "spotify.client",
            "spotify.spotify",
            "com.spotify.client",
        ],
        debian: None,
        arch: None,
        fedora: None,
        suse: None,
        alpine: None,
        void: None,
        flatpak: Some("com.spotify.Client"),
        snap: Some("spotify"),
        winget: Some("Spotify.Spotify"),
        brew: Some("spotify"),
    },
    CanonicalApp {
        aliases: &[
            "github desktop",
            "github.desktop",
            "github-desktop",
            "io.github.shiftey.desktop",
        ],
        debian: None,
        arch: None,
        fedora: None,
        suse: None,
        alpine: None,
        void: None,
        flatpak: Some("io.github.shiftey.Desktop"),
        snap: None,
        winget: Some("GitHub.GitHubDesktop"),
        brew: Some("github"),
    },
    CanonicalApp {
        aliases: &[
            "python",
            "python3",
            "python 3",
            "python.python",
            "python.python.3",
            "python.python.3.11",
            "python.python.3.12",
            "python.python.3.13",
            "python.python.3.14",
        ],
        debian: Some("python3"),
        arch: Some("python"),
        fedora: Some("python3"),
        suse: Some("python3"),
        alpine: Some("python3"),
        void: Some("python3"),
        flatpak: None,
        snap: None,
        winget: Some("Python.Python.3.13"),
        brew: Some("python"),
    },
    CanonicalApp {
        aliases: &["python3-pip", "python-pip", "pip"],
        debian: Some("python3-pip"),
        arch: Some("python-pip"),
        fedora: Some("python3-pip"),
        suse: Some("python3-pip"),
        alpine: Some("py3-pip"),
        void: Some("python3-pip"),
        flatpak: None,
        snap: None,
        winget: Some("Python.Python.3.13"),
        brew: Some("python"),
    },
    CanonicalApp {
        aliases: &[
            "node.js",
            "nodejs",
            "node",
            "openjs.nodejs",
            "openjs.nodejs.lts",
        ],
        debian: Some("nodejs"),
        arch: Some("nodejs"),
        fedora: Some("nodejs"),
        suse: Some("nodejs"),
        alpine: Some("nodejs"),
        void: Some("nodejs"),
        flatpak: None,
        snap: Some("node"),
        winget: Some("OpenJS.NodeJS.LTS"),
        brew: Some("node"),
    },
    CanonicalApp {
        aliases: &[
            "docker",
            "docker.io",
            "docker desktop",
            "docker.dockerdesktop",
        ],
        debian: Some("docker.io"),
        arch: Some("docker"),
        fedora: Some("docker"),
        suse: Some("docker"),
        alpine: Some("docker"),
        void: Some("docker"),
        flatpak: None,
        snap: Some("docker"),
        winget: Some("Docker.DockerDesktop"),
        brew: Some("docker"),
    },
    CanonicalApp {
        aliases: &["gimp", "gimp.gimp", "org.gimp.gimp"],
        debian: Some("gimp"),
        arch: Some("gimp"),
        fedora: Some("gimp"),
        suse: Some("gimp"),
        alpine: Some("gimp"),
        void: Some("gimp"),
        flatpak: Some("org.gimp.GIMP"),
        snap: Some("gimp"),
        winget: Some("GIMP.GIMP"),
        brew: Some("gimp"),
    },
    CanonicalApp {
        aliases: &[
            "blender",
            "blenderfoundation.blender",
            "org.blender.blender",
        ],
        debian: Some("blender"),
        arch: Some("blender"),
        fedora: Some("blender"),
        suse: Some("blender"),
        alpine: Some("blender"),
        void: Some("blender"),
        flatpak: Some("org.blender.Blender"),
        snap: Some("blender"),
        winget: Some("BlenderFoundation.Blender"),
        brew: Some("blender"),
    },
    CanonicalApp {
        aliases: &[
            "obs studio",
            "obs-studio",
            "obsproject.obsstudio",
            "com.obsproject.studio",
        ],
        debian: Some("obs-studio"),
        arch: Some("obs-studio"),
        fedora: Some("obs-studio"),
        suse: Some("obs-studio"),
        alpine: None,
        void: Some("obs"),
        flatpak: Some("com.obsproject.Studio"),
        snap: Some("obs-studio"),
        winget: Some("OBSProject.OBSStudio"),
        brew: Some("obs"),
    },
    CanonicalApp {
        aliases: &[
            "libreoffice",
            "the document foundation libreoffice",
            "thedocumentfoundation.libreoffice",
            "org.libreoffice.libreoffice",
        ],
        debian: Some("libreoffice"),
        arch: Some("libreoffice-fresh"),
        fedora: Some("libreoffice"),
        suse: Some("libreoffice"),
        alpine: Some("libreoffice"),
        void: Some("libreoffice"),
        flatpak: Some("org.libreoffice.LibreOffice"),
        snap: Some("libreoffice"),
        winget: Some("TheDocumentFoundation.LibreOffice"),
        brew: Some("libreoffice"),
    },
    CanonicalApp {
        aliases: &[
            "telegram",
            "telegram desktop",
            "telegram-desktop",
            "telegram.telegramdesktop",
            "org.telegram.desktop",
        ],
        debian: Some("telegram-desktop"),
        arch: Some("telegram-desktop"),
        fedora: Some("telegram-desktop"),
        suse: Some("telegram-desktop"),
        alpine: Some("telegram-desktop"),
        void: Some("telegram-desktop"),
        flatpak: Some("org.telegram.desktop"),
        snap: Some("telegram-desktop"),
        winget: Some("Telegram.TelegramDesktop"),
        brew: Some("telegram"),
    },
    CanonicalApp {
        aliases: &["inkscape", "inkscape.inkscape", "org.inkscape.inkscape"],
        debian: Some("inkscape"),
        arch: Some("inkscape"),
        fedora: Some("inkscape"),
        suse: Some("inkscape"),
        alpine: Some("inkscape"),
        void: Some("inkscape"),
        flatpak: Some("org.inkscape.Inkscape"),
        snap: Some("inkscape"),
        winget: Some("Inkscape.Inkscape"),
        brew: Some("inkscape"),
    },
    CanonicalApp {
        aliases: &["audacity", "audacity.audacity", "org.audacityteam.audacity"],
        debian: Some("audacity"),
        arch: Some("audacity"),
        fedora: Some("audacity"),
        suse: Some("audacity"),
        alpine: Some("audacity"),
        void: Some("audacity"),
        flatpak: Some("org.audacityteam.Audacity"),
        snap: Some("audacity"),
        winget: Some("Audacity.Audacity"),
        brew: Some("audacity"),
    },
    CanonicalApp {
        aliases: &["steam", "valve.steam", "com.valvesoftware.steam"],
        debian: Some("steam"),
        arch: Some("steam"),
        fedora: Some("steam"),
        suse: Some("steam"),
        alpine: None,
        void: Some("steam"),
        flatpak: Some("com.valvesoftware.Steam"),
        snap: Some("steam"),
        winget: Some("Valve.Steam"),
        brew: Some("steam"),
    },
    CanonicalApp {
        aliases: &[
            "filezilla",
            "filezilla client",
            "timkosse.filezilla.client",
            "org.filezillaproject.filezilla",
        ],
        debian: Some("filezilla"),
        arch: Some("filezilla"),
        fedora: Some("filezilla"),
        suse: Some("filezilla"),
        alpine: Some("filezilla"),
        void: Some("filezilla"),
        flatpak: Some("org.filezillaproject.Filezilla"),
        snap: None,
        winget: Some("TimKosse.FileZilla.Client"),
        brew: Some("filezilla"),
    },
    CanonicalApp {
        aliases: &[
            "qbittorrent",
            "qbittorrent.qbittorrent",
            "org.qbittorrent.qbittorrent",
        ],
        debian: Some("qbittorrent"),
        arch: Some("qbittorrent"),
        fedora: Some("qbittorrent"),
        suse: Some("qbittorrent"),
        alpine: Some("qbittorrent"),
        void: Some("qbittorrent"),
        flatpak: Some("org.qbittorrent.qBittorrent"),
        snap: None,
        winget: Some("qBittorrent.qBittorrent"),
        brew: Some("qbittorrent"),
    },
    CanonicalApp {
        aliases: &[
            "thunderbird",
            "mozilla thunderbird",
            "mozilla.thunderbird",
            "org.mozilla.thunderbird",
        ],
        debian: Some("thunderbird"),
        arch: Some("thunderbird"),
        fedora: Some("thunderbird"),
        suse: Some("MozillaThunderbird"),
        alpine: Some("thunderbird"),
        void: Some("thunderbird"),
        flatpak: Some("org.mozilla.Thunderbird"),
        snap: Some("thunderbird"),
        winget: Some("Mozilla.Thunderbird"),
        brew: Some("thunderbird"),
    },
    CanonicalApp {
        aliases: &[
            "keepassxc",
            "keepassxcteam.keepassxc",
            "org.keepassxc.keepassxc",
        ],
        debian: Some("keepassxc"),
        arch: Some("keepassxc"),
        fedora: Some("keepassxc"),
        suse: Some("keepassxc"),
        alpine: Some("keepassxc"),
        void: Some("keepassxc"),
        flatpak: Some("org.keepassxc.KeePassXC"),
        snap: Some("keepassxc"),
        winget: Some("KeePassXCTeam.KeePassXC"),
        brew: Some("keepassxc"),
    },
    CanonicalApp {
        aliases: &["bitwarden", "bitwarden.bitwarden", "com.bitwarden.desktop"],
        debian: None,
        arch: Some("bitwarden"),
        fedora: None,
        suse: None,
        alpine: None,
        void: None,
        flatpak: Some("com.bitwarden.desktop"),
        snap: Some("bitwarden"),
        winget: Some("Bitwarden.Bitwarden"),
        brew: Some("bitwarden"),
    },
    CanonicalApp {
        aliases: &["postman", "postman.postman", "com.getpostman.postman"],
        debian: None,
        arch: None,
        fedora: None,
        suse: None,
        alpine: None,
        void: None,
        flatpak: Some("com.getpostman.Postman"),
        snap: Some("postman"),
        winget: Some("Postman.Postman"),
        brew: Some("postman"),
    },
    CanonicalApp {
        aliases: &["wireshark", "wiresharkfoundation.wireshark"],
        debian: Some("wireshark"),
        arch: Some("wireshark-qt"),
        fedora: Some("wireshark"),
        suse: Some("wireshark"),
        alpine: Some("wireshark"),
        void: Some("wireshark"),
        flatpak: None,
        snap: None,
        winget: Some("WiresharkFoundation.Wireshark"),
        brew: Some("wireshark"),
    },
    CanonicalApp {
        aliases: &["ffmpeg", "gyan.ffmpeg"],
        debian: Some("ffmpeg"),
        arch: Some("ffmpeg"),
        fedora: Some("ffmpeg"),
        suse: Some("ffmpeg"),
        alpine: Some("ffmpeg"),
        void: Some("ffmpeg"),
        flatpak: None,
        snap: Some("ffmpeg"),
        winget: Some("Gyan.FFmpeg"),
        brew: Some("ffmpeg"),
    },
    CanonicalApp {
        aliases: &["neovim", "nvim", "neovim.neovim"],
        debian: Some("neovim"),
        arch: Some("neovim"),
        fedora: Some("neovim"),
        suse: Some("neovim"),
        alpine: Some("neovim"),
        void: Some("neovim"),
        flatpak: None,
        snap: Some("nvim"),
        winget: Some("Neovim.Neovim"),
        brew: Some("neovim"),
    },
    CanonicalApp {
        aliases: &["vim", "vim.vim"],
        debian: Some("vim"),
        arch: Some("vim"),
        fedora: Some("vim"),
        suse: Some("vim"),
        alpine: Some("vim"),
        void: Some("vim"),
        flatpak: None,
        snap: None,
        winget: Some("vim.vim"),
        brew: Some("vim"),
    },
    CanonicalApp {
        aliases: &[
            "ripgrep",
            "burnt-sushi.ripgrep",
            "burntsushi.ripgrep.msvc",
            "burntsushi.ripgrep.gnu",
        ],
        debian: Some("ripgrep"),
        arch: Some("ripgrep"),
        fedora: Some("ripgrep"),
        suse: Some("ripgrep"),
        alpine: Some("ripgrep"),
        void: Some("ripgrep"),
        flatpak: None,
        snap: None,
        winget: Some("BurntSushi.ripgrep.MSVC"),
        brew: Some("ripgrep"),
    },
    CanonicalApp {
        aliases: &["fd", "fd-find", "sharkdp.fd"],
        debian: Some("fd-find"),
        arch: Some("fd"),
        fedora: Some("fd-find"),
        suse: Some("fd"),
        alpine: Some("fd"),
        void: Some("fd"),
        flatpak: None,
        snap: None,
        winget: Some("sharkdp.fd"),
        brew: Some("fd"),
    },
    CanonicalApp {
        aliases: &["cmake", "kitware.cmake"],
        debian: Some("cmake"),
        arch: Some("cmake"),
        fedora: Some("cmake"),
        suse: Some("cmake"),
        alpine: Some("cmake"),
        void: Some("cmake"),
        flatpak: None,
        snap: Some("cmake"),
        winget: Some("Kitware.CMake"),
        brew: Some("cmake"),
    },
    CanonicalApp {
        aliases: &["go", "golang", "go programming language", "golang.go"],
        debian: Some("golang"),
        arch: Some("go"),
        fedora: Some("golang"),
        suse: Some("go"),
        alpine: Some("go"),
        void: Some("go"),
        flatpak: None,
        snap: Some("go"),
        winget: Some("GoLang.Go"),
        brew: Some("go"),
    },
    CanonicalApp {
        aliases: &["notepad++", "notepad++.notepad++", "notepadqq"],
        debian: Some("notepadqq"),
        arch: Some("notepadqq"),
        fedora: Some("notepadqq"),
        suse: Some("notepadqq"),
        alpine: None,
        void: None,
        flatpak: Some("com.notepadqq.Notepadqq"),
        snap: Some("notepad-plus-plus"),
        winget: Some("Notepad++.Notepad++"),
        brew: None,
    },
    CanonicalApp {
        aliases: &["putty", "putty.putty"],
        debian: Some("putty"),
        arch: Some("putty"),
        fedora: Some("putty"),
        suse: Some("putty"),
        alpine: None,
        void: Some("putty"),
        flatpak: None,
        snap: None,
        winget: Some("PuTTY.PuTTY"),
        brew: Some("putty"),
    },
    CanonicalApp {
        aliases: &["calibre", "calibre.calibre", "com.calibre_ebook.calibre"],
        debian: Some("calibre"),
        arch: Some("calibre"),
        fedora: Some("calibre"),
        suse: Some("calibre"),
        alpine: None,
        void: Some("calibre"),
        flatpak: Some("com.calibre_ebook.calibre"),
        snap: None,
        winget: Some("calibre.calibre"),
        brew: Some("calibre"),
    },
    CanonicalApp {
        aliases: &["anki", "anki.anki", "net.ankiweb.anki"],
        debian: Some("anki"),
        arch: None,
        fedora: Some("anki"),
        suse: None,
        alpine: None,
        void: None,
        flatpak: Some("net.ankiweb.Anki"),
        snap: None,
        winget: Some("Anki.Anki"),
        brew: Some("anki"),
    },
    CanonicalApp {
        aliases: &["krita", "kde.krita", "org.kde.krita"],
        debian: Some("krita"),
        arch: Some("krita"),
        fedora: Some("krita"),
        suse: Some("krita"),
        alpine: None,
        void: Some("krita"),
        flatpak: Some("org.kde.krita"),
        snap: Some("krita"),
        winget: Some("KDE.Krita"),
        brew: Some("krita"),
    },
    CanonicalApp {
        aliases: &["kdenlive", "kde.kdenlive", "org.kde.kdenlive"],
        debian: Some("kdenlive"),
        arch: Some("kdenlive"),
        fedora: Some("kdenlive"),
        suse: Some("kdenlive"),
        alpine: None,
        void: Some("kdenlive"),
        flatpak: Some("org.kde.kdenlive"),
        snap: Some("kdenlive"),
        winget: Some("KDE.Kdenlive"),
        brew: Some("kdenlive"),
    },
    CanonicalApp {
        aliases: &["handbrake", "handbrake.handbrake", "fr.handbrake.ghb"],
        debian: Some("handbrake"),
        arch: Some("handbrake"),
        fedora: Some("HandBrake"),
        suse: Some("handbrake"),
        alpine: None,
        void: Some("HandBrake"),
        flatpak: Some("fr.handbrake.ghb"),
        snap: None,
        winget: Some("HandBrake.HandBrake"),
        brew: Some("handbrake"),
    },
    CanonicalApp {
        aliases: &["virtualbox", "oracle vm virtualbox", "oracle.virtualbox"],
        debian: Some("virtualbox"),
        arch: Some("virtualbox"),
        fedora: Some("VirtualBox"),
        suse: Some("virtualbox"),
        alpine: None,
        void: Some("virtualbox-ose"),
        flatpak: None,
        snap: None,
        winget: Some("Oracle.VirtualBox"),
        brew: Some("virtualbox"),
    },
    CanonicalApp {
        aliases: &["slack", "slacktechnologies.slack", "com.slack.slack"],
        debian: None,
        arch: None,
        fedora: None,
        suse: None,
        alpine: None,
        void: None,
        flatpak: Some("com.slack.Slack"),
        snap: Some("slack"),
        winget: Some("SlackTechnologies.Slack"),
        brew: Some("slack"),
    },
    CanonicalApp {
        aliases: &["zoom", "zoom workplace", "zoom.zoom", "us.zoom.zoom"],
        debian: None,
        arch: None,
        fedora: None,
        suse: None,
        alpine: None,
        void: None,
        flatpak: Some("us.zoom.Zoom"),
        snap: Some("zoom-client"),
        winget: Some("Zoom.Zoom"),
        brew: Some("zoom"),
    },
    CanonicalApp {
        aliases: &["tailscale", "tailscale.tailscale"],
        debian: Some("tailscale"),
        arch: Some("tailscale"),
        fedora: Some("tailscale"),
        suse: Some("tailscale"),
        alpine: Some("tailscale"),
        void: Some("tailscale"),
        flatpak: None,
        snap: None,
        winget: Some("tailscale.tailscale"),
        brew: Some("tailscale"),
    },
    CanonicalApp {
        aliases: &["curl", "curl.curl"],
        debian: Some("curl"),
        arch: Some("curl"),
        fedora: Some("curl"),
        suse: Some("curl"),
        alpine: Some("curl"),
        void: Some("curl"),
        flatpak: None,
        snap: None,
        winget: Some("cURL.cURL"),
        brew: Some("curl"),
    },
    CanonicalApp {
        aliases: &["wget", "gnu.wget", "jernej.wget"],
        debian: Some("wget"),
        arch: Some("wget"),
        fedora: Some("wget"),
        suse: Some("wget"),
        alpine: Some("wget"),
        void: Some("wget"),
        flatpak: None,
        snap: None,
        winget: Some("JernejSimoncic.Wget"),
        brew: Some("wget"),
    },
    CanonicalApp {
        aliases: &["gh", "github cli", "github.cli"],
        debian: Some("gh"),
        arch: Some("github-cli"),
        fedora: Some("gh"),
        suse: Some("gh"),
        alpine: Some("github-cli"),
        void: Some("github-cli"),
        flatpak: None,
        snap: None,
        winget: Some("GitHub.cli"),
        brew: Some("gh"),
    },
    CanonicalApp {
        aliases: &["alacritty", "alacritty.alacritty"],
        debian: Some("alacritty"),
        arch: Some("alacritty"),
        fedora: Some("alacritty"),
        suse: Some("alacritty"),
        alpine: Some("alacritty"),
        void: Some("alacritty"),
        flatpak: None,
        snap: Some("alacritty"),
        winget: Some("Alacritty.Alacritty"),
        brew: Some("alacritty"),
    },
    CanonicalApp {
        aliases: &["jq", "jqlang.jq"],
        debian: Some("jq"),
        arch: Some("jq"),
        fedora: Some("jq"),
        suse: Some("jq"),
        alpine: Some("jq"),
        void: Some("jq"),
        flatpak: None,
        snap: Some("jq"),
        winget: Some("jqlang.jq"),
        brew: Some("jq"),
    },
    CanonicalApp {
        aliases: &["fzf", "junegunn.fzf"],
        debian: Some("fzf"),
        arch: Some("fzf"),
        fedora: Some("fzf"),
        suse: Some("fzf"),
        alpine: Some("fzf"),
        void: Some("fzf"),
        flatpak: None,
        snap: None,
        winget: Some("junegunn.fzf"),
        brew: Some("fzf"),
    },
    CanonicalApp {
        aliases: &["bat", "sharkdp.bat"],
        debian: Some("bat"),
        arch: Some("bat"),
        fedora: Some("bat"),
        suse: Some("bat"),
        alpine: Some("bat"),
        void: Some("bat"),
        flatpak: None,
        snap: None,
        winget: Some("sharkdp.bat"),
        brew: Some("bat"),
    },
    CanonicalApp {
        aliases: &["mpv", "shinchiro.mpv", "io.mpv.mpv"],
        debian: Some("mpv"),
        arch: Some("mpv"),
        fedora: Some("mpv"),
        suse: Some("mpv"),
        alpine: Some("mpv"),
        void: Some("mpv"),
        flatpak: Some("io.mpv.Mpv"),
        snap: None,
        winget: Some("shinchiro.mpv"),
        brew: Some("mpv"),
    },
    CanonicalApp {
        aliases: &["sqlite3", "sqlite", "sqlite.sqlite"],
        debian: Some("sqlite3"),
        arch: Some("sqlite"),
        fedora: Some("sqlite"),
        suse: Some("sqlite3"),
        alpine: Some("sqlite"),
        void: Some("sqlite"),
        flatpak: None,
        snap: None,
        winget: Some("SQLite.SQLite"),
        brew: Some("sqlite"),
    },
    CanonicalApp {
        aliases: &["postgresql", "postgres", "postgresql.postgresql"],
        debian: Some("postgresql"),
        arch: Some("postgresql"),
        fedora: Some("postgresql"),
        suse: Some("postgresql"),
        alpine: Some("postgresql"),
        void: Some("postgresql"),
        flatpak: None,
        snap: None,
        winget: Some("PostgreSQL.PostgreSQL"),
        brew: Some("postgresql"),
    },
    CanonicalApp {
        aliases: &[
            "zotero",
            "digital scholar zotero",
            "digitalscholar.zotero",
            "org.zotero.zotero",
        ],
        debian: None,
        arch: None,
        fedora: None,
        suse: None,
        alpine: None,
        void: None,
        flatpak: Some("org.zotero.Zotero"),
        snap: Some("zotero-snap"),
        winget: Some("DigitalScholar.Zotero"),
        brew: Some("zotero"),
    },
    CanonicalApp {
        aliases: &[
            "signal",
            "signal desktop",
            "openwhispersystems.signal",
            "org.signal.signal",
        ],
        debian: None,
        arch: Some("signal-desktop"),
        fedora: None,
        suse: None,
        alpine: None,
        void: None,
        flatpak: Some("org.signal.Signal"),
        snap: Some("signal-desktop"),
        winget: Some("OpenWhisperSystems.Signal"),
        brew: Some("signal"),
    },
    CanonicalApp {
        aliases: &["rustdesk", "rustdesk.rustdesk", "com.rustdesk.rustdesk"],
        debian: None,
        arch: None,
        fedora: None,
        suse: None,
        alpine: None,
        void: None,
        flatpak: Some("com.rustdesk.RustDesk"),
        snap: None,
        winget: Some("RustDesk.RustDesk"),
        brew: Some("rustdesk"),
    },
    CanonicalApp {
        aliases: &["winrar", "rarlab.winrar", "unrar"],
        debian: Some("unrar"),
        arch: Some("unrar"),
        fedora: Some("unrar"),
        suse: Some("unrar"),
        alpine: Some("unrar"),
        void: Some("unrar"),
        flatpak: None,
        snap: None,
        winget: Some("RARLab.WinRAR"),
        brew: Some("unrar"),
    },
    CanonicalApp {
        aliases: &["windows terminal", "microsoft.windowsterminal"],
        debian: Some("alacritty"),
        arch: Some("alacritty"),
        fedora: Some("alacritty"),
        suse: Some("alacritty"),
        alpine: Some("alacritty"),
        void: Some("alacritty"),
        flatpak: None,
        snap: Some("alacritty"),
        winget: Some("Microsoft.WindowsTerminal"),
        brew: Some("alacritty"),
    },
    CanonicalApp {
        aliases: &["viber", "rakuten.viber", "com.viber.viber"],
        debian: None,
        arch: None,
        fedora: None,
        suse: None,
        alpine: None,
        void: None,
        flatpak: Some("com.viber.Viber"),
        snap: None,
        winget: Some("Rakuten.Viber"),
        brew: Some("viber"),
    },
    CanonicalApp {
        aliases: &[
            "microsoft teams",
            "microsoft.teams",
            "microsoft.teams.free",
            "teams-for-linux",
        ],
        debian: None,
        arch: None,
        fedora: None,
        suse: None,
        alpine: None,
        void: None,
        flatpak: Some("com.github.IsmaelMartinez.teams_for_linux"),
        snap: Some("teams-for-linux"),
        winget: Some("Microsoft.Teams.Free"),
        brew: Some("microsoft-teams"),
    },
];

fn aur_package_for(app: &CanonicalApp) -> Option<&'static str> {
    let primary = app.aliases.first().copied().unwrap_or("");
    match primary {
        "google chrome" => Some("google-chrome"),
        "microsoft edge" => Some("microsoft-edge-stable-bin"),
        "arduino" => Some("arduino-ide-bin"),
        "viber" => Some("viber"),
        "microsoft teams" => Some("teams-for-linux"),
        "brave" => Some("brave-bin"),
        "spotify" => Some("spotify"),
        "github desktop" => Some("github-desktop-bin"),
        "postman" => Some("postman-bin"),
        "slack" => Some("slack-desktop"),
        "zoom" => Some("zoom"),
        "anki" => Some("anki-bin"),
        "zotero" => Some("zotero-bin"),
        "rustdesk" => Some("rustdesk-bin"),
        _ => None,
    }
}

fn find_canonical_app(raw: &str, normalized: &str) -> Option<&'static CanonicalApp> {
    let raw_lower = raw.trim().to_ascii_lowercase();
    let stripped_arch = raw_lower
        .strip_suffix(":amd64")
        .or_else(|| raw_lower.strip_suffix(":arm64"))
        .unwrap_or(&raw_lower);
    CANONICAL_APPS.iter().find(|entry| {
        entry
            .aliases
            .iter()
            .any(|alias| *alias == raw_lower || *alias == stripped_arch || *alias == normalized)
    })
}

fn aur_helper(target: &SystemInfo) -> Option<&'static str> {
    if available(target, "paru") {
        Some("paru")
    } else if available(target, "yay") {
        Some("yay")
    } else {
        None
    }
}

/// Returns `(target_manager, target_name, supported, optional_custom_note)`.
fn resolve_canonical_for_target(
    app: &CanonicalApp,
    target: &SystemInfo,
) -> Option<(String, String, bool, Option<String>)> {
    if target.os == "Windows" {
        if let Some(id) = app.winget
            && available(target, "winget")
        {
            return Some(("winget".into(), id.into(), true, None));
        }
        return None;
    }
    if target.os == "macOS" {
        if let Some(pkg) = app.brew
            && available(target, "brew")
        {
            return Some(("brew".into(), pkg.into(), true, None));
        }
        return None;
    }

    let family = target
        .distro
        .as_ref()
        .map(|distro| distro.family.as_str())
        .unwrap_or("linux");

    let primary = app.aliases.first().copied().unwrap_or("");
    let equivalent_note = match primary {
        "winrar" => Some("Mapped WinRAR to Linux extraction equivalent `unrar`.".to_string()),
        "windows terminal" => {
            Some("Mapped Windows Terminal to Linux terminal equivalent `alacritty`.".to_string())
        }
        _ => None,
    };

    // On Arch Linux, prefer yay/paru for AUR-packaged apps when an AUR helper is installed.
    if family == "arch"
        && let Some(aur_pkg) = aur_package_for(app)
        && let Some(helper) = aur_helper(target)
    {
        return Some((
            helper.into(),
            aur_pkg.into(),
            true,
            Some(format!("Mapped to AUR package `{aur_pkg}` via `{helper}`.")),
        ));
    }

    // Prefer native system package manager if available and mapped
    let native_pair: Option<(&str, Option<&str>)> = match family {
        "debian" => Some(("apt", app.debian)),
        "arch" => Some(("pacman", app.arch)),
        "fedora" => Some(("dnf", app.fedora)),
        "suse" => Some(("zypper", app.suse)),
        "alpine" => Some(("apk", app.alpine)),
        "void" => Some(("xbps", app.void)),
        _ => None,
    };

    if let Some((mgr, Some(pkg))) = native_pair
        && available(target, mgr)
    {
        return Some((mgr.into(), pkg.into(), true, equivalent_note));
    }

    // Fallback to Flatpak or Snap if installed on target
    if let Some(id) = app.flatpak
        && available(target, "flatpak")
    {
        return Some(("flatpak".into(), id.into(), true, equivalent_note));
    }
    if let Some(pkg) = app.snap
        && available(target, "snap")
    {
        return Some(("snap".into(), pkg.into(), true, equivalent_note));
    }
    if let Some(pkg) = app.brew
        && available(target, "brew")
    {
        return Some(("brew".into(), pkg.into(), true, equivalent_note));
    }

    // On Arch Linux without yay/paru and without pacman/flatpak fallback, surface in a dedicated AUR group
    if family == "arch"
        && let Some(aur_pkg) = aur_package_for(app)
    {
        return Some((
            "aur (requires yay/paru)".into(),
            aur_pkg.into(),
            false,
            Some(format!(
                "Available in AUR as `{aur_pkg}`. Install `yay` or `paru` to enable installation."
            )),
        ));
    }

    None
}

pub fn mark_installed(
    preview: &mut RestorePreview,
    packages: &[PackageRecord],
    scan_warnings: Vec<String>,
) {
    let reliable = scan_warnings.is_empty();
    preview.warnings.extend(scan_warnings);
    for item in &mut preview.items {
        if item.resolution_status == "self-app" {
            continue;
        }
        let manager = inventory_manager(if item.target_manager.is_empty() {
            &item.source_manager
        } else {
            &item.target_manager
        });
        let matched = packages.iter().find(|package| {
            inventory_manager(&package.manager) == manager
                && if matches!(manager, "winget" | "choco" | "windows-inventory") {
                    package.name.eq_ignore_ascii_case(&item.target_name)
                } else {
                    package.name == item.target_name
                }
        });
        let found = matched.is_some();
        item.installed_version = matched
            .map(|p| p.version.trim().to_string())
            .filter(|v| !v.is_empty());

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

fn dedup_identity_key(raw: &str, normalized: &str) -> String {
    if let Some(canonical) = find_canonical_app(raw, normalized) {
        return format!("canonical:{}", canonical.aliases[0]);
    }
    let lower = raw.trim().to_ascii_lowercase();
    // Known duplicate pairs between windows-inventory display names and winget IDs
    let known_pairs: &[(&str, &str)] = &[
        ("piriform.ccleaner", "ccleaner"),
        ("ccleaner", "ccleaner"),
        ("microsoft.onedrive", "onedrive"),
        ("microsoft onedrive", "onedrive"),
        ("google.picasa", "picasa"),
        ("picasa", "picasa"),
        ("gomlab.gomplayer", "gomplayer"),
        ("gom player", "gomplayer"),
        ("nvidia.physx", "nvidia-physx"),
        ("nvidia physx", "nvidia-physx"),
        ("microsoft.windowspchealthcheck", "windows-pc-health-check"),
        ("windows pc health check", "windows-pc-health-check"),
        ("microsoft.vcredist", "vc-redist"),
        ("microsoft visual c++", "vc-redist"),
        ("adobe.acrobat.reader", "adobe-reader"),
        ("adobe reader", "adobe-reader"),
    ];
    for (pattern, key) in known_pairs {
        if lower.contains(pattern) || normalized.contains(pattern) {
            return format!("known:{key}");
        }
    }
    if !normalized.is_empty() {
        format!("norm:{normalized}")
    } else {
        format!("raw:{lower}")
    }
}

fn deduplicate_document_packages(
    document: &BackupDocument,
) -> Vec<(String, PackageRecord, String)> {
    // Preserve insertion order while collapsing duplicate display-name + winget/choco entries
    let mut order: Vec<String> = Vec::new();
    let mut entries: HashMap<String, (String, PackageRecord, String)> = HashMap::new();

    for group in &document.package_groups {
        for package in &group.packages {
            let (normalized, extracted_ver) = normalize_display_name(&package.name);
            let imported_version = if !package.version.trim().is_empty() {
                package.version.trim().to_string()
            } else {
                extracted_ver.unwrap_or_default()
            };
            let key = dedup_identity_key(&package.name, &normalized);

            if let Some(existing) = entries.get_mut(&key) {
                // Keep whichever version is non-empty
                if existing.2.is_empty() && !imported_version.is_empty() {
                    existing.2 = imported_version;
                }
                // Prefer structured package manager over raw windows-inventory when both represent the same app
                let existing_is_inventory = existing.0 == "windows-inventory";
                let current_is_inventory = group.manager == "windows-inventory";
                if existing_is_inventory && !current_is_inventory {
                    let preserved_ver = existing.2.clone();
                    *existing = (group.manager.clone(), package.clone(), preserved_ver);
                }
            } else {
                order.push(key.clone());
                entries.insert(
                    key,
                    (group.manager.clone(), package.clone(), imported_version),
                );
            }
        }
    }

    order
        .into_iter()
        .filter_map(|key| entries.remove(&key))
        .collect()
}

pub fn prepare_restore(document: &BackupDocument, target: &SystemInfo) -> RestorePreview {
    let mut items = Vec::new();
    let mut warnings = Vec::new();
    let mut warned_managers = HashSet::new();

    let deduped = deduplicate_document_packages(document);
    for (group_manager, package, imported_version) in deduped {
        let (normalized, _) = normalize_display_name(&package.name);

        // Step 2: Exclusivity gate — single-OS/limited-OS apps go straight to unavailable
        if let Some(exclusive_os) = exclusive_os_for(&package.name, &group_manager, target) {
            let is_self = exclusive_os == "This app";
            items.push(RestoreItem {
                original_name: package.name.clone(),
                target_name: package.name.clone(),
                source_manager: group_manager.clone(),
                target_manager: if is_self {
                    "this app".into()
                } else {
                    String::new()
                },
                supported: false,
                selected: false,
                installed: if is_self { Some(true) } else { None },
                warning: None,
                imported_version,
                installed_version: if is_self {
                    Some(env!("CARGO_PKG_VERSION").to_string())
                } else {
                    None
                },
                latest_version: None,
                update_available: false,
                resolution_status: if is_self { "self-app" } else { "unavailable" }.into(),
                exclusive_os: Some(exclusive_os.into()),
            });
            continue;
        }

        // Slackware local archive handling
        if group_manager == "pkgtools-inventory" {
            let is_slackware = target
                .distro
                .as_ref()
                .is_some_and(|distro| distro.family == "slackware")
                && available(target, "slackware-local");
            let archive_exists =
                is_slackware && crate::packages::slackware_archive_for(&package.name).is_some();
            let target_manager = if archive_exists {
                "slackware-local".to_string()
            } else {
                String::new()
            };
            items.push(RestoreItem {
                original_name: package.name.clone(),
                target_name: package.name.clone(),
                source_manager: group_manager.clone(),
                target_manager,
                supported: archive_exists,
                selected: false,
                installed: None,
                warning: Some(if archive_exists {
                    "A matching local archive was found. Review its source and integrity before installing.".into()
                } else {
                    "No unique matching local Slackware package archive was found; installation is unavailable.".into()
                }),
                imported_version,
                installed_version: None,
                latest_version: None,
                update_available: false,
                resolution_status: if archive_exists {
                    "available"
                } else {
                    "unavailable"
                }
                .into(),
                exclusive_os: None,
            });
            continue;
        }

        // Step 3: Canonical cross-OS mapping (handles windows-inventory, winget, choco, cargo=>rust, AUR, equivalents, etc.)
        if let Some(canonical) = find_canonical_app(&package.name, &normalized) {
            let same_portable = matches!(
                group_manager.as_str(),
                "flatpak" | "snap" | "brew" | "pipx" | "uv" | "npm" | "pnpm"
            ) && available(target, &group_manager);

            if !same_portable {
                let gentoo_blocked = target.distro.as_ref().is_some_and(|d| d.family == "gentoo")
                    && group_manager != "emerge"
                    && !available(target, "flatpak")
                    && !available(target, "snap");

                if !gentoo_blocked
                    && let Some((mapped_mgr, mapped_name, is_supported, custom_note)) =
                        resolve_canonical_for_target(canonical, target)
                {
                    let converted = mapped_name != package.name || mapped_mgr != group_manager;
                    let warning = custom_note.or_else(|| {
                        converted.then(|| {
                            format!(
                                "Converted `{}` ({}) -> `{}` ({}).",
                                package.name, group_manager, mapped_name, mapped_mgr
                            )
                        })
                    });
                    let status = if !is_supported {
                        "aur-helper-required"
                    } else if converted {
                        "convertible"
                    } else {
                        "available"
                    };
                    items.push(RestoreItem {
                        original_name: package.name.clone(),
                        target_name: mapped_name,
                        source_manager: group_manager.clone(),
                        target_manager: mapped_mgr,
                        supported: is_supported,
                        selected: false,
                        installed: None,
                        warning,
                        imported_version,
                        installed_version: None,
                        latest_version: None,
                        update_available: false,
                        resolution_status: status.into(),
                        exclusive_os: None,
                    });
                    continue;
                }
            }
        }

        // Direct manager mapping when no canonical override applied
        let Some(target_manager) = target_manager_for(&group_manager, target) else {
            if warned_managers.insert(group_manager.clone()) {
                warnings.push(format!(
                    "No compatible target package manager was found for some `{}` packages.",
                    group_manager
                ));
            }
            items.push(RestoreItem {
                original_name: package.name.clone(),
                target_name: package.name.clone(),
                source_manager: group_manager.clone(),
                target_manager: String::new(),
                supported: false,
                selected: false,
                installed: None,
                warning: Some(if group_manager == "windows-inventory" {
                    "No verified cross-OS package mapping was found for this Windows display name."
                        .into()
                } else {
                    format!(
                        "Install `{}` on the target system or enable cross-OS mapping.",
                        group_manager
                    )
                }),
                imported_version,
                installed_version: None,
                latest_version: None,
                update_available: false,
                resolution_status: "unavailable".into(),
                exclusive_os: None,
            });
            continue;
        };

        // Cross-OS system packages without a canonical mapping must NOT be placed as unselectable items inside apt/pacman/winget!
        let cross_os_unknown = (target.os == "Windows"
            && source_is_system_manager(&group_manager)
            && !matches!(group_manager.as_str(), "winget" | "scoop" | "choco"))
            || (target.os != "Windows"
                && matches!(group_manager.as_str(), "winget" | "scoop" | "choco"));

        if cross_os_unknown {
            items.push(RestoreItem {
                original_name: package.name.clone(),
                target_name: package.name.clone(),
                source_manager: group_manager.clone(),
                target_manager: String::new(),
                supported: false,
                selected: false,
                installed: None,
                warning: Some(format!(
                    "No verified `{target_manager}` mapping found for `{}`.",
                    package.name
                )),
                imported_version,
                installed_version: None,
                latest_version: None,
                update_available: false,
                resolution_status: "unavailable".into(),
                exclusive_os: None,
            });
            continue;
        }

        let target_name = package
            .name
            .strip_suffix(":amd64")
            .or_else(|| package.name.strip_suffix(":arm64"))
            .unwrap_or(&package.name)
            .to_string();

        let converted = target_manager != group_manager && group_manager != "dpkg";
        let warning = if converted {
            Some(format!(
                "`{}` package will be restored with `{target_manager}`.",
                group_manager
            ))
        } else {
            None
        };

        items.push(RestoreItem {
            original_name: package.name.clone(),
            target_name,
            source_manager: group_manager.clone(),
            target_manager,
            supported: true,
            selected: false,
            installed: None,
            warning,
            imported_version,
            installed_version: None,
            latest_version: None,
            update_available: false,
            resolution_status: if converted {
                "convertible"
            } else {
                "available"
            }
            .into(),
            exclusive_os: None,
        });
    }

    RestorePreview { items, warnings }
}

async fn run_probe(executable: &str, args: &[String], timeout_secs: u64) -> Option<String> {
    let path = crate::system::resolve_executable(executable)?;
    let mut cmd = crate::process::command(path);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let output = timeout(Duration::from_secs(timeout_secs), cmd.output())
        .await
        .ok()?
        .ok()?;
    if !output.status.success() && output.stdout.is_empty() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).to_string())
}

/// Batch query `apt-cache policy <pkgs...>` to get candidate (latest) version and existence.
async fn query_apt_candidates(names: &[String]) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for chunk in names.chunks(80) {
        let mut args = vec!["policy".to_string()];
        args.extend(chunk.iter().cloned());
        let Some(output) = run_probe("apt-cache", &args, 12).await else {
            continue;
        };
        let mut current_pkg: Option<String> = None;
        for line in output.lines() {
            if !line.starts_with(' ') && line.ends_with(':') {
                current_pkg = Some(line.trim_end_matches(':').trim().to_string());
            } else if let Some(pkg) = current_pkg.as_ref() {
                let trimmed = line.trim();
                if let Some(rest) = trimmed.strip_prefix("Candidate:") {
                    let candidate = rest.trim();
                    if !candidate.is_empty() && candidate != "(none)" {
                        map.insert(pkg.clone(), candidate.to_string());
                    }
                }
            }
        }
    }
    map
}

/// Batch query `pacman -Si <pkgs...>` to get repo latest version and existence.
async fn query_pacman_candidates(names: &[String]) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for chunk in names.chunks(80) {
        let mut args = vec!["-Si".to_string()];
        args.extend(chunk.iter().cloned());
        let Some(output) = run_probe("pacman", &args, 12).await else {
            continue;
        };
        let mut current_name: Option<String> = None;
        for line in output.lines() {
            if let Some((key, value)) = line.split_once(':') {
                match key.trim() {
                    "Name" => current_name = Some(value.trim().to_string()),
                    "Version" => {
                        if let Some(name) = current_name.take() {
                            let ver = value.trim();
                            if !ver.is_empty() {
                                map.insert(name, ver.to_string());
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    map
}

/// Batch query `dnf repoquery --latest-limit=1 --qf '%{name}\t%{version}-%{release}' <pkgs...>`.
async fn query_dnf_candidates(names: &[String]) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for chunk in names.chunks(60) {
        let mut args = vec![
            "repoquery".to_string(),
            "--latest-limit=1".to_string(),
            "-q".to_string(),
            "--qf".to_string(),
            "%{name}\t%{version}-%{release}".to_string(),
        ];
        args.extend(chunk.iter().cloned());
        let Some(output) = run_probe("dnf", &args, 15).await else {
            continue;
        };
        for line in output.lines() {
            if let Some((name, ver)) = line.split_once('\t') {
                let n = name.trim();
                let v = ver.trim();
                if !n.is_empty() && !v.is_empty() {
                    map.insert(n.to_string(), v.to_string());
                }
            }
        }
    }
    map
}

fn repology_cache() -> &'static Mutex<HashMap<String, Option<String>>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Option<String>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Optional timeout-bounded online fallback using Repology API for unmapped cross-OS packages.
async fn query_repology_mapping(slug: &str, target_family: &str) -> Option<String> {
    let cache_key = format!("{target_family}:{slug}");
    {
        let cache = repology_cache().lock().await;
        if let Some(cached) = cache.get(&cache_key) {
            return cached.clone();
        }
    }
    let repo_prefix = match target_family {
        "debian" => "ubuntu",
        "arch" => "arch",
        "fedora" => "fedora",
        "suse" => "opensuse",
        "alpine" => "alpine",
        "void" => "void",
        _ => return None,
    };
    let clean_slug: String = slug
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        .collect();
    if clean_slug.is_empty() || clean_slug.len() > 64 {
        return None;
    }
    let url = format!("https://repology.org/api/v1/project/{clean_slug}");
    let args = vec![
        "-fsSL".into(),
        "--max-time".into(),
        "4".into(),
        "-A".into(),
        "DistroMigrator/0.1".into(),
        url,
    ];
    let resolved = run_probe("curl", &args, 5)
        .await
        .and_then(|body| serde_json::from_str::<Vec<serde_json::Value>>(&body).ok())
        .and_then(|entries| {
            entries.into_iter().find_map(|entry| {
                let repo = entry["repo"].as_str()?;
                if repo.starts_with(repo_prefix) {
                    entry["binname"]
                        .as_str()
                        .or_else(|| entry["srcname"].as_str())
                        .map(ToOwned::to_owned)
                } else {
                    None
                }
            })
        });
    let mut cache = repology_cache().lock().await;
    cache.insert(cache_key, resolved.clone());
    resolved
}

/// Steps 4, 5 & 6: Local package manager verification, latest-version lookup during import,
/// optional online Repology fallback, and strict routing of unverified items to `unavailable`.
pub async fn verify_and_enrich_restore(
    preview: &mut RestorePreview,
    target: &SystemInfo,
    allow_online_lookup: bool,
) {
    let preferred_mgr = preferred_system_manager(target);
    let target_family = target
        .distro
        .as_ref()
        .map(|d| d.family.as_str())
        .unwrap_or("");

    // Step 4a: Try to rescue unmapped (non-exclusive) items via normalized slug lookup in local cache
    let mut rescue_candidates: HashMap<String, Vec<usize>> = HashMap::new();
    if let Some(ref mgr) = preferred_mgr {
        for (idx, item) in preview.items.iter().enumerate() {
            if !item.supported
                && item.exclusive_os.is_none()
                && item.resolution_status != "aur-helper-required"
            {
                let (norm, _) = normalize_display_name(&item.original_name);
                // Convert display name like "Visual Studio" or "Vendor.Foo" to a candidate slug
                let slug = if norm.contains('.') && !norm.contains(' ') {
                    norm.rsplit('.').next().unwrap_or(&norm).to_string()
                } else {
                    norm.replace(' ', "-")
                };
                let valid_slug = !slug.is_empty()
                    && slug.len() <= 64
                    && slug
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '+'));
                if valid_slug {
                    rescue_candidates.entry(slug).or_default().push(idx);
                }
            }
        }
        if !rescue_candidates.is_empty() {
            let candidate_names: Vec<String> = rescue_candidates.keys().cloned().collect();
            let verified_map = match mgr.as_str() {
                "apt" => query_apt_candidates(&candidate_names).await,
                "pacman" => query_pacman_candidates(&candidate_names).await,
                "dnf" => query_dnf_candidates(&candidate_names).await,
                _ => HashMap::new(),
            };
            for (slug, indices) in rescue_candidates {
                if let Some(latest) = verified_map.get(&slug) {
                    for idx in indices {
                        let item = &mut preview.items[idx];
                        item.target_manager = mgr.clone();
                        item.target_name = slug.clone();
                        item.supported = true;
                        item.resolution_status = "convertible".into();
                        item.latest_version = Some(latest.clone());
                        item.warning = Some(format!(
                            "Converted `{}` -> `{}` via local `{}` repository verification.",
                            item.original_name, slug, mgr
                        ));
                    }
                }
            }
        }
    }

    // Step 5 (optional): Online Repology fallback for remaining unmapped non-exclusive items
    if allow_online_lookup && let Some(ref mgr) = preferred_mgr {
        let mut online_checked = 0usize;
        for item in &mut preview.items {
            if online_checked >= 15 {
                break;
            }
            if !item.supported
                && item.exclusive_os.is_none()
                && item.resolution_status != "aur-helper-required"
            {
                let (norm, _) = normalize_display_name(&item.original_name);
                let slug = norm.replace(' ', "-");
                if !slug.is_empty() {
                    online_checked += 1;
                    if let Some(mapped) = query_repology_mapping(&slug, target_family).await {
                        item.target_manager = mgr.clone();
                        item.target_name = mapped.clone();
                        item.supported = true;
                        item.resolution_status = "convertible".into();
                        item.warning = Some(format!(
                            "Mapped `{}` -> `{}` via Repology lookup.",
                            item.original_name, mapped
                        ));
                    }
                }
            }
        }
    }

    // Step 4b: Batch query latest versions & verify existence for all supported items in apt/pacman/dnf
    let mut by_manager: HashMap<String, Vec<String>> = HashMap::new();
    for item in &preview.items {
        if item.supported && !item.target_manager.is_empty() {
            let list = by_manager.entry(item.target_manager.clone()).or_default();
            if !list.contains(&item.target_name) {
                list.push(item.target_name.clone());
            }
        }
    }

    let mut latest_by_mgr: HashMap<String, HashMap<String, String>> = HashMap::new();
    if let Some(apt_pkgs) = by_manager.get("apt") {
        let map = query_apt_candidates(apt_pkgs).await;
        if !map.is_empty() {
            latest_by_mgr.insert("apt".into(), map);
        }
    }
    if let Some(pacman_pkgs) = by_manager.get("pacman") {
        let map = query_pacman_candidates(pacman_pkgs).await;
        if !map.is_empty() {
            latest_by_mgr.insert("pacman".into(), map);
        }
    }
    if let Some(dnf_pkgs) = by_manager.get("dnf") {
        let map = query_dnf_candidates(dnf_pkgs).await;
        if !map.is_empty() {
            latest_by_mgr.insert("dnf".into(), map);
        }
    }

    // Step 6: Apply latest_version, update_available, and route unverified cross-OS items strictly to unavailable
    for item in &mut preview.items {
        if !item.supported {
            if item.resolution_status == "aur-helper-required"
                || item.resolution_status == "self-app"
            {
                continue;
            }
            item.target_manager.clear();
            item.resolution_status = "unavailable".into();
            continue;
        }
        if let Some(mgr_map) = latest_by_mgr.get(&item.target_manager) {
            if let Some(latest) = mgr_map.get(&item.target_name) {
                item.latest_version = Some(latest.clone());
            } else if item.resolution_status == "convertible" && item.installed != Some(true) {
                // Cross-OS converted candidate was not found in local repo cache -> move strictly to unavailable
                item.supported = false;
                item.selected = false;
                let tried_mgr = item.target_manager.clone();
                item.target_manager.clear();
                item.resolution_status = "unavailable".into();
                item.warning = Some(format!(
                    "`{}` was not found in local `{tried_mgr}` repositories.",
                    item.target_name
                ));
                continue;
            }
        }

        // Compute update_available based on installed_version (if installed) or imported_version
        if let Some(ref latest) = item.latest_version {
            let baseline = if item.installed == Some(true) {
                item.installed_version
                    .as_deref()
                    .filter(|v| !v.is_empty())
                    .unwrap_or(item.imported_version.as_str())
            } else {
                item.imported_version.as_str()
            };
            item.update_available = !baseline.is_empty() && is_version_newer(baseline, latest);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        exclusive_os_for, is_version_newer, mark_installed, normalize_display_name,
        prepare_restore, target_manager_for,
    };
    use crate::models::{
        BackupDocument, BackupMetadata, BackupPackageGroup, DistroInfo, PackageManagerInfo,
        PackageRecord, SystemInfo,
    };

    #[test]
    fn version_comparison_detects_newer_releases() {
        assert!(is_version_newer("1.2.3", "1.2.4"));
        assert!(is_version_newer("2.43.0-1ubuntu7.1", "2.45.2-1"));
        assert!(is_version_newer("1:2.10.0", "1:2.12.0"));
        assert!(!is_version_newer("2.45.2", "2.45.2"));
        assert!(!is_version_newer("2.45.2", "2.43.0"));
    }

    #[test]
    fn display_name_normalization_extracts_version_and_base() {
        let (base, ver) = normalize_display_name("7-Zip 19.00 (x64)");
        assert_eq!(base, "7-zip");
        assert_eq!(ver.as_deref(), Some("19.00"));

        let (base2, ver2) = normalize_display_name("KeyMagic version 2.0.0.6");
        assert_eq!(base2, "keymagic");
        assert_eq!(ver2.as_deref(), Some("2.0.0.6"));

        let (base3, ver3) = normalize_display_name("7zip.7zip");
        assert_eq!(base3, "7zip.7zip");
        assert_eq!(ver3, None);
    }

    #[test]
    fn deduplicates_winget_and_windows_inventory_and_routes_aur_and_equivalents() {
        let arch_with_yay = target("Linux", "arch", &["pacman", "yay"]);
        let arch_no_yay = target("Linux", "arch", &["pacman"]);
        let doc = BackupDocument {
            metadata: BackupMetadata {
                schema_version: 2,
                exported_at: String::new(),
                source_system: target("Windows", "", &["winget"]),
                application: "DistroMigrator".into(),
            },
            package_groups: vec![
                BackupPackageGroup {
                    manager: "windows-inventory".into(),
                    packages: vec![
                        PackageRecord {
                            name: "7-Zip 19.00 (x64)".into(),
                            version: "19.00".into(),
                            manager: "windows-inventory".into(),
                            explicitly_installed: true,
                        },
                        PackageRecord {
                            name: "CCleaner 7".into(),
                            version: "7.0".into(),
                            manager: "windows-inventory".into(),
                            explicitly_installed: true,
                        },
                        PackageRecord {
                            name: "Viber".into(),
                            version: "20.0".into(),
                            manager: "windows-inventory".into(),
                            explicitly_installed: true,
                        },
                        PackageRecord {
                            name: "WinRAR 5.61 (64-bit)".into(),
                            version: "5.61".into(),
                            manager: "windows-inventory".into(),
                            explicitly_installed: true,
                        },
                    ],
                },
                BackupPackageGroup {
                    manager: "winget".into(),
                    packages: vec![
                        PackageRecord {
                            name: "7zip.7zip".into(),
                            version: String::new(),
                            manager: "winget".into(),
                            explicitly_installed: true,
                        },
                        PackageRecord {
                            name: "Piriform.CCleaner".into(),
                            version: String::new(),
                            manager: "winget".into(),
                            explicitly_installed: true,
                        },
                        PackageRecord {
                            name: "Rakuten.Viber".into(),
                            version: String::new(),
                            manager: "winget".into(),
                            explicitly_installed: true,
                        },
                        PackageRecord {
                            name: "RARLab.WinRAR".into(),
                            version: String::new(),
                            manager: "winget".into(),
                            explicitly_installed: true,
                        },
                        PackageRecord {
                            name: "Microsoft.WindowsTerminal".into(),
                            version: String::new(),
                            manager: "winget".into(),
                            explicitly_installed: true,
                        },
                    ],
                },
            ],
            tools: vec![],
            dotfiles: vec![],
        };

        let with_yay = prepare_restore(&doc, &arch_with_yay);
        assert_eq!(with_yay.items.len(), 5);
        assert_eq!(
            with_yay
                .items
                .iter()
                .find(|i| i.target_name == "7zip")
                .unwrap()
                .imported_version,
            "19.00"
        );
        let viber_yay = with_yay
            .items
            .iter()
            .find(|i| i.target_name == "viber")
            .unwrap();
        assert_eq!(viber_yay.target_manager, "yay");
        assert!(viber_yay.supported);
        assert_eq!(
            with_yay
                .items
                .iter()
                .find(|i| i.target_name == "unrar")
                .unwrap()
                .target_manager,
            "pacman"
        );
        assert_eq!(
            with_yay
                .items
                .iter()
                .find(|i| i.target_name == "alacritty")
                .unwrap()
                .target_manager,
            "pacman"
        );

        let without_yay = prepare_restore(&doc, &arch_no_yay);
        let viber_aur = without_yay
            .items
            .iter()
            .find(|i| i.target_name == "viber")
            .unwrap();
        assert_eq!(viber_aur.target_manager, "aur (requires yay/paru)");
        assert!(!viber_aur.supported);
        assert_eq!(viber_aur.resolution_status, "aur-helper-required");
    }

    #[test]
    fn cargo_converts_to_rust_on_arch_and_fedora() {
        let arch = target("Linux", "arch", &["pacman"]);
        let result = preview("cargo", &["cargo"], &arch);
        assert_eq!(result.items[0].target_manager, "pacman");
        assert_eq!(result.items[0].target_name, "rust");
        assert!(result.items[0].supported);
        assert_eq!(result.items[0].resolution_status, "convertible");
    }

    #[test]
    fn windows_inventory_converts_cross_platform_apps_and_blocks_windows_exclusives() {
        let ubuntu = target("Linux", "debian", &["apt", "flatpak"]);
        let result = preview(
            "windows-inventory",
            &[
                "7-Zip 19.00 (x64)",
                "Google Chrome",
                "Arduino",
                "DriverSetupUtility",
                "Adobe Acrobat XI Pro",
            ],
            &ubuntu,
        );
        assert!(result.items[0].supported);
        assert_eq!(result.items[0].target_name, "p7zip-full");
        assert_eq!(result.items[0].imported_version, "19.00");

        assert!(result.items[1].supported);
        assert!(result.items[2].supported);
        assert_eq!(result.items[2].target_name, "arduino");

        assert!(!result.items[3].supported);
        assert_eq!(result.items[3].target_manager, "");
        assert_eq!(result.items[3].exclusive_os.as_deref(), Some("Driver"));

        assert!(!result.items[4].supported);
        assert_eq!(result.items[4].target_manager, "");
        assert_eq!(result.items[4].exclusive_os.as_deref(), Some("Windows"));
    }

    #[test]
    fn installed_detection_uses_mapped_target_names_and_matching_managers() {
        let host = target("Linux", "debian", &["apt"]);
        let mut result = preview("winget", &["Git.Git", "VLC.VLC"], &host);
        let installed = vec![
            PackageRecord {
                name: "git".into(),
                version: "2.43.0".into(),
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
        assert_eq!(result.items[0].installed_version.as_deref(), Some("2.43.0"));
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
    fn linux_to_windows_maps_known_ids_and_routes_unknowns_to_unavailable() {
        let result = preview(
            "apt",
            &["git", "python3", "linux-headers"],
            &target("Windows", "", &["winget"]),
        );
        assert_eq!(result.items[0].target_name, "Git.Git");
        assert_eq!(result.items[1].target_name, "Python.Python.3.13");
        assert!(!result.items[0].selected);
        assert!(!result.items[2].selected);
        assert!(!result.items[2].supported);
        assert_eq!(result.items[2].target_manager, "");
        assert!(!preview("apt", &["git"], &target("Windows", "", &["scoop"])).items[0].supported);
    }

    #[test]
    fn windows_to_linux_uses_family_names_and_routes_unknowns_to_unavailable() {
        let result = preview(
            "winget",
            &["Git.Git", "Python.Python.3.13", "Vendor.Unknown"],
            &target("Linux", "arch", &["pacman"]),
        );
        assert_eq!(result.items[0].target_name, "git");
        assert_eq!(result.items[1].target_name, "python");
        assert!(!result.items[0].selected);
        assert!(!result.items[2].supported);
        assert_eq!(result.items[2].target_manager, "");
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
            "Git.Git"
        );
        assert!(
            exclusive_os_for(
                "DriverSetupUtility",
                "windows-inventory",
                &target("Linux", "debian", &["apt"])
            )
            .is_some()
        );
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
        assert!(preview("flatpak", &["org.mozilla.firefox"], &gentoo).items[0].supported);
    }
}
