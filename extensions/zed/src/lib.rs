//! Zed extension for MDRS: finds or downloads `mdrs-language-server` and starts it over stdio.
//!
//! Order: the `lsp.mdrs-language-server.binary.path` setting, `mdrs-language-server` on PATH, a
//! previous download, and only then the binary of the GitHub release `v<server version>`, checked
//! against its `SHA256SUMS` before it is made executable.

use std::fs;

use sha2::{Digest, Sha256};
use zed_extension_api::{
    self as zed, Architecture, DownloadedFileType, LanguageServerId,
    LanguageServerInstallationStatus, Os, Result, settings::LspSettings,
};

const REPO: &str = "farhnkrnapratma/mdrs";
const BINARY: &str = "mdrs-language-server";
/// The MDRS release whose server this extension starts; kept in step by `extensions/version.ts`.
const SERVER_VERSION: &str = include_str!("server_version.txt").trim_ascii();

/// The Rust target of the release binary for a platform, if one is built.
fn release_target(os: Os, arch: Architecture) -> Option<&'static str> {
    Some(match (os, arch) {
        (Os::Linux, Architecture::X8664) => "x86_64-unknown-linux-musl",
        (Os::Linux, Architecture::Aarch64) => "aarch64-unknown-linux-musl",
        (Os::Mac, Architecture::X8664) => "x86_64-apple-darwin",
        (Os::Mac, Architecture::Aarch64) => "aarch64-apple-darwin",
        (Os::Windows, Architecture::X8664) => "x86_64-pc-windows-msvc",
        (Os::Windows, Architecture::Aarch64) => "aarch64-pc-windows-msvc",
        _ => return None,
    })
}

fn asset_name(version: &str, target: &str) -> String {
    let exe = if target.contains("windows") {
        ".exe"
    } else {
        ""
    };
    format!("{BINARY}-{version}-{target}{exe}")
}

/// The checksum for `name` in a `sha256sum` file ("<hex>  <name>" per line).
fn checksum_for<'a>(sums: &'a str, name: &str) -> Option<&'a str> {
    sums.lines().find_map(|line| {
        let (hash, file) = line.trim().split_once(char::is_whitespace)?;
        let file = file.trim_start().trim_start_matches('*');
        (file == name && hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()))
            .then_some(hash)
    })
}

fn hex_sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

struct MdrsExtension {
    cached: Option<String>,
}

impl MdrsExtension {
    fn download(&self, id: &LanguageServerId) -> Result<String> {
        let (os, arch) = zed::current_platform();
        let target = release_target(os, arch).ok_or_else(|| {
            format!(
                "No prebuilt {BINARY} for this platform: install it with cargo and put it on PATH"
            )
        })?;
        let dir = format!("{BINARY}-{SERVER_VERSION}");
        let name = asset_name(SERVER_VERSION, target);
        let path = format!("{dir}/{name}");
        if fs::metadata(&path).is_ok_and(|m| m.is_file()) {
            return Ok(path);
        }

        zed::set_language_server_installation_status(
            id,
            &LanguageServerInstallationStatus::Downloading,
        );
        let release = zed::github_release_by_tag_name(REPO, &format!("v{SERVER_VERSION}"))?;
        let url = |wanted: &str| {
            release
                .assets
                .iter()
                .find(|a| a.name == wanted)
                .map(|a| a.download_url.clone())
                .ok_or_else(|| format!("release v{SERVER_VERSION} has no {wanted}"))
        };
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;

        let sums_path = format!("{dir}/SHA256SUMS");
        zed::download_file(
            &url("SHA256SUMS")?,
            &sums_path,
            DownloadedFileType::Uncompressed,
        )?;
        let sums = fs::read_to_string(&sums_path).map_err(|e| e.to_string())?;
        let expected = checksum_for(&sums, &name)
            .ok_or_else(|| format!("SHA256SUMS of v{SERVER_VERSION} has no entry for {name}"))?
            .to_owned();

        let part = format!("{path}.part");
        zed::download_file(&url(&name)?, &part, DownloadedFileType::Uncompressed)?;
        let actual = hex_sha256(&fs::read(&part).map_err(|e| e.to_string())?);
        if actual != expected {
            let _ = fs::remove_file(&part);
            return Err(format!(
                "{name}: checksum mismatch (expected {expected}, got {actual})"
            ));
        }
        fs::rename(&part, &path).map_err(|e| e.to_string())?;
        zed::make_file_executable(&path)?;

        // Older downloads are no longer used.
        if let Ok(entries) = fs::read_dir(".") {
            for entry in entries.flatten() {
                let old = entry.file_name().to_string_lossy().into_owned();
                if old.starts_with(BINARY) && old != dir {
                    let _ = fs::remove_dir_all(entry.path());
                }
            }
        }
        Ok(path)
    }
}

impl zed::Extension for MdrsExtension {
    fn new() -> Self {
        Self { cached: None }
    }

    fn language_server_command(
        &mut self,
        id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let binary = LspSettings::for_worktree(BINARY, worktree)
            .ok()
            .and_then(|s| s.binary);
        let args = binary
            .as_ref()
            .and_then(|b| b.arguments.clone())
            .unwrap_or_else(|| vec!["--stdio".into()]);
        let command = if let Some(path) = binary.and_then(|b| b.path) {
            path
        } else if let Some(path) = worktree.which(BINARY) {
            path
        } else if let Some(path) = self.cached.clone().filter(|p| fs::metadata(p).is_ok()) {
            path
        } else {
            let result = self.download(id);
            let status = match &result {
                Ok(_) => LanguageServerInstallationStatus::None,
                Err(e) => LanguageServerInstallationStatus::Failed(e.clone()),
            };
            zed::set_language_server_installation_status(id, &status);
            let path = result?;
            self.cached = Some(path.clone());
            path
        };
        Ok(zed::Command {
            command,
            args,
            env: worktree.shell_env(),
        })
    }
}

zed::register_extension!(MdrsExtension);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_match_the_release_assets() {
        assert_eq!(
            asset_name("0.1.0-alpha.10", "x86_64-unknown-linux-musl"),
            "mdrs-language-server-0.1.0-alpha.10-x86_64-unknown-linux-musl"
        );
        assert_eq!(
            asset_name("0.1.0-alpha.10", "aarch64-pc-windows-msvc"),
            "mdrs-language-server-0.1.0-alpha.10-aarch64-pc-windows-msvc.exe"
        );
        assert_eq!(
            release_target(Os::Mac, Architecture::Aarch64),
            Some("aarch64-apple-darwin")
        );
        assert_eq!(release_target(Os::Linux, Architecture::X86), None);
        assert!(!SERVER_VERSION.is_empty() && !SERVER_VERSION.contains('\n'));
    }

    #[test]
    fn reads_sha256sums() {
        let a = "a".repeat(64);
        let b = "b".repeat(64);
        let sums = format!("{a}  one\n{b} *two\nshort  three\n");
        assert_eq!(checksum_for(&sums, "one"), Some(a.as_str()));
        assert_eq!(checksum_for(&sums, "two"), Some(b.as_str()));
        assert_eq!(checksum_for(&sums, "three"), None);
        assert_eq!(checksum_for(&sums, "missing"), None);
    }

    #[test]
    fn hashes_like_sha256sum() {
        assert_eq!(
            hex_sha256(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
