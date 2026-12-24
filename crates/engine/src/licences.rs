<<<<<<< HEAD
//! SolidCraft's licence texts and the third-party licences, built into every program so a single
//! downloaded executable carries them (Help ▸ About ▸ Licences, `solidcraft-cli licences`).
//! THIRD-PARTY-LICENSES.txt is written by `cargo xtask licences` and checked by `cargo xtask ci`.

pub const LICENSE_MIT: &str = include_str!(concat!(env!("OUT_DIR"), "/package-inputs/LICENSE-MIT"));
pub const LICENSE_APACHE: &str = include_str!(concat!(env!("OUT_DIR"), "/package-inputs/LICENSE-APACHE"));
pub const NOTICE: &str = include_str!(concat!(env!("OUT_DIR"), "/package-inputs/NOTICE"));
pub const THIRD_PARTY: &str = include_str!(concat!(env!("OUT_DIR"), "/package-inputs/THIRD-PARTY-LICENSES.txt"));

/// Everything, as one text.
pub fn all() -> String {
    let rule = "=".repeat(80);
    format!(
        "SolidCraft is licensed under the MIT License or the Apache License, Version 2.0, at your option.\n\n{rule}\nNOTICE\n{rule}\n\n{NOTICE}\n{rule}\nLICENSE-MIT\n{rule}\n\n{LICENSE_MIT}\n{rule}\nLICENSE-APACHE\n{rule}\n\n{LICENSE_APACHE}\n{rule}\n{THIRD_PARTY}"
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_licences_are_built_in() {
        assert!(super::LICENSE_MIT.contains("MIT License") && super::LICENSE_APACHE.contains("Apache License"));
        assert!(super::THIRD_PARTY.contains("wgpu") && super::THIRD_PARTY.contains("egui"));
        assert!(super::all().contains("NOTICE"));
=======
//! Licence and attribution documents read from the distribution at runtime.
//! THIRD-PARTY-LICENSES.txt is written by `cargo xtask licences` and checked by `cargo xtask ci`.

use std::sync::OnceLock;

/// The subdirectory for documents installed next to a binary in a shared folder.
pub const DOCUMENTS_DIR: &str = "solidcraft-licences";

struct Document {
    file: &'static str,
    text: OnceLock<Result<String, String>>,
}

impl Document {
    const fn new(file: &'static str) -> Self {
        Self { file, text: OnceLock::new() }
    }

    fn get(&'static self) -> crate::Result<&'static str> {
        #[cfg(not(target_arch = "wasm32"))]
        let text = self.text.get_or_init(|| {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            read_document(&exe, self.file)
        });
        #[cfg(target_arch = "wasm32")]
        let text = self.text.get().ok_or_else(|| crate::EngineError::Other(format!("Loading {}", self.file)))?;

        text.as_deref().map_err(|e| crate::EngineError::Other(e.clone()))
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn read_document(exe: &std::path::Path, file: &str) -> Result<String, String> {
    let bin = exe.parent().ok_or("cannot find the executable directory")?;
    // Portable and MSI packages put the documents next to the binary. Unix packages and macOS
    // app bundles use their own documentation directory. Cargo builds can read the source checkout.
    let installed = [
        bin.join(DOCUMENTS_DIR).join(file),
        bin.join(file),
        bin.join("../share/doc/solidcraft").join(file),
        bin.join("../Resources/Licenses").join(file),
    ];
    let checkout = bin.ancestors().find(|dir| dir.join("crates/engine/package-inputs.txt").is_file()).map(|dir| dir.join(file));
    for path in installed.into_iter().chain(checkout) {
        match std::fs::read_to_string(&path) {
            Ok(text) => return Ok(text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("{}: {e}", path.display())),
        }
    }
    Err(format!("Could not find {file} in the SolidCraft distribution."))
}

static MIT: Document = Document::new("LICENSE-MIT");
static APACHE: Document = Document::new("LICENSE-APACHE");
static NOTICE: Document = Document::new("NOTICE");
static THIRD_PARTY: Document = Document::new("THIRD-PARTY-LICENSES.txt");
static ATTRIBUTION: Document = Document::new("ATTRIBUTION.md");

const DOCUMENTS: [&Document; 5] = [&MIT, &APACHE, &NOTICE, &THIRD_PARTY, &ATTRIBUTION];

/// The documents shipped with a distribution, including the brand licence.
pub fn distribution_documents() -> impl Iterator<Item = &'static str> {
    DOCUMENTS.into_iter().map(|document| document.file).chain(["LICENSE-BRAND"])
}

/// The standalone files the web host serves alongside the app.
#[cfg(target_arch = "wasm32")]
pub fn web_documents() -> impl Iterator<Item = &'static str> {
    DOCUMENTS.into_iter().map(|document| document.file)
}

/// Supplies a licence or attribution document fetched by the web host.
#[cfg(target_arch = "wasm32")]
pub fn set_web_document(file: &str, text: Result<String, String>) {
    if let Some(document) = DOCUMENTS.iter().find(|document| document.file == file) {
        let _ = document.text.set(text.map_err(|e| format!("{file}: {e}")));
    }
}

/// LICENSE-MIT from the distribution.
pub fn license_mit() -> crate::Result<&'static str> {
    MIT.get()
}

/// LICENSE-APACHE from the distribution.
pub fn license_apache() -> crate::Result<&'static str> {
    APACHE.get()
}

/// NOTICE from the distribution.
pub fn notice() -> crate::Result<&'static str> {
    NOTICE.get()
}

/// THIRD-PARTY-LICENSES.txt from the distribution.
pub fn third_party() -> crate::Result<&'static str> {
    THIRD_PARTY.get()
}

/// ATTRIBUTION.md from the distribution.
pub fn attribution() -> crate::Result<&'static str> {
    ATTRIBUTION.get()
}

/// The application and third-party licences as one text.
pub fn all() -> crate::Result<String> {
    let (notice, mit, apache, third_party) = (notice()?, license_mit()?, license_apache()?, third_party()?);
    let rule = "=".repeat(80);
    Ok(format!(
        "SolidCraft is licensed under the MIT License or the Apache License, Version 2.0, at your option.\n\n{rule}\nNOTICE\n{rule}\n\n{notice}\n{rule}\nLICENSE-MIT\n{rule}\n\n{mit}\n{rule}\nLICENSE-APACHE\n{rule}\n\n{apache}\n{rule}\n{third_party}"
    ))
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    #[test]
    fn the_licences_match_the_distributed_documents() {
        let checkout = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for (file, text) in [
            ("LICENSE-MIT", super::license_mit()),
            ("LICENSE-APACHE", super::license_apache()),
            ("NOTICE", super::notice()),
            ("THIRD-PARTY-LICENSES.txt", super::third_party()),
        ] {
            let source = std::fs::read_to_string(checkout.join(file)).unwrap();
            assert_eq!(text.unwrap(), source);
            assert!(super::all().unwrap().contains(&source));
        }
>>>>>>> nguyenhien
    }
}
