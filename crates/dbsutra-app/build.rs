fn main() {
    #[cfg(target_os = "windows")]
    {
        println!("cargo:rerun-if-changed=../../packaging/windows/dbsutra.rc");
        let _ = embed_resource::compile("../../packaging/windows/dbsutra.rc", embed_resource::NONE);
    }
}
