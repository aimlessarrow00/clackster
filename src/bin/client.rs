use clackster::{cli, config, models};
use clap::Parser;

#[tokio::main]
async fn main() {
    let args = cli::Cli::parse();

    let client = reqwest::Client::new();

    match args.command {
        cli::Command::Ps => {
            let services = get_services(&client).await;
            services
                .iter()
                .for_each(|s| println!("name: {} status: {} image: {}", s.name, s.status, s.image));
        }
        cli::Command::Start { name } => {
            let resp = start_service(&client, &name).await;
            println!("{}", resp.message);
        }
        cli::Command::Stop { name } => {
            let resp = stop_service(&client, &name).await;
            println!("{}", resp.message);
        }
    }
}

async fn get_services(client: &reqwest::Client) -> Vec<models::ServiceStatus> {
    let services: Vec<models::ServiceStatus> = client
        .get("http://localhost:3000/services")
        .send()
        .await
        .expect("failed to reach clacksterd")
        .json()
        .await
        .expect("failed to parse response");
    services
}

async fn start_service(client: &reqwest::Client, name: &str) -> models::Response {
    client
        .post(format!("http://localhost:3000/services/{}/start", name))
        .send()
        .await
        .expect("failed to reach clacksterd")
        .json()
        .await
        .expect("failed to parse response")
}

async fn stop_service(client: &reqwest::Client, name: &str) -> models::Response {
    client
        .post(format!("http://localhost:3000/services/{}/stop", name))
        .send()
        .await
        .expect("failed to reach clacksterd")
        .json()
        .await
        .expect("failed to parse response")
}
