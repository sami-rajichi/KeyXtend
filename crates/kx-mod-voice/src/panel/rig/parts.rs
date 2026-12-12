//! The rig's stand-in hardware: a drive, the processor, a card and a file the folder scan finds.

use kx_module_api::Redacted;
use kx_module_api::ports::{CardId, Device, DeviceKind, Drive, Memory, ModelFile};
use kx_test_support::paths::native_path;

/// A fixed drive at `root`, written for Windows, with `free` bytes free.
pub(crate) fn drive(root: &str, free: u64) -> Drive {
    Drive {
        root: Redacted::new(native_path(root)),
        name: Redacted::new(root.trim_end_matches('\\').to_owned()),
        free,
    }
}

/// The processor with 6 real cores and `total_mb` of memory.
pub(crate) fn cpu(total_mb: u32) -> Device {
    Device {
        kind: DeviceKind::Cpu,
        name: "CPU".into(),
        memory: Memory {
            total_mb,
            free_mb: total_mb / 2,
        },
        driver: String::new(),
        cores: 6,
        built_in: false,
    }
}

/// A card `Vulkan0` with `free_mb` free under driver `1.0`.
pub(crate) fn card(free_mb: u32) -> Device {
    Device {
        kind: DeviceKind::Card(CardId::new("Vulkan0").unwrap()),
        name: "Card".into(),
        memory: Memory {
            total_mb: 8_192,
            free_mb,
        },
        driver: "1.0".into(),
        cores: 0,
        built_in: false,
    }
}

/// A file the folder scan finds.
pub(crate) fn model_file(name: &str, bytes: u64) -> ModelFile {
    ModelFile {
        name: Redacted::new(name.to_owned()),
        bytes,
    }
}
