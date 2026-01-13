fn main() {
    cc::Build::new()
        .file("./src/tun_interface/tun_create.c") // Какой файл компилировать
        .compile("tun_create");
}
