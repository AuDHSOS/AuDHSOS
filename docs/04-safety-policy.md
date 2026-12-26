# 4. Safety Policy

This document defines where `unsafe` code and inline assembly may exist,
how everything else stays safe, and how the rules are enforced by tooling.

## 4.1 The limit

A kernel cannot be written with zero `unsafe`: loading a page-table root,
switching stacks, acknowledging an interrupt, calling firmware, and reading a
device register are operations the Rust language can only express as
`unsafe`. The requirement "fully without unsafe memory" is implemented as:

1. Zero `unsafe` in every crate that contains logic, data structures, or
   policy. This includes all of memory management, the ELF parser, the UART
   register logic, and the UEFI structure definitions.
2. `unsafe` only in adapter crates whose sole job is to turn typed,
   validated values into hardware or firmware operations.
3. Every `unsafe` block is documented, counted, budgeted, reviewed, and where
   the host can execute it, run under Miri.

## 4.2 Definitions

- **Unsafe code**: any `unsafe` block, `unsafe fn` body, `unsafe impl`, or
  `unsafe trait`.
- **Assembly**: `asm!`, `naked_asm!`, `global_asm!`, `.S` or `.s` files,
  and build scripts that invoke an assembler.
- **Adapter crate**: a crate on the allowlist in 4.3.
- **Logic crate**: every other crate in the workspace.

## 4.3 Allowlist

| Crate | Content that needs `unsafe` | Assembly |
|-------|-----------------------------|----------|
| `kernel-hal-x86_64` | privileged registers, descriptor table loading, physical memory through the window as page tables, as bytes, and as a slice over a range of frames, MMIO for the APICs, port I/O, boot information validation from a raw pointer, context switch, the entry point and the exception triggers of a kernel test image | privileged instruction wrappers, one naked function, the exceptions a test image raises |
| `audhsos-kernel` | the entry the loader jumps to, the panic handler, the reads of physical memory through the window during the memory bring-up, the interrupt bring-up and the instructions that turn interrupts on, the switch into a user thread and the pointer to its saved context, the buffer of a faulting or woken thread through the window, and the same in the test images the crate carries (D-55) | none |
| `boot-uefi-x86_64` | firmware calls through function pointers, firmware tables and protocol structures behind firmware pointers, the configuration table as a slice, file buffers, the kernel image, the boot information page, the memory map buffer, and page-table memory through the identity mapping, `CR3` write, kernel entry | `CR3` write, port write for the exit device, one naked function |
| `audhsos-sync` | `Global<T>` and `Preset<T>`: two `Sync` cells with a runtime borrow flag for kernel and userland global state, the first initialized once at run time, the second `const`-initialized so that a large value reaches the `.bss` without travelling over a stack (D-66) | none |
| `user-sys-x86_64` | the system call trap instruction, `_start`, the IPC buffer of the thread as a reference, the volatile reads and writes of a mapped device window and the two constructors of that window (D-113), the `ud2` of the panic handler (D-193) | two `asm!` statements: `int 0x80`, `ud2` |
| `user-test-programs` | what each program does on purpose: a privileged instruction, a read of a kernel address, a write where nothing is mapped, the volatile reads and writes of the page a program shares with the test, and the calls of `user-sys-x86_64` | one `asm!` statement: `hlt`, in the program whose point it is |
| `user-programs` | the binaries of the userland: the volatile reads and writes of the buffers a program shares with the kernel and with its children, and the calls of `user-sys-x86_64` (D-97) | none |
| `user-net-programs` | the same, for the two programs of the network: the register window of the device, the region it reads and writes, the memory the stack writes into, the socket pages both sides reach atomically, and the entry point of each of the server's two threads with the gate it adopts (D-144) | none |
| `fuzz-support` (host only) | the fuzzing engine's boundary to the coverage instrumentation: the callbacks the compiler emits calls to, and the blocks that turn the counter ranges the linker placed into slices (D-63) | none |

No other crate may contain `unsafe`. Adding a crate to this list requires a
new entry in the decision register.

## 4.4 Rules

| Rule | Statement | Enforced by |
|------|-----------|-------------|
| R1 | Every logic crate has `#![forbid(unsafe_code)]` at its root. | `cargo xtask check-layering` reads every crate root; workspace lint `unsafe_code = "deny"` as a second net |
| R2 | Adapter crates use `#![deny(unsafe_op_in_unsafe_fn)]`; every `unsafe` block is preceded by a `// SAFETY:` comment; one unsafe operation per block. | `clippy::undocumented_unsafe_blocks`, `clippy::multiple_unsafe_ops_per_block` at `deny` |
| R3 | No assembly files, no `global_asm!`, no assembler invoked from build scripts. | `cargo xtask check-layering` scans the tree |
| R4 | The number of `unsafe` blocks and `asm!` sites per adapter crate has a budget in the xtask policy table. Raising a budget requires a decision register entry referenced in the commit message. | `cargo xtask unsafe-budget` |
| R5 | Memory management logic (`kernel-mm`) contains neither `unsafe` nor assembly. The only hardware-touching operations are behind `FrameAccess`, `TlbControl`, and `activate`. | R1 plus the layering rule that `kernel-mm` may not depend on any adapter crate |
| R6 | The kernel never dereferences a user-supplied address. User data is reached only through IPC buffer frames that the kernel owns a reference to. | design of the system call interface; reviewed per system call |
| R7 | No panics on user-controllable paths. `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`, `unreachable!`, slice indexing, implicit arithmetic overflow, and `as` casts are denied by lint; each justified exception uses `#[expect(lint, reason = "...")]`. | `clippy::unwrap_used`, `clippy::expect_used`, `clippy::panic`, `clippy::todo`, `clippy::unimplemented`, `clippy::unreachable`, `clippy::indexing_slicing`, `clippy::arithmetic_side_effects`, `clippy::as_conversions` at `deny` |
| R8 | No external code. `Cargo.lock` lists only workspace members. No `[dependencies]`, `[dev-dependencies]`, or `[build-dependencies]` entry points outside the workspace. No external Cargo subcommand is used by the xtask or CI. | `cargo xtask check-deps` parses `Cargo.lock` and every manifest |
| R9 | Unsafe code that can run on the host (`audhsos-sync`, `fuzz-support`) runs under Miri in CI: the tests of the modules that hold that `unsafe`, and not the safe logic around them (D-76). | `cargo xtask miri`, whose list of modules is checked against the files that hold `unsafe` |
| R10 | A change touching an adapter crate needs a review with the checklist in 4.9. | pull request template |
| R11 | An `asm!` block that runs `cli` or `sti` does not declare `nomem`. `nomem` lets the compiler cache a global in a register across the block and move a load or a store to the other side of it, so a store an interrupt guard was meant to cover reaches memory where a handler sees it. | `cargo xtask lint` reads the Rust files of every adapter crate, which are the only crates that may carry assembly (R3) |

R7's lint enforcement excludes the throwaway `text-demo` crate, which does not
inherit workspace lints; [section 5.4](05-code-organization.md#54-workspace-configuration)
records the exception.

## 4.5 Inline assembly inventory

Every site runs one instruction group unless marked as a naked function.
The xtask policy table holds the machine-readable form.

| Crate | Site | Instructions |
|-------|------|--------------|
| `kernel-hal-x86_64` | interrupt disable, enable, halt | `cli`, `sti`, `hlt`; the `cli` and `sti` blocks declare no `nomem`, so each is a full compiler barrier (R11) |
| `kernel-hal-x86_64` | read and write `CR3`, read `CR2` | `mov` from and to control registers |
| `kernel-hal-x86_64` | flush one page | `invlpg` |
| `kernel-hal-x86_64` | descriptor table loading | `lgdt`, `lidt`, `ltr` |
| `kernel-hal-x86_64` | segment register reload after `lgdt` | `mov` to data segment registers, far return for `CS` |
| `kernel-hal-x86_64` | flags register | `pushfq`, `pop` |
| `kernel-hal-x86_64` | model-specific registers | `rdmsr`, `wrmsr` |
| `kernel-hal-x86_64` | time-stamp counter | `rdtsc` |
| `kernel-hal-x86_64` | port I/O, byte, word, and double word | `in`, `out` |
| `kernel-hal-x86_64` | feature query and entropy source (D-132) | `cpuid` with `rbx` saved and restored; `rdseed`, `setc` |
| `kernel-hal-x86_64` | context switch (naked function) | save callee-saved registers, swap stack pointer, restore, return |
| `kernel-hal-x86_64` | application processor startup (naked function, `startup::trampoline`, D-192) | 16-bit: `cli`, `cld`, `mov` of `CS` to `DS`, `movzx`, `shl`, `lgdt`, `mov` to and from `CR0` and `CR4`, `mov` to `CR3`, `rdmsr` and `wrmsr` of `EFER`, far `jmp` into long mode; 64-bit: `mov` to data segment registers and the stack pointer, `jmp` to the entry |
| `kernel-hal-x86_64` | entry into user mode (naked function) | `xor` of every general register but the one that carries the buffer address, then `iretq` through the frame the kernel wrote onto a fresh kernel stack |
| `kernel-hal-x86_64` | the exceptions a test image raises and the vectors it raises from software (`testing`, features `debug-uart` and `test-exit`) | `int3`, `ud2`, `div` by zero, `mov` of a selector beyond the table into a segment register, `int` with the vector as an inline constant |
| `boot-uefi-x86_64` | kernel entry (naked function) | disable interrupts, write `CR3`, load stack pointer, jump |
| `boot-uefi-x86_64` | exit device on loader failure | `out` |
| `user-sys-x86_64` | system call trap | `int 0x80` |
| `user-sys-x86_64` | stop of a panicking thread (`stop`, D-193) | `ud2` |
| `user-test-programs` | the privileged instruction a user thread may not run (`hlt_in_user`) | `hlt` |
| `user-test-programs` | the entry point that reports the registers a thread started with (`entry_registers`, naked function) | `push` of every general register but the one that carries the buffer address, `sub` of the stack pointer, then `call` |

Interrupt and exception entry use the `x86-interrupt` ABI, which the
compiler implements. System call entry is an interrupt vector and uses the
same ABI.

## 4.6 How the hard parts stay safe

| Part | Technique |
|------|-----------|
| Page tables | The walker is generic over `FrameAccess`, which returns `&mut PageTable` for a `PhysFrame`. The kernel adapter builds that reference from the physical window; the loader adapter builds it from the identity mapping; the test double from a `HashMap`. The walker never sees a pointer. |
| Physical memory window | `PhysicalWindow::frame_bytes_mut(frame) -> &mut [u8; 4096]` is the single conversion from a physical frame to a byte slice. The safety argument: the window maps all RAM, the frame is inside RAM by construction of `PhysFrame`, the kernel is single-threaded and non-preemptible, and callers hold the slice only inside one system call. The type is neither `Clone` nor `Copy`, because that method is safe and rests on the exclusive borrow of one window; a copy would be a second value with no borrow relation to the first, and safe code could hold two `&mut` over one frame. A compile-time assertion in the module fails if the type becomes `Copy`. Safe code reaches a second window only through the `unsafe` constructor, whose contract names the frames two windows may hand out. |
| Descriptor tables | GDT entries, IDT entries, and the TSS are `repr(C)` types built by safe bit packing that is unit-tested for layout on the host. Only the three load instructions are `unsafe`. |
| APIC register blocks | The register offsets and the encoding of a redirection entry live in `kernel-x86-tables`, unit-tested against the specification values. The adapter reaches the block through the physical window and uses one volatile read or one volatile write per `unsafe` block. The window the loader builds covers memory; the kernel maps the two apertures itself, uncached, at the address the window rule gives them. |
| ACPI tables and UEFI structures | The adapters hand table bytes to safe parsers as `&[u8]`: `kernel-acpi` for the root pointer, the table headers, the root table, and the MADT. No range is read before it has been checked against the memory the firmware reported. `audhsos-uefi` defines structure layouts only; the loader performs the calls. |
| Kernel stacks and thread entry | The initial user context is a sequence of `u64` values written into a `&mut [u64]` slice of the thread's kernel stack. The adapter only sets the stack pointer. |
| Object storage | Typed pools with generation-checked ids replace reference-counted pointers. Intrusive queues use indices. |
| Allocators | The frame allocator and the userland heap allocator compute offsets and never hold a pointer. The `GlobalAlloc` adapter that would turn an offset into one is not built: no program of this system uses `alloc` (D-89). |
| Global state | `audhsos-sync::Global<T>` holds the kernel state. Access requires the interrupt guard in the kernel (`kernel-hal-x86_64::instructions::InterruptGuard`), because a handler that found the cell busy would return without acknowledging and the local APIC would deliver nothing after that; a second concurrent borrow is detected by a flag and reported as a kernel bug. |
| User memory | Never dereferenced (R6). |
| Cryptographic secrets | The cryptography crates of document 11 are logic crates without `unsafe`. They branch and index on public values only, use no lookup tables in a primitive that sees a key, and hold key material in `Secret<N>`. The one thing safe Rust cannot promise is erasure: without `write_volatile` the `Drop` implementation overwrites and calls `black_box`, which is best effort. The limit is documented, not hidden. |

## 4.7 External code

There is none. The workspace depends on the Rust toolchain (`core`,
`alloc` for userland, `std` for host tools) and on QEMU with its bundled
UEFI firmware. Every parser, allocator, driver, lock, test generator, and
fuzz entry point is project code.

## 4.8 Enforcement summary

| Check | Command | Runs |
|-------|---------|------|
| Lints | `cargo xtask lint` (`rustfmt --check`, `clippy` with the workspace lint set, `deny(warnings)`, SPDX headers, the barrier options of R11) | every push |
| Layering, forbids, test features of product manifests, assembly files | `cargo xtask check-layering` | every push |
| External code | `cargo xtask check-deps` | every push |
| Unsafe budget | `cargo xtask unsafe-budget` | every push |
| Statics of the kernel in the `.bss` | `cargo xtask kernel-sections` over the section table of the built kernel | every push |
| Miri | `cargo xtask miri` over the tests of the `unsafe` modules of the host-executable adapter crates | every push |
| Host tests, property tests, model-based tests | `cargo xtask test --host` | every push |
| Coverage | `cargo xtask coverage` using `-C instrument-coverage` and the `llvm-profdata` and `llvm-cov` binaries of the toolchain | every push |
| Loader, kernel, and end-to-end tests | `cargo xtask test --qemu`, `cargo xtask test --e2e` | every push |
| Fuzzing | `cargo xtask fuzz --all --time 60` using `-Zsanitizer=fuzzer` from the toolchain | nightly schedule; findings become regression tests |

The commands are written as CI runs them. On the development machine each
one goes through the wrapper scripts of
[07 section 7.5](07-toolchain-and-environment.md#75-findings-about-the-development-machine):
`sh tools/xtask.sh lint` for a single check, `sh tools/xtask-check.sh` for
all of them.

## 4.9 Review checklist for adapter crates

1. Does the `SAFETY:` comment state every precondition and who guarantees it?
2. Could the operation be moved behind an existing trait instead of adding a
   new `unsafe` site?
3. Is the budget in the xtask policy table updated and the decision register
   entry referenced?
4. Is there a host test (with Miri where possible) or a QEMU test that
   exercises the new site, including its failure mode?
5. Does the change keep the trait crate architecture neutral?

## 4.10 Review checklist for cryptographic crates

The crates of document 11 contain no `unsafe`, so 4.9 does not apply to
them. They carry their own checklist, and each crate documents its answers
in the crate documentation.

1. Which functions receive a secret as an argument or hold one in their
   state?
2. For each of those: is every branch condition and every index a public
   value? A length, a protocol constant, and a certificate field are
   public; a key, a shared secret, a traffic secret, and plaintext are not.
3. Does any primitive that sees a key contain a lookup table? It must not.
4. Is every comparison of secret bytes `ct_eq` rather than `==`?
5. Does a failing authentication leave the output buffer without
   unauthenticated plaintext?
6. Is the new code covered by a vector test from the standard that defines
   it, and by a negative test for every rejection rule it adds?
