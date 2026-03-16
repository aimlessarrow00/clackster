use crate::config;
use bollard::Docker;
use bollard::container::StopContainerOptions;
use bollard::models::ContainerCreateBody;
use bollard::query_parameters::{
    CreateContainerOptions, InspectContainerOptions, StartContainerOptions,
};

#[derive(Debug)]
pub enum RuntimeError {
    ContainerError(bollard::errors::Error),
    StartTimeout(String),
}

impl From<bollard::errors::Error> for RuntimeError {
    fn from(err: bollard::errors::Error) -> Self {
        return Self::ContainerError(err);
    }
}

impl std::fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RuntimeError::ContainerError(e) => write!(f, "{}", e),
            RuntimeError::StartTimeout(name) => write!(f, "'{}' didn't start in 30 seconds", name),
        }
    }
}

impl std::error::Error for RuntimeError {}

pub struct ContainerStatus {
    pub status: String,
    pub image: String,
}

pub async fn inspect_service(docker: &Docker, name: &str) -> Result<ContainerStatus, RuntimeError> {
    let info = docker
        .inspect_container(name, None::<InspectContainerOptions>)
        .await?;

    let status = info
        .state
        .as_ref()
        .and_then(|s| s.status.as_ref())
        .map(|s| format!("{:?}", s))
        .unwrap_or_else(|| "unknown".to_string());

    let image = info.image.unwrap_or_else(|| "unknown".to_string());

    Ok(ContainerStatus { status, image })
}

pub async fn start_service(
    docker: &Docker,
    name: &str,
    service: &config::ServiceConfig,
) -> Result<(), RuntimeError> {
    println!("Starting service {}", name);

    match docker
        .inspect_container(name, None::<InspectContainerOptions>)
        .await
    {
        Ok(info) => {
            let running = info.state.as_ref().and_then(|s| s.running).unwrap_or(false);
            if running {
                println!("Container '{}' is already running", name);
                return Ok(());
            }

            return start_blocking(&docker, name).await;
        }
        Err(_) => {
            println!("Container '{}' doesn't exist, creating...", name);

            let create_options = CreateContainerOptions {
                name: Some(name.to_string()),
                platform: String::new(),
            };
            let create_body = ContainerCreateBody {
                image: Some(service.image.clone()),
                ..Default::default()
            };
            docker
                .create_container(Some(create_options), create_body)
                .await?;

            return start_blocking(&docker, name).await;
        }
    }
}

pub async fn stop_service(docker: &Docker, name: &str) -> Result<(), RuntimeError> {
    let docker = Docker::connect_with_local_defaults().unwrap();
    docker
        .stop_container(name, None::<StopContainerOptions>)
        .await?;
    Ok(())
}

async fn start_blocking(docker: &Docker, name: &str) -> Result<(), RuntimeError> {
    docker
        .start_container(
            name,
            None::<bollard::query_parameters::StartContainerOptions>,
        )
        .await?;
    for attempt in 1..=5 {
        tokio::time::sleep(std::time::Duration::from_secs(5)).await;
        match docker
            .inspect_container(name, None::<InspectContainerOptions>)
            .await
        {
            Ok(info) => {
                let running = info.state.as_ref().and_then(|s| s.running).unwrap_or(false);
                if running {
                    println!("Container '{}' has started.", name);
                    return Ok(());
                }
            }
            Err(_) => todo!(),
        }
    }
    Err(RuntimeError::StartTimeout(name.to_string()))
}
