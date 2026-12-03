fn main() -> Result<(), Box<dyn std::error::Error>> {
    let protoc = protoc_bin_vendored::protoc_bin_path()?;

    unsafe {
        std::env::set_var("PROTOC", protoc);
    }

    tonic_prost_build::configure()
        .build_server(false)
        .build_client(true)
        .compile_protos(
            &[
                "../../proto/chat/user/v1/user.proto",
                "../../proto/chat/auth/v1/auth.proto",
            ],
            &["../../proto"],
        )?;

    Ok(())
}