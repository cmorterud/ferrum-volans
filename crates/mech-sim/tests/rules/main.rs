//! What holds in every fight, whatever happens in it: that it plays the same everywhere, from both sides, and never stops.

#[path = "../common/mod.rs"]
mod common;

mod determinism;
mod mirror;
mod wild;

/// A test file that the `main.rs` beside it doesn't name is never built, and nobody would notice.
#[test]
fn every_file_of_tests_is_named() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let files =
        |folder: &std::path::Path| -> Vec<_> { std::fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().path()).collect() };
    for program in files(&folder).into_iter().filter(|path| path.join("main.rs").exists()) {
        let main = std::fs::read_to_string(program.join("main.rs")).unwrap();
        for file in files(&program) {
            let name = file.file_stem().unwrap().to_str().unwrap();
            assert!(
                name == "main" || main.lines().any(|line| line == format!("mod {name};")),
                "{} isn't named in main.rs",
                file.display()
            );
        }
    }
}
