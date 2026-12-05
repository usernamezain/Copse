use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

const RELEASES_LATEST_API: &str = "https://api.github.com/repos/usernamezain/Copse/releases/latest";
const RELEASES_PAGE: &str = "https://github.com/usernamezain/Copse/releases/latest";

#[derive(Debug, Clone, serde::Serialize)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub release_url: String,
    pub download_url: Option<String>,
    pub release_notes: Option<String>,
}

pub fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let clean = raw.trim().trim_start_matches(['v', 'V']);
    let core = clean.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer_version(current: &str, latest: &str) -> bool {
    match (parse_semver(current), parse_semver(latest)) {
        (Some(c), Some(l)) => l > c,
        _ => false,
    }
}

pub fn check_for_updates() -> Result<UpdateCheckResult, String> {
    let mut cmd = Command::new("curl.exe");
    cmd.args([
        "-fsSL",
        "--max-time",
        "10",
        "-H",
        "Accept: application/vnd.github+json",
        "-H",
        "User-Agent: Copse-Updater",
        RELEASES_LATEST_API,
    ]);
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000);

    let output = cmd
        .output()
        .map_err(|e| format!("Failed to invoke curl.exe: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Update check failed: {}", stderr.trim()));
    }

    let json: serde_json::Value = serde_json::from_slice(&output.stdout)
        .map_err(|e| format!("Invalid GitHub release response: {e}"))?;

    let tag = json
        .get("tag_name")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "Latest release missing tag_name".to_string())?;
    let latest_version = tag.trim().trim_start_matches(['v', 'V']).to_string();
    let current_version = env!("CARGO_PKG_VERSION").to_string();
    let update_available = is_newer_version(&current_version, &latest_version);

    let release_url = json
        .get("html_url")
        .and_then(|v| v.as_str())
        .unwrap_or(RELEASES_PAGE)
        .to_string();

    let release_notes = json
        .get("body")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let download_url = json
        .get("assets")
        .and_then(|v| v.as_array())
        .and_then(|assets| {
            assets.iter().find_map(|asset| {
                let name = asset.get("name")?.as_str()?;
                if name.to_ascii_lowercase().ends_with(".exe") {
                    asset
                        .get("browser_download_url")
                        .and_then(|u| u.as_str())
                        .map(|s| s.to_string())
                } else {
                    None
                }
            })
        });

    Ok(UpdateCheckResult {
        current_version,
        latest_version,
        update_available,
        release_url,
        download_url,
        release_notes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_comparison_handles_tags_and_prerelease() {
        assert!(is_newer_version("0.2.0", "v0.3.0"));
        assert!(is_newer_version("0.9.9", "v0.10.0"));
        assert!(!is_newer_version("0.3.0", "v0.3.0"));
        assert!(!is_newer_version("0.4.0", "0.3.9"));
        assert_eq!(parse_semver("v1.2.3-beta.1"), Some((1, 2, 3)));
    }
}
