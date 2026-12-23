[![CI](https://github.com/iddm/nvngx-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/iddm/nvngx-rs/actions/workflows/ci.yml)
[![Crates](https://img.shields.io/crates/v/nvngx-sys.svg)](https://crates.io/crates/nvngx-sys)
[![Docs](https://docs.rs/nvngx-sys/badge.svg)](https://docs.rs/nvngx-sys)
[![MIT licensed](https://img.shields.io/badge/license-MIT-blue.svg)](./LICENSE)

# nvngx-sys

Rust ABI bindings and Vulkan helpers for NVIDIA NGX.

The DLSS version used by this crate: [`310.9.16`](https://github.com/NVIDIA/DLSS/releases/tag/v310.9.16).

Normal builds use checked-in bindings and Rust helpers. They require no C/C++
compiler, libclang, Vulkan headers, or Vulkan SDK. The build script links the
bundled, precompiled NVIDIA SDK; its system runtime and linker requirements
still apply (`libstdc++` on Linux, MSVC runtime on Windows).

To regenerate `src/bindings.rs`, run `cargo build -p nvngx-sys --features
generate-bindings`. This optional maintainer feature requires libclang and
Vulkan headers (`VULKAN_SDK` on Windows), and parses the SDK headers directly.
No C/C++ helper sources are compiled, even with this feature enabled.

## License

MIT
