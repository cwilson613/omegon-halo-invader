use omegon_halo_invader::HaloInvader;

#[tokio::main]
async fn main() {
    if let Err(error) = omegon_extension::serve(HaloInvader::default()).await {
        eprintln!("extension runtime failed: {error}");
        std::process::exit(1);
    }
}
