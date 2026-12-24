use std::time::Duration;

use serde::Deserialize;

use super::{Asset, Index, Release, SCHEMA_VERSION};
use crate::{UpdateError, Version};

/// 自己的 GitHub 仓库发布列表：直接读 Releases API，不再需要 releases.json 与签名。
const RELEASES_URL: &str =
    "https://api.github.com/repos/mylxnet/qingjian/releases?per_page=20";

const MAX_INDEX_BYTES: usize = 4 * 1024 * 1024;

const TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    assets: Vec<GitHubAsset>,
}

#[derive(Debug, Deserialize)]
struct GitHubAsset {
    name: String,
}

/// 请求 GitHub Releases 并转成统一的 [`Index`]。`QINGJIAN_UPDATE_INDEX` 可换成别的地址（测试用）。
pub(crate) fn fetch_index(current_version: &str) -> Result<Index, UpdateError> {
    let url = std::env::var("QINGJIAN_UPDATE_INDEX").unwrap_or_else(|_| RELEASES_URL.to_owned());
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    runtime.block_on(async {
        let client = reqwest::Client::builder()
            .timeout(TIMEOUT)
            .user_agent(format!("qingjian/{current_version}"))
            .build()?;
        let bytes = download(&client, &url).await?;
        parse_releases(&bytes)
    })
}

async fn download(client: &reqwest::Client, url: &str) -> Result<Vec<u8>, UpdateError> {
    let response = client
        .get(url)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .send()
        .await?
        .error_for_status()?;
    let bytes = response.bytes().await?;
    if bytes.len() > MAX_INDEX_BYTES {
        return Err(UpdateError::TooLarge(MAX_INDEX_BYTES));
    }
    Ok(bytes.to_vec())
}

/// 把 GitHub `releases` 数组映射成索引：tag 去掉前缀 `v`，非预发布为 stable、预发布为 beta；
/// 资产按文件名里的平台与 CPU 识别（如 `qingjian-0.4.2-lite-windows-x86_64-setup.exe`）。
fn parse_releases(bytes: &[u8]) -> Result<Index, UpdateError> {
    let releases: Vec<GitHubRelease> = serde_json::from_slice(bytes)?;
    let releases = releases
        .into_iter()
        .filter(|release| !release.draft)
        .filter_map(|release| {
            let version = release.tag_name.trim_start_matches('v').to_owned();
            Version::parse(&version)?;
            let notes = release
                .body
                .unwrap_or_default()
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .take(40)
                .map(str::to_owned)
                .collect();
            let date = release
                .published_at
                .as_deref()
                .map(|stamp| stamp.chars().take(10).collect())
                .unwrap_or_default();
            let channel = if release.prerelease { "beta" } else { "stable" }.to_owned();
            let assets = release
                .assets
                .into_iter()
                .filter_map(|asset| map_asset(&asset.name))
                .collect();
            Some(Release {
                version,
                date,
                channel,
                notes,
                assets,
            })
        })
        .collect();
    Ok(Index {
        schema_version: SCHEMA_VERSION,
        releases,
    })
}

fn map_asset(name: &str) -> Option<Asset> {
    let lower = name.to_ascii_lowercase();
    let platform = if lower.contains("windows") {
        "windows"
    } else if lower.contains("macos") || lower.contains("darwin") {
        "macos"
    } else if lower.contains("linux") {
        "linux"
    } else {
        return None;
    };
    let cpu = if lower.contains("arm64") || lower.contains("aarch64") {
        "arm64"
    } else if lower.contains("x86_64") || lower.contains("amd64") {
        "x86_64"
    } else {
        return None;
    };
    Some(Asset {
        platform: platform.to_owned(),
        cpu: cpu.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use qingjian_platform::UpdateChannel;

    use super::*;
    use crate::Target;

    const SAMPLE: &[u8] = br#"[
      {
        "tag_name": "v0.4.2-lite",
        "prerelease": false,
        "draft": false,
        "published_at": "2026-12-24T16:00:00Z",
        "body": "fix stats\nremove languages\n",
        "assets": [
          {"name": "qingjian-0.4.2-lite-windows-x86_64-setup.exe"},
          {"name": "Source code (zip)"}
        ]
      },
      {
        "tag_name": "v0.4.3-beta.1",
        "prerelease": true,
        "draft": false,
        "published_at": "2026-12-25T00:00:00Z",
        "body": "",
        "assets": [{"name": "qingjian-0.4.3-beta.1-windows-x86_64-setup.exe"}]
      },
      {
        "tag_name": "v0.4.9-lite",
        "prerelease": false,
        "draft": true,
        "assets": [{"name": "qingjian-0.4.9-lite-windows-x86_64-setup.exe"}]
      }
    ]"#;

    #[test]
    fn github_releases_map_to_index_entries() {
        let index = parse_releases(SAMPLE).unwrap();
        assert_eq!(index.releases.len(), 2);
        let stable = &index.releases[0];
        assert_eq!(stable.version, "0.4.2-lite");
        assert_eq!(stable.channel, "stable");
        assert_eq!(stable.date, "2026-12-24");
        assert_eq!(stable.notes, ["fix stats", "remove languages"]);
        assert_eq!(stable.assets.len(), 1);
        assert_eq!(stable.assets[0].platform, "windows");
        assert_eq!(stable.assets[0].cpu, "x86_64");
        assert_eq!(index.releases[1].channel, "beta");
    }

    #[test]
    fn selects_newer_stable_release_for_windows() {
        let index = parse_releases(SAMPLE).unwrap();
        let windows = Target {
            platform: "windows",
            cpu: "x86_64",
        };
        let newer = index
            .newest(
                &Version::parse("0.4.1-lite").unwrap(),
                windows,
                UpdateChannel::Stable,
            )
            .unwrap();
        assert_eq!(newer.version, "0.4.2-lite");
        assert!(
            index
                .newest(
                    &Version::parse("0.4.2-lite").unwrap(),
                    windows,
                    UpdateChannel::Stable
                )
                .is_none()
        );
    }
}
