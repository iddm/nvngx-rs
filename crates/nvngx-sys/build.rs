//! Link NVIDIA's precompiled NGX SDK. No native source is compiled here.
use std::{
    env,
    path::{Path, PathBuf},
};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    #[cfg(feature = "generate-bindings")]
    generate_bindings();
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap();

    // Tell cargo to tell rustc to link to the libraries.
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap();
    // The SDK ships one folder per OS and architecture. Windows x86_64 keeps its
    // link-libraries in an `x64` subfolder; every other folder holds them directly.
    let dlss_library_path = Path::new(match (target_os.as_str(), target_arch.as_str()) {
        ("windows", "x86_64") => "DLSS/lib/Windows_x86_64/x64",
        ("windows", "aarch64") => "DLSS/lib/Windows_aarch64",
        ("windows", "arm64ec") => "DLSS/lib/Windows_arm64ec",
        ("linux", "x86_64") => "DLSS/lib/Linux_x86_64",
        ("linux", "aarch64") => "DLSS/lib/Linux_aarch64",
        (os, arch) => panic!("No libraries available for OS `{os}` and architecture `{arch}`"),
    });

    // Make the path relative to the crate source, where the DLSS submodule exists
    let dlss_library_path =
        PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join(dlss_library_path);

    println!("cargo:rerun-if-changed={}", dlss_library_path.display());

    // Link the precompiled SDK and its platform runtime dependencies.
    match target_os.as_str() {
        "windows" => {
            // TODO: The vs201x variants are not used
            let windows_mt_suffix = windows_mt_suffix();
            println!("cargo:rustc-link-lib=static=nvsdk_ngx{windows_mt_suffix}");
            println!("cargo:rustc-link-search={}", dlss_library_path.display());
            // Link Windows system libraries required by nvsdk_ngx
            println!("cargo:rustc-link-lib=advapi32");
            println!("cargo:rustc-link-lib=user32");
        }
        "linux" => {
            // On Linux there is only one link-library
            println!("cargo:rustc-link-lib=static=nvsdk_ngx");
            println!("cargo:rustc-link-lib=stdc++");
            println!("cargo:rustc-link-search={}", dlss_library_path.display());
        }
        x => todo!("No libraries for {x}"),
    }
}

fn windows_mt_suffix() -> &'static str {
    let target_features = env::var("CARGO_CFG_TARGET_FEATURE").unwrap();
    if target_features.contains("crt-static") {
        "_s"
    } else {
        "_d"
    }
}

#[cfg(feature = "generate-bindings")]
fn vulkan_sdk_include_directory() -> Option<PathBuf> {
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap();
    let is_windows = target_os.as_str() == "windows";

    // Mostly on Windows, the Vulkan headers don't exist in a common location but can be found based
    // on VULKAN_SDK, set by the Vulkan SDK installer.
    match env::var("VULKAN_SDK") {
        Ok(v) => Some(PathBuf::from(v).join(
            // On the Windows SDK the `Include` directory is capitalized
            if is_windows { "Include" } else { "include" },
        )),
        // TODO: On Windows, perhaps this should be an error with a link to the SDK installation?
        Err(env::VarError::NotPresent) if is_windows => {
            // On Windows there's no common include directory like `/usr/include` where Vulkan headers can be found
            panic!("When targeting Windows, the VULKAN_SDK environment variable must be set")
        }
        Err(env::VarError::NotPresent) => None,
        Err(env::VarError::NotUnicode(e)) => {
            panic!("VULKAN_SDK environment variable is not Unicode: {e:?}")
        }
    }
}

#[cfg(feature = "generate-bindings")]
fn generate_bindings() {
    use std::env;
    // The only native parser is opt-in bindgen; no wrapper source is compiled.
    const HEADERS: &str = "
        #include <vulkan/vulkan.h>
        #include <nvsdk_ngx_vk.h>
        #include <nvsdk_ngx_helpers.h>
        #include <nvsdk_ngx_helpers_vk.h>
        #include <nvsdk_ngx_helpers_dlssd_vk.h>
        #include <nvsdk_ngx_helpers_dlssg_vk.h>
    ";

    println!("cargo:rerun-if-env-changed=VULKAN_SDK");

    let msrv = bindgen::RustTarget::stable(89, 0).unwrap();

    // The bindgen::Builder is the main entry point
    // to bindgen, and lets you build up options for
    // the resulting bindings.
    let mut bindings = bindgen::Builder::default()
        .rust_target(msrv)
        .rust_edition(bindgen::RustEdition::Edition2024)
        .wrap_unsafe_ops(true)
        // Format in-process so generation (and the ABI substitutions below)
        // cannot change when rustfmt is missing or a different version is used.
        .formatter(bindgen::Formatter::Prettyplease)
        .clang_arg("-x")
        .clang_arg("c++")
        .clang_arg("-std=c++17")
        .clang_arg("-Wno-missing-field-initializers")
        // The input header we would like to generate
        // bindings for.
        .header_contents("ngx.h", HEADERS)
        .clang_arg(format!(
            "-I{}/DLSS/include",
            env::var("CARGO_MANIFEST_DIR").unwrap()
        ))
        // Tell cargo to invalidate the built crate whenever any of the
        // included header files changed.
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        // Types and functions defined by the SDK:
        .allowlist_item(r"(PFN_)?NVSDK_NGX_\w+")
        // Single exception for a function that doesn't adhere to the naming standard:
        .allowlist_function("GetNGXResultAsString")
        // Disallow DirectX and CUDA APIs, for which we do not yet provide/implement bindings
        .blocklist_item(r"\w+D3[Dd]1[12]\w+")
        .blocklist_type("PFN_NVSDK_NGX_ResourceReleaseCallback")
        .blocklist_item(r"\w+CUDA\w+")
        // Disallow default implementation for this type, as bindgen
        // does not generate the proper default values for the
        // inline-initialised members. We provide the `Default`
        // implementation manually.
        .no_default("NVSDK_NGX_DLSSG_Opt_Eval_Params")
        // Disallow all other dependencies, like those from libc or Vulkan.
        .allowlist_recursively(false)
        .impl_debug(true)
        .impl_partialeq(true)
        .derive_default(true)
        .prepend_enum_name(false)
        .generate_inline_functions(true)
        .bitfield_enum("NVSDK_NGX_DLSS_Feature_Flags")
        .bitfield_enum("NVSDK_NGX_Feature_Support_Result")
        // .generate_cstr(true)
        .disable_name_namespacing()
        .disable_nested_struct_naming()
        .default_enum_style(bindgen::EnumVariation::Rust {
            non_exhaustive: true,
        });

    if let Some(inc) = vulkan_sdk_include_directory() {
        bindings = bindings.clang_arg(format!("-I{}", inc.display()))
    }

    // Keep checked-in declarations portable across the supported platforms.
    let out_path = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("src");
    let mut generated = bindings
        .generate()
        .expect("Unable to generate bindings")
        .to_string();
    // bindgen resolves C++ wchar_t to the generator host's integer type. NGX
    // paths and diagnostic strings use the target platform's wide characters.
    for (prefix, expected_count) in [
        ("pub Path: *const *const ", 1),
        // The discovery-info field and both Vulkan initialization functions.
        ("ApplicationDataPath: *const ", 3),
        (
            "pub fn GetNGXResultAsString(InNGXResult: NVSDK_NGX_Result) -> *const ",
            1,
        ),
    ] {
        let linux = format!("{prefix}u32");
        let windows = format!("{prefix}u16");
        // Fail before overwriting bindings if an SDK or formatter change makes
        // these declarations unrecognizable. Never silently emit the host ABI.
        assert_eq!(
            generated.matches(&linux).count() + generated.matches(&windows).count(),
            expected_count,
            "Unexpected NGX wide-string declarations matching {prefix:?}"
        );
        let portable = format!("{prefix}wchar_t");
        generated = generated
            .replace(&linux, &portable)
            .replace(&windows, &portable);
    }
    std::fs::write(out_path.join("bindings.rs"), generated).expect("Couldn't write bindings!");
}
