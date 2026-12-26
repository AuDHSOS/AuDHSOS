// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 Manuel Baesler and contributors

//! The policy tables: which crates exist, what they may depend on, where
//! `unsafe` is allowed and how much, which files need the SPDX header, the
//! coverage thresholds, and the fuzz targets.

/// What kind of crate this is under the safety policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// Logic crate: `#![forbid(unsafe_code)]`, no assembly.
    Logic,
    /// Adapter crate: `unsafe` and inline assembly within a budget.
    Adapter {
        /// Maximum number of `unsafe` sites (blocks, functions, impls, traits).
        unsafe_budget: u32,
        /// Maximum number of `asm!` and `naked_asm!` sites.
        asm_budget: u32,
    },
    /// Host tool or test support: `#![forbid(unsafe_code)]`, no assembly.
    Host,
}

/// What a crate is built and tested for. A `Host` crate runs its tests on
/// the host; being `no_std`, it still compiles for every target. The other
/// crates are built only for their target and tested in QEMU.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    /// Built and tested on the host.
    Host,
    /// Built for `x86_64-unknown-none`.
    X86_64None,
    /// Built for `x86_64-unknown-uefi`.
    X86_64Uefi,
}

impl Target {
    /// Every target that is not the host, in a fixed order.
    pub(crate) const CROSS: [Target; 2] = [Target::X86_64None, Target::X86_64Uefi];

    /// The target triple, or `None` for the host.
    pub(crate) const fn triple(self) -> Option<&'static str> {
        match self {
            Target::Host => None,
            Target::X86_64None => Some("x86_64-unknown-none"),
            Target::X86_64Uefi => Some("x86_64-unknown-uefi"),
        }
    }
}

/// One workspace crate.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Crate {
    /// Package name.
    pub(crate) name: &'static str,
    /// Path relative to the workspace root.
    pub(crate) path: &'static str,
    /// Safety kind.
    pub(crate) kind: Kind,
    /// Workspace crates it may depend on (normal and build dependencies).
    pub(crate) deps: &'static [&'static str],
    /// Whether the coverage thresholds apply.
    pub(crate) coverage_gate: bool,
    /// What the crate is built and tested for.
    pub(crate) target: Target,
}

/// Every workspace crate, in layer order.
pub(crate) const CRATES: &[Crate] = &[
    Crate {
        name: "text-core",
        path: "crates/text-core",
        kind: Kind::Logic,
        deps: &[],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "text-raster",
        path: "crates/text-raster",
        kind: Kind::Logic,
        deps: &["text-core"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "audhsos-timer-queue",
        path: "crates/timer-queue",
        kind: Kind::Logic,
        deps: &[],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "audhsos-regex-bt",
        path: "crates/regex-bt",
        kind: Kind::Logic,
        deps: &["audhsos-regex"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "audhsos-utf16",
        path: "crates/utf16",
        kind: Kind::Logic,
        deps: &[],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "audhsos-math",
        path: "crates/math",
        kind: Kind::Logic,
        deps: &[],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "audhsos-json",
        path: "crates/json",
        kind: Kind::Logic,
        deps: &[],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "audhsos-event-target",
        path: "crates/event-target",
        kind: Kind::Logic,
        deps: &[],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "audhsos-regex",
        path: "crates/regex",
        kind: Kind::Logic,
        deps: &["test-support"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "jrs",
        path: "crates/jrs",
        kind: Kind::Logic,
        deps: &[
            "test-support",
            "audhsos-regex",
            "audhsos-event-target",
            "audhsos-timer-queue",
            "audhsos-json",
            "audhsos-math",
            "audhsos-utf16",
        ],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "jrs-cli",
        path: "crates/tools/jrs",
        kind: Kind::Host,
        deps: &["jrs", "doc-html"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "audhsos-abi",
        path: "crates/abi",
        kind: Kind::Logic,
        deps: &["test-support"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "audhsos-time",
        path: "crates/time",
        kind: Kind::Logic,
        deps: &["test-support"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "audhsos-encoding",
        path: "crates/encoding",
        kind: Kind::Logic,
        deps: &["test-support"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "audhsos-deflate",
        path: "crates/deflate",
        kind: Kind::Logic,
        deps: &[],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "audhsos-collections",
        path: "crates/collections",
        kind: Kind::Logic,
        deps: &["test-support"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "crypto-ct",
        path: "crates/crypto/ct",
        kind: Kind::Logic,
        deps: &["test-support"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "crypto-hash",
        path: "crates/crypto/hash",
        kind: Kind::Logic,
        deps: &["crypto-ct", "test-support"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "crypto-aead",
        path: "crates/crypto/aead",
        kind: Kind::Logic,
        deps: &["crypto-ct", "test-support"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "crypto-bignum",
        path: "crates/crypto/bignum",
        kind: Kind::Logic,
        deps: &["crypto-ct", "test-support"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "crypto-ec",
        path: "crates/crypto/ec",
        kind: Kind::Logic,
        deps: &["crypto-bignum", "crypto-ct", "crypto-hash", "test-support"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "crypto-dh",
        path: "crates/crypto/dh",
        kind: Kind::Logic,
        deps: &["crypto-bignum", "crypto-ct", "test-support"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "crypto-rng",
        path: "crates/crypto/rng",
        kind: Kind::Logic,
        deps: &["crypto-ct", "crypto-aead", "test-support"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "crypto-rsa",
        path: "crates/crypto/rsa",
        kind: Kind::Logic,
        deps: &["crypto-bignum", "crypto-ct", "crypto-hash", "test-support"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "audhsos-der",
        path: "crates/net/der",
        kind: Kind::Logic,
        deps: &["audhsos-time", "test-support"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "audhsos-x509",
        path: "crates/net/x509",
        kind: Kind::Logic,
        deps: &[
            "audhsos-der",
            "audhsos-time",
            "crypto-ec",
            "crypto-hash",
            "crypto-rsa",
            "test-support",
        ],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "audhsos-ssh",
        path: "crates/net/ssh",
        kind: Kind::Logic,
        deps: &[
            "crypto-aead",
            "crypto-ct",
            "crypto-dh",
            "crypto-ec",
            "crypto-hash",
            "crypto-rng",
            "test-support",
        ],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "audhsos-tls",
        path: "crates/net/tls",
        kind: Kind::Logic,
        deps: &[
            "audhsos-der",
            "audhsos-time",
            "audhsos-x509",
            "crypto-aead",
            "crypto-ct",
            "crypto-ec",
            "crypto-hash",
            "crypto-rng",
            "test-support",
        ],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "net-wire",
        path: "crates/net/wire",
        kind: Kind::Logic,
        deps: &["test-support"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "net-eth",
        path: "crates/net/eth",
        kind: Kind::Logic,
        deps: &[
            "net-wire",
            "audhsos-time",
            "audhsos-collections",
            "test-support",
        ],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "net-ip",
        path: "crates/net/ip",
        kind: Kind::Logic,
        deps: &[
            "net-eth",
            "net-wire",
            "audhsos-time",
            "audhsos-collections",
            "test-support",
        ],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "net-ipv6",
        path: "crates/net/ipv6",
        kind: Kind::Logic,
        deps: &[
            "net-ip",
            "net-eth",
            "net-wire",
            "audhsos-time",
            "audhsos-collections",
            "test-support",
        ],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "net-udp",
        path: "crates/net/udp",
        kind: Kind::Logic,
        deps: &["net-wire", "crypto-rng", "test-support"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "net-tcp",
        path: "crates/net/tcp",
        kind: Kind::Logic,
        deps: &[
            "net-wire",
            "audhsos-time",
            "audhsos-collections",
            "crypto-rng",
            "test-support",
        ],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "net-dns",
        path: "crates/net/dns",
        kind: Kind::Logic,
        deps: &[
            "net-udp",
            "net-wire",
            "audhsos-time",
            "audhsos-collections",
            "crypto-rng",
            "test-support",
        ],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "net-dhcp",
        path: "crates/net/dhcp",
        kind: Kind::Logic,
        deps: &[
            "net-udp",
            "net-wire",
            "audhsos-time",
            "audhsos-collections",
            "crypto-rng",
            "test-support",
        ],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "net-http",
        path: "crates/net/http",
        kind: Kind::Logic,
        deps: &["net-wire", "test-support"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "net-https",
        path: "crates/net/https",
        kind: Kind::Logic,
        deps: &[
            "audhsos-time",
            "audhsos-tls",
            "audhsos-x509",
            "crypto-rng",
            "net-http",
            "net-wire",
        ],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "net-stack",
        path: "crates/net/stack",
        kind: Kind::Logic,
        deps: &[
            "net-dhcp",
            "net-dns",
            "net-tcp",
            "net-udp",
            "net-ipv6",
            "net-ip",
            "net-eth",
            "net-wire",
            "audhsos-time",
            "audhsos-collections",
            "crypto-rng",
            "test-support",
        ],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "audhsos-sync",
        path: "crates/sync",
        kind: Kind::Adapter {
            unsafe_budget: 4,
            asm_budget: 0,
        },
        deps: &[],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "audhsos-elf",
        path: "crates/elf",
        kind: Kind::Logic,
        deps: &["test-support"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "gfx",
        path: "crates/gfx",
        kind: Kind::Logic,
        deps: &["audhsos-abi", "test-support"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "audhsos-symbols",
        path: "crates/symbols",
        kind: Kind::Logic,
        deps: &["audhsos-elf", "test-support"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "audhsos-uefi",
        path: "crates/uefi",
        kind: Kind::Logic,
        deps: &["audhsos-abi", "audhsos-time"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "boot-uefi-x86_64",
        path: "crates/boot/uefi-x86_64",
        kind: Kind::Adapter {
            unsafe_budget: 41,
            asm_budget: 2,
        },
        deps: &[
            "audhsos-abi",
            "audhsos-elf",
            "audhsos-uefi",
            "kernel-hal-api",
            "kernel-mm",
            "kernel-types",
        ],
        coverage_gate: false,
        target: Target::X86_64Uefi,
    },
    Crate {
        name: "driver-uart16550",
        path: "crates/drivers/uart16550",
        kind: Kind::Logic,
        deps: &[],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "driver-i8042",
        path: "crates/drivers/i8042",
        kind: Kind::Logic,
        deps: &[],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "pci",
        path: "crates/pci",
        kind: Kind::Logic,
        deps: &["audhsos-abi", "test-support"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "virtio-queue",
        path: "crates/virtio/queue",
        kind: Kind::Logic,
        deps: &["audhsos-collections", "test-support"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "fs-fat",
        path: "crates/fs/fat",
        kind: Kind::Logic,
        deps: &["audhsos-time", "test-support"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "driver-virtio-blk",
        path: "crates/drivers/virtio-blk",
        kind: Kind::Logic,
        deps: &["virtio-queue", "test-support"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "driver-virtio-net",
        path: "crates/drivers/virtio-net",
        kind: Kind::Logic,
        deps: &["virtio-queue", "test-support"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "fs-gpt",
        path: "crates/fs/gpt",
        kind: Kind::Logic,
        deps: &["fs-fat", "test-support"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "kernel-x86-tables",
        path: "crates/kernel/x86-tables",
        kind: Kind::Logic,
        deps: &[],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "kernel-types",
        path: "crates/kernel/types",
        kind: Kind::Logic,
        deps: &["audhsos-abi", "test-support"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "kernel-acpi",
        path: "crates/kernel/acpi",
        kind: Kind::Logic,
        deps: &["audhsos-abi", "kernel-types"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "kernel-hal-api",
        path: "crates/kernel/hal-api",
        kind: Kind::Logic,
        deps: &["audhsos-abi", "kernel-types"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "kernel-objects",
        path: "crates/kernel/objects",
        kind: Kind::Logic,
        deps: &["kernel-types", "kernel-mm", "audhsos-abi", "test-support"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "kernel-sched",
        path: "crates/kernel/sched",
        kind: Kind::Logic,
        deps: &["kernel-objects", "kernel-types", "audhsos-abi"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "kernel-ipc",
        path: "crates/kernel/ipc",
        kind: Kind::Logic,
        deps: &[
            "kernel-objects",
            "kernel-sched",
            "kernel-types",
            "audhsos-abi",
            "test-support",
        ],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "kernel-syscall",
        path: "crates/kernel/syscall",
        kind: Kind::Logic,
        deps: &[
            "kernel-ipc",
            "kernel-objects",
            "kernel-sched",
            "kernel-mm",
            "kernel-types",
            "audhsos-abi",
        ],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "kernel-mm",
        path: "crates/kernel/mm",
        kind: Kind::Logic,
        deps: &[
            "kernel-types",
            "kernel-hal-api",
            "audhsos-abi",
            "test-support",
        ],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "kernel-core",
        path: "crates/kernel/core",
        kind: Kind::Logic,
        deps: &[
            "audhsos-elf",
            "kernel-types",
            "kernel-hal-api",
            "kernel-mm",
            "kernel-objects",
            "kernel-sched",
            "kernel-syscall",
            "audhsos-abi",
            "audhsos-sync",
        ],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "kernel-hal-x86_64",
        path: "crates/kernel/hal-x86_64",
        // The two sites and two `asm!` of `random_bytes` raised this from
        // 145 and 28 (D-132). Reading the `MCFG` table raised it again, by
        // the unsafe function that finds it, the window borrow inside it,
        // and the call at the entry (Phase 13).
        kind: Kind::Adapter {
            // D-192: per-processor tables, startup trampoline and PIT delays.
            // D-194: four `unsafe fn` and one call.
            // D-195: the `sgdt` wrapper.
            unsafe_budget: 180,
            asm_budget: 32,
        },
        deps: &[
            "kernel-acpi",
            "kernel-hal-api",
            "kernel-types",
            "audhsos-abi",
            "audhsos-sync",
            "driver-uart16550",
            "kernel-x86-tables",
            "kernel-mm",
            "kernel-test-harness",
        ],
        coverage_gate: false,
        target: Target::X86_64None,
    },
    Crate {
        name: "audhsos-kernel",
        path: "crates/kernel/bin",
        kind: Kind::Adapter {
            // D-192: AP startup and the shared atomic-page acceptance test.
            // D-194: nine `unsafe` blocks, eight around its new `unsafe fn`.
            unsafe_budget: 49,
            asm_budget: 0,
        },
        deps: &[
            "kernel-core",
            "kernel-hal-api",
            "kernel-hal-x86_64",
            "kernel-ipc",
            "kernel-mm",
            "kernel-objects",
            "kernel-sched",
            "kernel-syscall",
            "kernel-types",
            "audhsos-abi",
            "audhsos-sync",
        ],
        coverage_gate: false,
        target: Target::X86_64None,
    },
    Crate {
        name: "user-rt",
        path: "crates/user/rt",
        kind: Kind::Logic,
        deps: &["audhsos-abi", "audhsos-collections", "test-support"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "user-proto",
        path: "crates/user/proto",
        kind: Kind::Logic,
        deps: &["audhsos-abi", "driver-i8042", "gfx", "net-wire", "user-rt"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "user-loader",
        path: "crates/user/loader",
        kind: Kind::Logic,
        deps: &["audhsos-abi", "audhsos-elf", "test-support"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "server-console",
        path: "crates/user/servers/console",
        kind: Kind::Logic,
        deps: &["audhsos-collections", "driver-uart16550"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "server-memory",
        path: "crates/user/servers/memory",
        kind: Kind::Logic,
        deps: &["audhsos-abi", "audhsos-collections", "test-support"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "server-name",
        path: "crates/user/servers/name",
        kind: Kind::Logic,
        deps: &["audhsos-abi", "audhsos-collections", "user-proto"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "server-display",
        path: "crates/user/servers/display",
        kind: Kind::Logic,
        deps: &["audhsos-abi", "audhsos-collections", "gfx", "user-proto"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "server-fs",
        path: "crates/user/servers/fs",
        kind: Kind::Logic,
        deps: &[
            "audhsos-abi",
            "audhsos-time",
            "fs-fat",
            "fs-gpt",
            "user-proto",
            "test-support",
        ],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "server-net",
        path: "crates/user/servers/net",
        kind: Kind::Logic,
        deps: &[
            "audhsos-abi",
            "audhsos-time",
            "crypto-rng",
            "net-dhcp",
            "net-dns",
            "net-eth",
            "net-ip",
            "net-stack",
            "net-tcp",
            "net-udp",
            "net-wire",
            "user-proto",
        ],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "server-input",
        path: "crates/user/servers/input",
        kind: Kind::Logic,
        deps: &[
            "audhsos-abi",
            "audhsos-collections",
            "driver-i8042",
            "user-proto",
        ],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "app-canvas",
        path: "crates/user/apps/canvas",
        kind: Kind::Logic,
        deps: &["gfx", "user-proto"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "user-sys-x86_64",
        path: "crates/user/sys-x86_64",
        // The eight accessors of `mmio.rs`, the unsafe constructor they
        // rest on, and the safe one over a slice raised this from 21
        // (Phase 13, 13.7). `stop`, the `ud2` of the panic handler, takes
        // the site of the removed sub-window and the second `asm!` (D-193).
        kind: Kind::Adapter {
            unsafe_budget: 32,
            asm_budget: 2,
        },
        deps: &["audhsos-abi", "user-rt"],
        coverage_gate: false,
        target: Target::X86_64None,
    },
    Crate {
        name: "user-test-programs",
        path: "crates/user/test-programs",
        // Three programs of Phase 12 raised this from 78: every call a
        // program makes is a site, as it is in every other program here.
        // `entry_registers` raised it by seven and the assembly by one: it
        // carries its own naked entry point, because a compiled one may
        // overwrite a register before its first statement runs.
        kind: Kind::Adapter {
            // D-192: concurrent atomic-counter user program.
            unsafe_budget: 114,
            asm_budget: 2,
        },
        deps: &["audhsos-abi", "user-rt", "user-sys-x86_64"],
        coverage_gate: false,
        target: Target::X86_64None,
    },
    Crate {
        name: "user-programs",
        path: "crates/user/programs",
        // The bytes of the mapping `app-lspci` walks the bus through raised
        // this from 33 (Phase 13). The mappings of the disk track raised it
        // from 34 to 40, named one by one in D2 of
        // `docs/15-the-disk-on-the-machine.md`. Phase 14 added the socket
        // page of `Mapping`, which is one site more, and `socket::Stream`
        // one more again — the reference into the rings that the two
        // programs of the network used to take each for itself. `Dma`
        // over a raw pointer, for volatile reads of device-written bytes
        // (issue 295), added five sites and its tests three.
        kind: Kind::Adapter {
            unsafe_budget: 51,
            asm_budget: 0,
        },
        deps: &[
            "app-canvas",
            "audhsos-abi",
            "audhsos-collections",
            "audhsos-time",
            "driver-i8042",
            "driver-uart16550",
            "driver-virtio-blk",
            "fs-fat",
            "gfx",
            "pci",
            "server-console",
            "server-display",
            "server-fs",
            "server-input",
            "server-memory",
            "server-name",
            "user-loader",
            "user-proto",
            "user-rt",
            "user-sys-x86_64",
            "virtio-queue",
        ],
        coverage_gate: false,
        target: Target::X86_64None,
    },
    // The four programs of the network are a package of their own, because
    // a binary of this workspace names every dependency of its package and
    // the stack under them is megabytes of an image every other
    // program is read out of one message at a time (D-144).
    Crate {
        name: "user-net-programs",
        path: "crates/user/net-programs",
        // The server maps registers and pages, starts two threads, and
        // builds the DMA region. The DMA adapter uses volatile access to
        // device-written rings and frames and makes exclusive slices only
        // for driver-written regions. The three client programs use none.
        kind: Kind::Adapter {
            unsafe_budget: 23,
            asm_budget: 0,
        },
        deps: &[
            "audhsos-abi",
            "audhsos-encoding",
            "audhsos-ssh",
            "audhsos-time",
            "audhsos-x509",
            "crypto-rng",
            "driver-virtio-net",
            "net-http",
            "net-stack",
            "net-wire",
            "server-net",
            "user-programs",
            "user-proto",
            "user-rt",
            "user-sys-x86_64",
            "virtio-queue",
        ],
        coverage_gate: false,
        target: Target::X86_64None,
    },
    Crate {
        name: "kernel-test-harness",
        path: "crates/kernel/test-harness",
        kind: Kind::Logic,
        deps: &["kernel-hal-api"],
        coverage_gate: true,
        target: Target::Host,
    },
    // The fuzzing engine. Its `unsafe` is the boundary to the coverage
    // instrumentation and nothing else: the twelve callbacks the compiler
    // emits calls to, each of which is an unsafe attribute and some of
    // which are unsafe functions, and the handful of blocks that turn the
    // ranges the linker placed into slices. Everything above that, the
    // mutator, the corpus, and the loop, is safe code, and so is every
    // fuzz target. The budget counts the tests as well, which is most of
    // it: they call the callbacks the way a compiled target would.
    Crate {
        name: "fuzz-support",
        path: "crates/support/fuzz",
        kind: Kind::Adapter {
            unsafe_budget: 41,
            asm_budget: 0,
        },
        deps: &[],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "test-support",
        path: "crates/support/testing",
        kind: Kind::Host,
        deps: &[],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "doc-markdown",
        path: "crates/tools/markdown",
        kind: Kind::Host,
        deps: &[],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "doc-html",
        path: "crates/tools/html",
        kind: Kind::Host,
        deps: &["doc-markdown"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "doc-pdf",
        path: "crates/tools/pdf",
        kind: Kind::Host,
        deps: &["audhsos-deflate"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "doc-svg",
        path: "crates/tools/svg",
        kind: Kind::Host,
        deps: &["doc-html", "doc-pdf"],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "docpdf",
        path: "crates/tools/docpdf",
        kind: Kind::Host,
        deps: &["doc-html", "doc-markdown", "doc-pdf", "doc-svg"],
        coverage_gate: false,
        target: Target::Host,
    },
    Crate {
        name: "membench",
        path: "crates/tools/membench",
        kind: Kind::Host,
        deps: &[],
        coverage_gate: false,
        target: Target::Host,
    },
    Crate {
        // A throwaway rasterizer that makes `text-core`'s numbers visible.
        name: "text-demo",
        path: "crates/text-demo",
        kind: Kind::Host,
        deps: &["text-core"],
        coverage_gate: false,
        target: Target::Host,
    },
    Crate {
        name: "norec",
        path: "crates/tools/norec",
        kind: Kind::Host,
        deps: &[],
        coverage_gate: true,
        target: Target::Host,
    },
    Crate {
        name: "xtask",
        path: "crates/tools/xtask",
        kind: Kind::Host,
        deps: &[
            "app-canvas",
            "audhsos-abi",
            "audhsos-elf",
            "audhsos-encoding",
            "audhsos-symbols",
            "audhsos-time",
            "audhsos-tls",
            "audhsos-x509",
            "crypto-hash",
            "crypto-rng",
            "driver-i8042",
            "fs-fat",
            "fs-gpt",
            "gfx",
            "kernel-test-harness",
            "server-display",
            "user-loader",
        ],
        coverage_gate: false,
        target: Target::Host,
    },
];

/// The features that hold test data, doubles, and signers for test keys.
/// A product build has none of them (document 5, section 5.4).
pub(crate) const TEST_FEATURES: &[&str] = &[
    "test-certificates",
    "test-doubles",
    "test-server",
    "test-signing",
    "test-strategies",
];

/// The one crate whose ordinary dependencies may enable [`TEST_FEATURES`]:
/// it runs on the host and serves the tests.
pub(crate) const TEST_FEATURE_USER: &str = "xtask";

/// Crates every workspace crate may use as a dev-dependency.
pub(crate) const DEV_DEPENDENCIES: &[&str] = &["test-support"];

/// A crate whose host-executable `unsafe` runs under Miri, and the tests
/// that reach that `unsafe`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct MiriTarget {
    /// The crate.
    pub(crate) name: &'static str,
    /// What libtest selects by: a test whose name begins with one of these
    /// runs. An empty list runs every test of the crate.
    pub(crate) filters: &'static [&'static str],
}

/// What Miri runs. Miri interprets MIR instead of executing machine code,
/// so it costs one to two orders of magnitude more than the same test on
/// the host, and it is worth that only where it checks something no other
/// step can: the aliasing and the provenance of the `unsafe` an adapter
/// crate can execute on the host. Logic that happens to live in the same
/// crate is covered by `test --host` and by `coverage`, and running it
/// under Miri buys nothing.
///
/// A crate with no filters runs whole, which is right where every test
/// reaches the `unsafe`: `audhsos-sync` is two `unsafe` sites and the cell
/// around them. `fuzz-support` is the other case — its `unsafe` is the
/// counter registry of `counters.rs` and the sanitizer callbacks of
/// `sancov.rs`, and the mutators, the corpus, the pool, the dictionary,
/// the options, and the generator around them are safe Rust. The filters
/// name the module that tests each of those two files, and nothing else.
///
/// The line is where the `unsafe` is written, not where it is reached.
/// `tests::mutate` reaches the same global through `sancov::with_trace`,
/// which `tests::sancov` tests directly, and it does so over forty
/// thousand mutation rounds: interpreting those checks one dereference no
/// better than the one round that `tests::sancov` already interprets, and
/// it cost more than the whole rest of the step. The tests of
/// `tests::engine` that touch the registry are `#[cfg_attr(miri, ignore)]`
/// already, because Miri runs without a file system.
///
/// [`crate::unsafe_budget::miri_gaps`] holds the list to that promise: a
/// product file with `unsafe` whose module no filter names is a violation
/// of the `miri` step, so `unsafe` cannot appear in a new module and
/// quietly fall out of Miri's reach.
pub(crate) const MIRI_TARGETS: &[MiriTarget] = &[
    MiriTarget {
        name: "audhsos-sync",
        filters: &[],
    },
    MiriTarget {
        name: "fuzz-support",
        filters: &["tests::counters::", "tests::sancov::"],
    },
];

/// The two header lines every source file starts with (comment syntax
/// added per file type).
pub(crate) const SPDX_HEADER: [&str; 2] = [
    "SPDX-License-Identifier: AGPL-3.0-only",
    "Copyright (C) 2026 Manuel Baesler and contributors",
];

/// The header of a file that is in part a port of foreign source.
///
/// The project is `AGPL-3.0-only`, and one-way compatible with the licence
/// of what is ported here: LLVM's libFuzzer, which is Apache-2.0 with the
/// LLVM exception. A port is a derived work, so the files that carry one
/// name both licences and both sets of authors, and `NOTICE` at the root
/// carries the full text of the notice they refer to.
pub(crate) const PORTED_HEADER: [&str; 4] = [
    "SPDX-License-Identifier: AGPL-3.0-only AND Apache-2.0 WITH LLVM-exception",
    "Copyright (C) 2026 Manuel Baesler and contributors",
    "Copyright (C) the LLVM Project contributors, under Apache-2.0 WITH LLVM-exception",
    "Ported from LLVM's libFuzzer; see NOTICE at the root of this repository.",
];

/// The files that carry [`PORTED_HEADER`] instead of [`SPDX_HEADER`],
/// relative to the root and with `/` as the separator. Every one of them
/// is part of the fuzzing engine, which follows libFuzzer closely enough
/// that calling it anything but a port would be wrong.
pub(crate) const PORTED_FILES: &[&str] = &[
    "crates/support/fuzz/src/counters.rs",
    "crates/support/fuzz/src/dictionary.rs",
    "crates/support/fuzz/src/engine.rs",
    "crates/support/fuzz/src/feature.rs",
    "crates/support/fuzz/src/mutate.rs",
    "crates/support/fuzz/src/options.rs",
    "crates/support/fuzz/src/pool.rs",
    "crates/support/fuzz/src/sancov.rs",
];

/// Generated UCD tables retain Unicode's data license beside the Rust source license.
pub(crate) const UNICODE_HEADER: [&str; 4] = [
    "SPDX-License-Identifier: AGPL-3.0-only AND Unicode-3.0",
    "Copyright (C) 2026 Manuel Baesler and contributors",
    "Copyright © 2026 Unicode, Inc.",
    "Generated from Unicode data; see LICENSE.txt in this directory.",
];
pub(crate) const UNICODE_TABLE_FILE: &str = "crates/text-core/src/unicode/generated.rs";

/// File extensions that carry the header, with their comment prefix.
pub(crate) const HEADER_FILE_TYPES: &[(&str, &str)] = &[
    ("rs", "//"),
    ("toml", "#"),
    ("yml", "#"),
    ("yaml", "#"),
    ("sh", "#"),
];

/// Files that are generated and carry no header.
pub(crate) const HEADER_EXEMPT_FILES: &[&str] = &["Cargo.lock"];

/// Coverage thresholds in percent.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Thresholds {
    /// Minimum line coverage.
    pub(crate) lines: f64,
    /// Minimum branch coverage.
    pub(crate) branches: f64,
}

/// The thresholds for every gated crate.
pub(crate) const COVERAGE: Thresholds = Thresholds {
    lines: 91.0,
    branches: 86.0,
};

/// A fuzz target.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FuzzTarget {
    /// Name of the target crate under `fuzz/`.
    pub(crate) name: &'static str,
}

/// Every fuzz target. The name is the binary under `fuzz/` and the
/// directory of its corpus under `fuzz/corpus/`.
pub(crate) const FUZZ_TARGETS: &[FuzzTarget] = &[
    FuzzTarget { name: "text_font" },
    FuzzTarget {
        name: "timer_queue",
    },
    FuzzTarget {
        name: "event_target",
    },
    FuzzTarget { name: "regex_nfa" },
    FuzzTarget { name: "regex_bt" },
    FuzzTarget {
        name: "jrs_backend",
    },
    FuzzTarget { name: "jrs_source" },
    FuzzTarget { name: "json_codec" },
    FuzzTarget { name: "math_pow" },
    FuzzTarget {
        name: "utf16_search",
    },
    FuzzTarget {
        name: "boot_image_header",
    },
    FuzzTarget { name: "boot_info" },
    FuzzTarget { name: "der" },
    FuzzTarget { name: "elf" },
    FuzzTarget {
        name: "http_response",
    },
    FuzzTarget { name: "ipv4" },
    FuzzTarget { name: "ipv6" },
    FuzzTarget { name: "madt" },
    FuzzTarget { name: "mcfg" },
    FuzzTarget { name: "pci_config" },
    FuzzTarget {
        name: "mouse_packet",
    },
    FuzzTarget { name: "pem" },
    FuzzTarget { name: "rsa" },
    FuzzTarget { name: "scancode" },
    FuzzTarget {
        name: "ssh_handshake",
    },
    FuzzTarget { name: "ssh_packet" },
    FuzzTarget { name: "tar" },
    FuzzTarget {
        name: "dns_message",
    },
    FuzzTarget {
        name: "tcp_segment",
    },
    FuzzTarget {
        name: "tls_handshake",
    },
    FuzzTarget { name: "tls_record" },
    FuzzTarget {
        name: "virtio_net_rx",
    },
    FuzzTarget { name: "x509" },
];

/// An external conformance suite: a checkout this project measures itself
/// against, pinned to one revision. It is not a dependency — nothing in it
/// is compiled or linked, rule R8 is untouched — and it is not part of
/// this repository, so a run that needs it fetches it first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ExternalSuite {
    /// The name on the command line.
    pub(crate) name: &'static str,
    /// Where the checkout lives, relative to the workspace root.
    pub(crate) path: &'static str,
    /// The repository it comes from.
    pub(crate) url: &'static str,
    /// The revision that is pinned, as a full commit hash.
    pub(crate) revision: &'static str,
}

/// Every external suite. The revision here is the one
/// `docs/test-ext/README.md`, document 6 section 6.7 and the README of the
/// crate `jrs` name; moving it is a change to all four and to the numbers
/// that were measured under the old one.
pub(crate) const EXTERNAL_SUITES: &[ExternalSuite] = &[ExternalSuite {
    name: "test262",
    path: "docs/test-ext/test262",
    url: "https://github.com/tc39/test262",
    revision: "419d3e0a2273ba01a3bfcbec423f2801425b8e93",
}];

/// Extensions of assembly files, which must not exist.
pub(crate) const ASSEMBLY_EXTENSIONS: &[&str] = &["S", "s", "asm"];

/// Directories the checks never descend into: what a build wrote, what
/// version control keeps, what is only kept to be read, and what an agent
/// writes. `research` holds source of other projects, which carries the
/// license headers of those projects and not this one; a check of this
/// project has no business in it. `.claude` holds the configuration of
/// the coding agent and, under `.claude/worktrees/`, whole further
/// checkouts of this repository: a file there is walked a second time and
/// judged by the path it has in the worktree, which is not the path the
/// tables of this policy name.
pub(crate) const EXCLUDED_DIRECTORIES: &[&str] = &["target", ".git", "research", ".claude"];

/// Every crate that is built for `target`.
pub(crate) fn crates_for(target: Target) -> Vec<&'static str> {
    CRATES
        .iter()
        .filter(|krate| krate.target == target)
        .map(|krate| krate.name)
        .collect()
}

/// Feature lists a cross crate builds with besides `--all-features`, each
/// under `--no-default-features`; the empty list is no feature at all
/// (issue #92).
pub(crate) const FEATURE_SETS: &[(&str, &str)] = &[
    ("kernel-hal-x86_64", ""),
    ("kernel-hal-x86_64", "debug-uart"),
    ("kernel-hal-x86_64", "test-exit"),
];

/// The crate with the given name.
pub(crate) fn find(name: &str) -> Option<&'static Crate> {
    CRATES.iter().find(|c| c.name == name)
}

/// The external suite with the given name.
pub(crate) fn find_suite(name: &str) -> Option<&'static ExternalSuite> {
    EXTERNAL_SUITES.iter().find(|suite| suite.name == name)
}
