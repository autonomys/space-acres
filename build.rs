use fluent_static_codegen::{MessageBundleCodeGenerator, generate};
use std::path::Path;
use std::{env, fs};

fn main() {
    // TODO: Remove once curve25519-dalek 4.x is no longer in the dependency graph.
    // RUSTSEC-2026-0620: curve25519-dalek's nightly AVX-512 backend is affected on x86_64.
    // .cargo/config.toml forces the serial backend, but RUSTFLAGS replaces that config, so
    // fail loudly when the flag is missing instead of silently building the affected backend.
    if env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("x86_64")
        && env::var("CARGO_CFG_CURVE25519_DALEK_BACKEND").as_deref() != Ok("serial")
    {
        panic!(
            "curve25519-dalek must use the serial backend on x86_64: this project accepts only \
            serial for RUSTSEC-2026-0620 (fiat and AVX2 simd are unaffected by the advisory but \
            not accepted here). Put --cfg curve25519_dalek_backend=\"serial\" in the effective \
            rustflags (RUSTFLAGS, CARGO_ENCODED_RUSTFLAGS, CARGO_BUILD_RUSTFLAGS or \
            target.*.rustflags), or run cargo from the project root so .cargo/config.toml is \
            discovered."
        );
    }

    let mut generated =
        generate("res/translations", MessageBundleCodeGenerator::new("en")).unwrap();
    // This is a hack for making sure `NUMBER()` is supported, see https://github.com/projectfluent/fluent-rs/pull/353#issuecomment-2266336661
    {
        if !generated.contains("; bundle }") {
            panic!("Unexpected generated contents: {generated}");
        }
        generated = generated.replace(
            "; bundle }",
            // TODO: Should have been `bundle.add_builtins().unwrap();`, but https://github.com/projectfluent/fluent-rs/issues/368
            r#"; bundle.add_function("NUMBER", super::number).unwrap(); bundle }"#,
        );
    }
    fs::write(
        Path::new(&env::var("OUT_DIR").unwrap()).join("l10n.rs"),
        generated,
    )
    .unwrap();

    #[cfg(windows)]
    {
        let mut res = winres::WindowsResource::new();
        res.set_icon("res\\windows\\space-acres.ico");
        res.compile().unwrap();
    }

    relm4_icons_build::bundle_icons(
        "icon_names.rs",
        None,
        None,
        None::<&str>,
        [
            "cross-small",
            "checkmark",
            "grid-filled",
            "menu-large",
            "pause",
            "play",
            "processor",
            "puzzle-piece",
            "size-horizontally",
            "speedometer-low",
            "speedometer-medium",
            "speedometer-high",
            "ssd",
            "strength-bars-1",
            "strength-nars-2",
            "strength-bars-3",
            "strength-bars-4",
            "strength-bars-5",
            "strength-bars-6",
            "wallet2",
            "warning-outline",
        ],
    );
}
