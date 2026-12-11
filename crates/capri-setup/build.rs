//! Un manifeste d'application embarqué dans `capri-setup.exe`, au niveau `asInvoker` : contre
//! « Installer Detection » de Windows, qui peut demander une élévation pour un programme sans
//! manifeste dont le nom contient « setup » (voir la doc du crate). Sous Windows avec l'éditeur de
//! liens de Microsoft seulement ; ailleurs, rien. Rust pur : ni compilateur de ressources, ni crate.
//!
//! D'après la page `/MANIFEST` de Microsoft : « The /MANIFEST:EMBED option specifies that the
//! linker should embed the manifest file in the image as a resource of type RT_MANIFEST », et
//! « If you specify /MANIFEST but don't specify either /MANIFESTUAC or /DLL, a default UAC fragment
//! that has the UAC level set to asInvoker is inserted into the manifest ». On reste explicite :
//! `/MANIFESTUAC:level='asInvoker'` (page `/MANIFESTUAC` : « The application runs at the same
//! permission level as the process that started it »). Le compilateur Rust embarque le sien de
//! la même façon (`compiler/rustc/build.rs` : `rustc-link-arg-bin=rustc-main=/MANIFEST:EMBED`).
//!
//! `rustc-link-arg` et non `rustc-link-arg-bins`, exprès : d'après la référence de Cargo, il vaut
//! pour « benchmarks, binaries, cdylib crates, examples, and tests ». Les programmes d'essais de ce
//! crate (`capri_setup-<empreinte>.exe`…) ont « setup » dans leur nom eux aussi.

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if os == "windows" && env == "msvc" {
        println!("cargo::rustc-link-arg=/MANIFEST:EMBED");
        println!("cargo::rustc-link-arg=/MANIFESTUAC:level='asInvoker'");
    }
}
