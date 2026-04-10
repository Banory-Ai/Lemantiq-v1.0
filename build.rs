fn main() {
    slint_build::compile("gui/app.slint").unwrap();
    println!("cargo:rerun-if-changed=assets/lemantiq.ico");
    println!("cargo:rerun-if-changed=assets/lemantiq.rc");
    
    // Uniquement sous Windows :
    #[cfg(windows)]
    embed_resource::compile("assets/lemantiq.rc", embed_resource::NONE);
}
