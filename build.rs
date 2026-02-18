fn main() {
    cc::Build::new()
        .files(&[
            "./src/tun_interface/tun_create.c",
            "./src/tun_interface/tun_set_up.c",
        ])
        .compile("tun_interface");

    println!("cargo:rerun-if-changed=src/tun_interface/tun_create.c");
    println!("cargo:rerun-if-changed=src/tun_interface/tun_set_up.c");
    println!("cargo:rerun-if-changed=src/tun_interface");
}
