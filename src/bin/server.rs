use clap::Parser;
use mc_rust::net::server::GameServer;

#[derive(Parser, Debug)]
#[command(name = "mc-rust-server", about = "Serveur multijoueur MC-Rust")]
struct Args {
    #[arg(long, default_value = "0.0.0.0:25566")]
    bind: String,
    #[arg(long, default_value_t = 42021)]
    seed: u32,
    #[arg(long, default_value = "multi")]
    world: String,
}

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    let args = Args::parse();
    let server = GameServer::new(args.seed, &args.world);
    if let Err(e) = server.run(&args.bind) {
        eprintln!("Erreur serveur: {e}");
        std::process::exit(1);
    }
}
