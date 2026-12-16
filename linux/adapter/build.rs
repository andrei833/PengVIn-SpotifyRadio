fn main() {
    let dir =
        std::env::var("RADIO_BACKEND_DIR").expect("build the CMake radio-backend target first");
    println!("cargo:rerun-if-env-changed=RADIO_BACKEND_DIR");
    println!("cargo:rerun-if-changed={dir}/libradio-backend.a");
    println!("cargo:rustc-link-search=native={dir}");
    for lib in [
        "static=radio-backend",
        "stdc++",
        "dbus-1",
        "pipewire-0.3",
        "curl",
        "crypto",
    ] {
        println!("cargo:rustc-link-lib={lib}");
    }
}
