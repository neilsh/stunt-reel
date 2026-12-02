//! The on-disk pipeline cache: the driver's compiled pipelines, kept between runs.
//!
//! One file per adapter, driver and shader set, under [`cache_dir`]. wgpu checks a loaded
//! file's header against the adapter (vendor and device) and the driver's pipeline-cache UUID,
//! so a stale or foreign file is dropped and the run starts an empty cache instead.

use std::path::{Path, PathBuf};
use std::{fs, io};

/// The environment variable that moves the cache directory, or turns the cache off with `off`.
pub(crate) const CACHE_DIR_VAR: &str = "STUNT_PIPELINE_CACHE";

/// Every shader the renderer compiles: a change to any starts a new cache file.
const SHADER_SOURCES: [&str; 5] = [
    include_str!("../shaders/mode13h.wgsl"),
    include_str!("../shaders/bars.wgsl"),
    include_str!("../shaders/shadow.wgsl"),
    include_str!("../shaders/labels.wgsl"),
    include_str!("../shaders/post.wgsl"),
];

/// A device's pipeline cache and the file it was loaded from and is saved to.
#[derive(Debug)]
pub(super) struct DiskPipelineCache {
    cache: wgpu::PipelineCache,
    path: PathBuf,
    prefix: String,
    loaded: Option<Vec<u8>>,
}

impl DiskPipelineCache {
    /// The cache for *device* on *adapter*, seeded from its file when one is there.
    ///
    /// `None` when the cache is off, the backend has no pipeline cache (anything but Vulkan),
    /// or *device* lacks [`wgpu::Features::PIPELINE_CACHE`].
    pub(super) fn open(adapter: &wgpu::Adapter, device: &wgpu::Device) -> Option<Self> {
        let dir = cache_dir()?;
        if !device.features().contains(wgpu::Features::PIPELINE_CACHE) {
            return None;
        }
        let (prefix, name) = file_name(&adapter.get_info())?;
        let path = dir.join(name);
        let loaded = match fs::read(&path) {
            Ok(data) => Some(data),
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(error) => {
                eprintln!(
                    "stunt-render: pipeline cache {} unreadable, starting empty: {error}",
                    path.display()
                );
                None
            }
        };
        #[expect(unsafe_code, reason = "wgpu marks loading cache data unsafe")]
        // SAFETY: the data is either absent or a file this module wrote from
        // `PipelineCache::get_data`. wgpu checks its header (adapter, driver UUID, length and
        // hash) and, with `fallback`, starts an empty cache for data it rejects.
        let cache = unsafe {
            device.create_pipeline_cache(&wgpu::PipelineCacheDescriptor {
                label: Some("stunt_pipeline_cache"),
                data: loaded.as_deref(),
                fallback: true,
            })
        };
        Some(Self {
            cache,
            path,
            prefix,
            loaded,
        })
    }

    /// The cache to name in every pipeline descriptor.
    pub(super) fn get(&self) -> &wgpu::PipelineCache {
        &self.cache
    }

    /// Writes the cache back when its data differs from what was loaded, and removes this
    /// adapter's files for other drivers or shader sets.
    ///
    /// The write goes through a temporary file and a rename, so concurrent runs never read a
    /// partial file.
    pub(super) fn save(&self) -> io::Result<()> {
        let Some(data) = self.cache.get_data() else {
            return Ok(());
        };
        if self.loaded.as_deref() == Some(data.as_slice()) {
            return Ok(());
        }
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir)?;
            remove_superseded(dir, &self.prefix, &self.path);
        }
        let temp = self
            .path
            .with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&temp, &data)?;
        fs::rename(&temp, &self.path).inspect_err(|_| {
            fs::remove_file(&temp).ok();
        })
    }

    /// [`Self::save`], reporting a failure on stderr: a cache that cannot be saved costs the
    /// next run its compile time, not its output.
    pub(super) fn save_or_warn(&self) {
        if let Err(error) = self.save() {
            eprintln!(
                "stunt-render: pipeline cache {} not saved: {error}",
                self.path.display()
            );
        }
    }
}

/// The cache directory: [`CACHE_DIR_VAR`] when set (`off` turns the cache off), else
/// `pipeline-cache/` beside the running executable, which for a cargo build is under `target/`.
fn cache_dir() -> Option<PathBuf> {
    match std::env::var_os(CACHE_DIR_VAR) {
        Some(value) if value == "off" => None,
        Some(value) if !value.is_empty() => Some(PathBuf::from(value)),
        _ => Some(
            std::env::current_exe()
                .ok()?
                .parent()?
                .join("pipeline-cache"),
        ),
    }
}

/// The file name for *info*'s adapter, its driver and the current shaders, and the prefix it
/// shares with the adapter's other files; `None` for a backend without a pipeline cache.
fn file_name(info: &wgpu::AdapterInfo) -> Option<(String, String)> {
    let prefix = format!("{}_", wgpu::util::pipeline_cache_key(info)?);
    let driver = fnv1a([info.driver.as_str(), info.driver_info.as_str()]);
    let shaders = fnv1a(SHADER_SOURCES);
    let name = format!("{prefix}{driver:016x}_{shaders:016x}.bin");
    Some((prefix, name))
}

/// Removes the files in *dir* that start with *prefix*, the adapter's key, other than
/// *current*: those of an older driver or shader set, which wgpu would reject or never use.
/// Errors are ignored; a file left behind costs only disk space.
fn remove_superseded(dir: &Path, prefix: &str, current: &Path) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for path in entries.flatten().map(|entry| entry.path()) {
        let superseded = path != current
            && path
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with(prefix) && name.ends_with(".bin"));
        if superseded {
            fs::remove_file(path).ok();
        }
    }
}

/// 64-bit FNV-1a over *parts*, each followed by a zero byte: stable across Rust releases,
/// unlike `DefaultHasher`.
fn fnv1a<'a>(parts: impl IntoIterator<Item = &'a str>) -> u64 {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    parts
        .into_iter()
        .flat_map(|part| part.bytes().chain([0]))
        .fold(OFFSET, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(PRIME)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vulkan_info(driver: &str) -> wgpu::AdapterInfo {
        wgpu::AdapterInfo {
            name: "llvmpipe".into(),
            vendor: 0x10005,
            device: 0,
            device_type: wgpu::DeviceType::Cpu,
            device_pci_bus_id: String::new(),
            driver: "llvmpipe".into(),
            driver_info: driver.into(),
            backend: wgpu::Backend::Vulkan,
            subgroup_min_size: 4,
            subgroup_max_size: 4,
            transient_saves_memory: None,
            limit_bucket: None,
        }
    }

    #[test]
    fn file_name_follows_the_driver_and_skips_other_backends() {
        let (prefix, old) = file_name(&vulkan_info("Mesa 25.2.8")).unwrap();
        let (_, new) = file_name(&vulkan_info("Mesa 25.3.0")).unwrap();
        assert_eq!(prefix, "wgpu_pipeline_cache_vulkan_65541_0_");
        assert!(old.starts_with(&prefix) && old.ends_with(".bin"));
        assert_ne!(old, new);
        let dx12 = wgpu::AdapterInfo {
            backend: wgpu::Backend::Dx12,
            ..vulkan_info("")
        };
        assert_eq!(file_name(&dx12), None);
    }

    #[test]
    fn fnv1a_matches_the_reference_and_separates_parts() {
        assert_eq!(fnv1a([]), 0xcbf2_9ce4_8422_2325);
        // The published FNV-1a 64 of "a", then the zero separator byte.
        assert_eq!(
            fnv1a(["a"]),
            0xaf63_dc4c_8601_ec8c_u64.wrapping_mul(0x0000_0100_0000_01b3)
        );
        assert_ne!(fnv1a(["ab", "c"]), fnv1a(["a", "bc"]));
    }

    #[test]
    fn save_replaces_the_adapters_other_files_only() {
        let dir = std::env::temp_dir().join(format!("stunt-pipeline-cache-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let prefix = "wgpu_pipeline_cache_vulkan_1_2_";
        let current = dir.join(format!("{prefix}aa_bb.bin"));
        for name in [
            format!("{prefix}aa_00.bin"),
            "wgpu_pipeline_cache_vulkan_1_23_aa_bb.bin".to_owned(),
            format!("{prefix}aa_bb.bin"),
        ] {
            fs::write(dir.join(name), b"x").unwrap();
        }
        remove_superseded(&dir, prefix, &current);
        let mut left: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        left.sort();
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!(
            left,
            [
                "wgpu_pipeline_cache_vulkan_1_23_aa_bb.bin".to_owned(),
                format!("{prefix}aa_bb.bin"),
            ]
        );
    }
}
