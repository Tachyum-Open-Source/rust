use crate::spec::{Arch, Cc, LinkerFlavor, Lld, Target, TargetMetadata, TargetOptions, base};

pub(crate) fn target() -> Target {
    let mut options = TargetOptions {
        cpu: "generic".into(),
        // The cross-cc wrapper from `mk_gnu-toolchain`. `bootstrap.toml`
        // overrides this with the absolute install path; this name is the
        // PATH-relative fallback.
        linker: Some("tachyum-linux-gnu-gcc".into()),
        max_atomic_width: Some(64),
        ..base::linux_gnu::opts()
    };

    // std and the panic runtime (panic_unwind) have a circular static-archive
    // dependency: std references `__rust_start_panic` / `__rust_panic_cleanup`,
    // which panic_unwind defines, while panic_unwind uses core/libc. rustc orders
    // panic_unwind before std for this target, and GNU `ld` resolves archives in a
    // single left-to-right pass, so the panic symbols go unresolved. Wrap the rust
    // rlibs (and native libs) in --start-group/--end-group so `ld` re-scans until
    // resolved. (start-group is emitted in pre_link_args, before the crates;
    // end-group in late_link_args, which rustc emits after them.)
    options.add_pre_link_args(LinkerFlavor::Gnu(Cc::Yes, Lld::No), &["-Wl,--start-group"]);
    crate::spec::add_link_args(
        &mut options.late_link_args,
        LinkerFlavor::Gnu(Cc::Yes, Lld::No),
        &["-Wl,--end-group"],
    );

    Target {
        llvm_target: "tachyum-unknown-linux-gnu".into(),
        metadata: TargetMetadata {
            description: Some("Tachyum Prodigy Linux (kernel 6.x, glibc 2.x)".into()),
            tier: Some(3),
            // Tachyum can host rustc/cargo (proven: a Tachyum-hosted rustc
            // builds, runs, and self-compiles Rust under qemu). Enables the
            // v2/Yocto native (host=tachyum) toolchain build. Inert for the v1
            // cross toolchain, which is built with host=x86 and never selects
            // Tachyum as a host.
            host_tools: Some(true),
            std: Some(true),
        },
        pointer_width: 64,
        // Copied verbatim from the LLVM backend
        // (llvm/lib/Target/Tachyum/TachyumTargetMachine.cpp); `mk_rust`
        // validates parity at configure time. Keep these in sync.
        data_layout: "e-m:e-p:64:64-i1:8:32-i8:8:32-i16:16:32-i32:32:32-i64:64:64-i128:128-f32:32:32-f64:64:64-f128:128-n32:64-S128-v128:128-v256:128-v512:128-v1024:128".into(),
        arch: Arch::Tachyum,
        options,
    }
}
