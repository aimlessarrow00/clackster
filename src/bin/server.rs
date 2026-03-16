use axum::Json;
use axum::{
    Router,
    extract::Path,
    extract::State,
    http::StatusCode,
    routing::{get, post},
};
use bollard::Docker;
use clackster::{config, containers};
use serde::Serialize;

#[derive(Clone)]
struct AppState {
    docker: Docker,
    cfg: config::Config,
}

#[derive(Serialize)]
pub struct ContainerStatusApi {
    pub name: String,
    pub image: String,
    pub status: String,
}

#[derive(Serialize)]
pub struct Response {
    pub status: String,
    pub message: String,
}

impl Response {
    fn success(message: String) -> (StatusCode, Json<Response>) {
        (
            StatusCode::OK,
            Json(Response {
                status: "success".to_string(),
                message,
            }),
        )
    }
    fn not_found(service: String) -> (StatusCode, Json<Response>) {
        (
            StatusCode::NOT_FOUND,
            Json(Response {
                status: "failed".to_string(),
                message: format!("service '{}' not found", service),
            }),
        )
    }
    fn error() -> (StatusCode, Json<Response>) {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(Response {
                status: "failed".to_string(),
                message: "internal error".to_string(),
            }),
        )
    }
}

#[tokio::main]
async fn main() {
    let docker = Docker::connect_with_local_defaults().expect("failed to connect to Docker");
    let cfg = config::load("example/docker-compose.yml").expect("failed to load config");

    let state = AppState { docker, cfg };

    let app = Router::new()
        .route("/services", get(get_services_handler))
        .route("/services/{name}/start", post(service_start_handler))
        .route("/services/{name}/stop", post(service_stop_handler))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("failed to bind");
    println!("clacksterd listening on 127.0.0.1:3000");
    axum::serve(listener, app).await.expect("server error");
}

async fn get_services_handler(State(state): State<AppState>) -> Json<Vec<ContainerStatusApi>> {
    let mut results = Vec::new();
    for (name, _service) in &state.cfg.services {
        let container_name = format!("clacksterd-{}", name);
        let status = match containers::inspect_service(&state.docker, &container_name).await {
            Ok(info) => ContainerStatusApi {
                name: name.clone(),
                image: info.image,
                status: info.status,
            },
            Err(_) => ContainerStatusApi {
                name: name.clone(),
                image: _service.image.clone(),
                status: "not running".to_string(),
            },
        };
        results.push(status);
    }
    Json(results)
}

async fn service_start_handler(
    State(state): State<AppState>,
    name: Path<String>,
) -> (StatusCode, Json<Response>) {
    let name_w_prefix = format!("clacksterd-{}", *name);
    let Some(service_cfg) = state.cfg.services.get(&*name) else {
        return Response::not_found(name.clone());
    };
    match containers::start_service(&state.docker, &name_w_prefix, &service_cfg).await {
        Ok(_) => Response::success(format!("service '{}' started", name.clone())),
        Err(_) => Response::error(),
    }
}

async fn service_stop_handler(
    State(state): State<AppState>,
    name: Path<String>,
) -> (StatusCode, Json<Response>) {
    let name_w_prefix = format!("clacksterd-{}", *name);
    let Some(_) = state.cfg.services.get(&*name) else {
        return Response::not_found(name.clone());
    };
    match containers::stop_service(&state.docker, &name_w_prefix).await {
        Ok(_) => Response::success(format!("service '{}' stopped", name.clone())),
        Err(_) => Response::error(),
    }
}
