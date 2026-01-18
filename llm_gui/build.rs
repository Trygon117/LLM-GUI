fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Point the PROTOC environment variable to the bundled binary
    std::env::set_var("PROTOC", protoc_bin_vendored::protoc_bin_path().unwrap());

    // 2. Compile as before
    // Make sure this path relative to 'llm_gui' is correct!
    tonic_build::compile_protos("../llm_bridge/protos/model_interface.proto")?;
    
    Ok(())
}