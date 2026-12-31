//! Gives a build that is handed to somebody its icon and its name on Windows. What it says there is all that it says about
//! where it comes from.

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-env-changed=FERRUM_COMMIT");
    println!("cargo::rerun-if-env-changed=FERRUM_WRITTEN");
    #[cfg(windows)]
    if std::env::var_os("CARGO_FEATURE_PACKAGED").is_some() {
        println!("cargo::rerun-if-changed=../../tools/builds/icon.ico");
        let mut about = winresource::WindowsResource::new();
        about.set_icon("../../tools/builds/icon.ico").set("ProductName", "ferrum volans").set("FileDescription", "ferrum volans");
        about.compile().expect("the icon and the name can be built in");
    }
}
