fn main() {
    cc::Build::new()
        .file("stb_image.c")
        .compile("stb_image");
}