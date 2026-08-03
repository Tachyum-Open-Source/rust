# Vendored, patched third-party crates (Tachyum port)

Crates copied from crates.io and carried in-tree because they need a
Tachyum-specific patch that cannot be expressed via config. Each is wired in
via `[patch.crates-io]` in the consuming workspace's `Cargo.toml`.

## `cc/` — `cc` 1.2.28

Patch: teach `parse_arch` the `tachyum` architecture
(`src/target/parser.rs`), so bootstrap's compiler detection and C build
scripts accept the `tachyum-unknown-linux-gnu` triple. Upstream `cc` returns
`None` for unknown arches, which is a hard error.

Consumed by: `src/bootstrap/Cargo.toml` (`[patch.crates-io] cc = { path =
"../vendor/cc" }`). The `library/` workspace pins an older `cc` that reads the
arch from `CARGO_CFG_TARGET_ARCH`; add a patch there too if a std build ever
fails in `cc`.

### Re-vendoring on an upstream rustc bump

1. Note the new `cc` version pinned by `src/bootstrap/Cargo.toml`.
2. `rm -rf src/vendor/cc && cp -r ~/.cargo/registry/src/*/cc-<ver> src/vendor/cc`
3. `rm -f src/vendor/cc/.cargo-checksum.json && chmod -R u+w src/vendor/cc`
4. Re-apply the one-line `"tachyum" => "tachyum",` in `parse_arch`
   (search for the `xtensa` arm).
5. Bump the path-patch version expectation if the major/minor changed.

## `libc/` — `libc` 0.2.178

Patch: a `tachyum` arch module under
`src/unix/linux_like/linux/gnu/b64/tachyum/` plus three dispatch edits
(`b64/mod.rs`, `gnu/mod.rs`, `build.rs` CHECK_CFG_EXTRA). Mirrored from
`riscv64` (same asm-generic kernel ABI + generic glibc layouts), then
each arch-specific value validated against the Tachyum sysroot headers
and `glibc/sysdeps/tachyum`.

Consumed by: `library/Cargo.toml` `[patch.crates-io] libc = { path =
"../src/vendor/libc" }` (the std build). Bootstrap uses a different libc;
do not confuse the two.

Re-vendoring: same procedure as `cc/` above, but re-port the `tachyum`
arch module (diff riscv64 between the old and new libc versions and
re-apply, then re-run the correctness pass).

## `linux-raw-sys/` — `linux-raw-sys` 0.12.1

Patch: a `tachyum` arch added to this bindgen-generated crate. NOT used by
std/rustc (std goes through `libc`); it exists **only for downstream cargo
consumers** of `rustix`-based crates (e.g. `fd`). Mirrored from `riscv64`
(same `#include <asm-generic/unistd.h>` with identical `__ARCH_WANT_*`,
asm-generic signals/ioctl, LP64 little-endian).

What was added:
- `src/tachyum/` — copy of `src/riscv64/` (23 generated modules), with the
  tachyum-specific deltas fixed in `general.rs`: `MINSIGSTKSZ = 8192`,
  `SIGSTKSZ = 16384` (from `uapi/asm/signal.h`). `ptrace.rs` mirrors riscv64
  as best-effort (TODO: regenerate from `arch/tachyum/.../ptrace.h` if a
  consumer needs it; rustix file-walking does not).
- `src/lib.rs` — `target_arch = "tachyum"` added to the unsigned-`c_char`
  ctypes group (tachyum has `__CHAR_UNSIGNED__`), plus a full 92-line
  `#[cfg(target_arch="tachyum")] #[path="tachyum/..."]` mod block mirroring
  the riscv64 block.

Consumed by: downstream app Cargo.toml `[patch.crates-io] linux-raw-sys =
{ path = ".../src/vendor/linux-raw-sys" }`. **Also requires** patching
`rustix` (a one-line addition of `target_arch = "tachyum"` to the
asm-generic ioctl `consts` group in `src/ioctl/linux.rs`) and building the
consumer with `--cfg rustix_use_libc` so syscalls route through the proven
`libc` backend. Validated: `fd` compiles and runs CORRECTLY single-threaded
(`-j1` output matches host `find`), confirming dirent/stat/ioctl layouts.
Known separate issue (NOT this crate): `fd` multi-threaded (>=2 worker
threads) SIGSEGVs at `si_addr=0x810` in the `ignore` parallel walker — a
concurrency/codegen bug to be triaged independently.

Proper fix (eventual): regenerate via linux-raw-sys's own bindgen tooling
against the Tachyum kernel UAPI headers and upstream the arch, rather than
mirroring riscv64.

## `rustix/` — `rustix` 1.1.4

Patch: one-line addition of `target_arch = "tachyum"` to the asm-generic ioctl
`consts` group in `src/ioctl/linux.rs` (alongside `aarch64`, `riscv64`,
`loongarch64`, `csky`), enabling `rustix` to compile on
`tachyum-unknown-linux-gnu`. Depends on the patched `linux-raw-sys`.

Consumed by: application builds via `src/vendor/app-patch.toml`
(`[patch.crates-io] rustix = { path = "src/vendor/rustix" }`). Not used by the
std build.

### Re-vendoring on an upstream bump
1. `rm -rf src/vendor/rustix && cp -r ~/.cargo/registry/src/*/rustix-<ver> src/vendor/rustix`
2. `rm -f src/vendor/rustix/.cargo-checksum.json && chmod -R u+w src/vendor/rustix`
3. Re-apply the one-line `target_arch = "tachyum"` arm in `src/ioctl/linux.rs`
   (search for the `csky` entry in the asm-generic ioctl `consts` cfg block).

## `object/` — `object` 0.37.3

Patch: add `Architecture::Tachyum` + `EM_TACHYUM = 261` (write/ELF path) so
`rustc_codegen_ssa` can emit a valid Tachyum ELF metadata object for dylibs.
Touches `src/elf.rs` (the `EM_TACHYUM` constant, between `EM_LOONGARCH` and
`EM_SBF`), `src/common.rs` (the `Architecture` enum variant + `address_size`
arm), `src/write/elf/object.rs` (`e_machine`, `elf_has_relocation_addend`, and
the relocation-type match — Tachyum has no relocations in metadata objects, so
its arm returns the same "unsupported relocation" error a neighboring
ELF-only arch's fallthrough returns), and `src/read/elf/file.rs`
(`FileHeader::architecture()`, mapping `EM_TACHYUM` back to
`Architecture::Tachyum` on the read side). Non-ELF format writers (COFF,
Mach-O, PE) and non-ELF read paths are untouched — Tachyum never targets those
formats, and their existing wildcard/fallback arms already do the right thing.

Consumed by: root `Cargo.toml` `[patch.crates-io] object = { path =
"src/vendor/object" }` (the compiler's own `object` dependency, used by
`rustc_codegen_ssa`/`rustc_metadata` to write ELF objects).

Re-vendoring: same procedure as `cc/` above (extract the `object-<ver>.crate`
tarball from the registry cache into `src/vendor/object`; delete the
`Cargo.toml.orig` the tarball ships and any `.cargo-checksum.json`), then
re-apply the `EM_TACHYUM` constant, the `Architecture::Tachyum` variant + arms,
and re-run the compiler-driven
`cargo build --no-default-features --features unstable-all` loop to catch any
new exhaustive `match Architecture` sites introduced upstream.

Also re-apply the crate-level `#![allow(...)]` block at the top of
`src/vendor/object/src/lib.rs`. Unlike the crates.io copy (which the compiler
build treats as a registry dep with `--cap-lints allow`), an in-tree
`[patch.crates-io]` path dep is compiled inside the compiler workspace under
`-Wrustc::internal` + `-Wunreachable_pub` + `-Wunused_crate_dependencies` and
`deny-warnings`, so pre-existing upstream warnings become hard errors. The
allows silence exactly those; the `unknown_lints` guard keeps a standalone
build quiet about the `rustc::` tool-lint name. This applies to *any* crate
vendored as a compiler-workspace path patch.

