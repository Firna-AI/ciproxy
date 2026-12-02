//! Pinned official release and individually checked executable values.

use std::io::{Cursor, Read};

use flate2::read::GzDecoder;
use sha2::{Digest, Sha256};
use tar::Archive;

use crate::error::{Error, ErrorResultExt, Result, repair};
use crate::linux_architecture::LinuxArchitecture;

pub(crate) const VERSION: &str = "1.17.0";
pub(crate) const LIMIT: u64 = 32 * 1024 * 1024;

/// The archive name and SHA-256 of one executable.
#[derive(Clone, Copy)]
pub(crate) struct Executable {
    pub(crate) member: &'static str,
    pub(crate) sha256: &'static str,
}

/// The checked release assets for one Linux architecture.
#[derive(Clone, Copy)]
pub struct Release {
    pub(crate) url: &'static str,
    pub(crate) archive_sha256: &'static str,
    pub(crate) firecracker: Executable,
    pub(crate) jailer: Executable,
}

impl Release {
    /// Select the official archive and tool pair of the requested architecture.
    pub(crate) const fn for_architecture(architecture: LinuxArchitecture) -> Self {
        match architecture {
            LinuxArchitecture::X64 => Self {
                url: "https://github.com/firecracker-microvm/firecracker/releases/download/v1.17.0/firecracker-v1.17.0-x86_64.tgz",
                archive_sha256: "06094a1108ae9e82aa4c23a775aa92758f53f1175d422270d9d6162cb9ade558",
                firecracker: Executable {
                    member: "firecracker-v1.17.0-x86_64",
                    sha256: "99ad0f5cd0514a88aad0e9ae8cfdb3cc3b4ab9d190e1194602406c786b5de7a5",
                },
                jailer: Executable {
                    member: "jailer-v1.17.0-x86_64",
                    sha256: "65ef226e96f0ceda55ba643f445801ef2cc0ea667ef67cad8ac4f406c9c8434f",
                },
            },
            LinuxArchitecture::Arm64 => Self {
                url: "https://github.com/firecracker-microvm/firecracker/releases/download/v1.17.0/firecracker-v1.17.0-aarch64.tgz",
                archive_sha256: "e351ebe4f7a16b5873bbd51005d2e6767103cff4d5ebc829df2d3f95a93e2256",
                firecracker: Executable {
                    member: "firecracker-v1.17.0-aarch64",
                    sha256: "fe726e0b43c04363ac07e358be4dee982c3947c65ed3ae10c770fef5e1cd756c",
                },
                jailer: Executable {
                    member: "jailer-v1.17.0-aarch64",
                    sha256: "4d8d2dd4dfc1d47932b2bd261479181dd0c54f0a2f32714421a7e7f9f07ddec8",
                },
            },
        }
    }
}

/// Executables admitted only after archive and individual SHA-256 checks.
pub struct CheckedTools {
    firecracker: Vec<u8>,
    jailer: Vec<u8>,
    notices: Vec<(String, Vec<u8>)>,
}

impl CheckedTools {
    pub(crate) fn from_archive(bytes: &[u8], release: Release) -> Result<Self> {
        verify(bytes, release.archive_sha256)?;
        let mut archive = Archive::new(GzDecoder::new(Cursor::new(bytes)));
        let mut firecracker = None;
        let mut jailer = None;
        let mut notices = Vec::new();
        for entry in archive
            .entries()
            .context("read pinned Firecracker archive")?
        {
            let mut entry = entry.context("read pinned release member")?;
            if !entry.header().entry_type().is_file() {
                continue;
            }
            let path = entry.path().context("read pinned release path")?;
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or_default();
            let wanted = name == release.firecracker.member
                || name == release.jailer.member
                || matches!(name, "LICENSE" | "NOTICE" | "THIRD-PARTY");
            if !wanted {
                continue;
            }
            let name = name.to_owned();
            let mut bytes = Vec::new();
            (&mut entry)
                .take(LIMIT + 1)
                .read_to_end(&mut bytes)
                .context("read pinned executable")?;
            if bytes.len() as u64 > LIMIT {
                return Err(integrity());
            }
            match name.as_str() {
                name if name == release.firecracker.member => {
                    verify(&bytes, release.firecracker.sha256)?;
                    firecracker = Some(bytes);
                }
                name if name == release.jailer.member => {
                    verify(&bytes, release.jailer.sha256)?;
                    jailer = Some(bytes);
                }
                _ => notices.push((name, bytes)),
            }
        }
        Ok(Self {
            firecracker: firecracker.ok_or_else(integrity)?,
            jailer: jailer.ok_or_else(integrity)?,
            notices,
        })
    }

    pub(crate) fn files(&self) -> Vec<(&str, &[u8], u32)> {
        let mut files = vec![
            ("firecracker", self.firecracker.as_slice(), 0o700),
            ("jailer", self.jailer.as_slice(), 0o700),
        ];
        files.extend(
            self.notices
                .iter()
                .map(|(name, bytes)| (name.as_str(), bytes.as_slice(), 0o600)),
        );
        files
    }
}

pub(crate) fn verify(bytes: &[u8], expected: &str) -> Result<()> {
    if bytes.len() as u64 > LIMIT || hex::encode(Sha256::digest(bytes)) != expected {
        return Err(integrity());
    }
    Ok(())
}

fn integrity() -> Error {
    repair(
        "Firecracker release integrity",
        "Retry the pinned release download from GitHub.",
    )
}
