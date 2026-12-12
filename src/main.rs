//! Desktop entry point. Android uses `android_main` from `src/lib.rs`.

fn main() -> Result<(), slint::PlatformError> {
    wincalc_rust::run_calculator()
}
