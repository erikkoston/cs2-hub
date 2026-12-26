//! Server entry point.
//!
//! Works around the race-condition panic in dioxus-server 0.7 where dx picks
//! a random PORT, the OS reassigns it before our binary binds it, and the
//! default dioxus::launch path hits an unwrap().
//!
//! Fix: probe ports ourselves first, set PORT to the first free one, then
//! call dioxus::launch — which reads PORT via dioxus_cli_config::server_port().

use ui::App;

fn main() {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("info".parse().unwrap()),
        )
        .init();

    // Read the port dx injected (or fall back to 8080), then find the first
    // port in that range that is actually free and override PORT so that
    // dioxus::launch binds the same port we just verified.
    let base_port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);

    let ip = std::env::var("IP").unwrap_or_else(|_| "127.0.0.1".to_string());

    let free_port = (0u16..10)
        .find_map(|offset| {
            let port = base_port + offset;
            let addr = format!("{ip}:{port}");
            std::net::TcpListener::bind(&addr)
                .ok()
                .map(|_| port)
        })
        .unwrap_or_else(|| {
            tracing::error!("No free port found in range {base_port}–{}", base_port + 9);
            std::process::exit(1);
        });

    // Overwrite PORT so dioxus::launch (via fullstack_address_or_localhost) binds the right port
    std::env::set_var("PORT", free_port.to_string());
    tracing::info!("Server will bind to http://{ip}:{free_port}");

    dioxus::launch(App);
}
