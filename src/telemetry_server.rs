use tonic::{transport::Server, Request, Response, Status};
use tokio_stream::Stream;
use std::pin::Pin;
use telemetry::telemetry_server::{Telemetry, TelemetryServer};
use telemetry::{MemoryShapeResponse, MetricRequest};
use tokio::time::{self, Duration};
use std::time::{SystemTime, UNIX_EPOCH};

pub mod telemetry {
    tonic::include_proto!("telemetry");
}

#[derive(Debug, Default)]
pub struct MyTelemetry {}

#[tonic::async_trait]
impl Telemetry for MyTelemetry {
    type StreamMetricsStream = Pin<Box<dyn Stream<Item = Result<MemoryShapeResponse, Status>> + Send>>;

    async fn stream_metrics(
        &self,
        request: Request<MetricRequest>,
    ) -> Result<Response<Self::StreamMetricsStream>, Status> {
        println!("Got a request from: {:?}", request.into_inner().client_id);

        let output = async_stream::try_stream! {
            let mut interval = time::interval(Duration::from_millis(500));
            loop {
                interval.tick().await;
                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_secs();
                
                let resp = MemoryShapeResponse {
                    size: 4096,
                    align: 64,
                    freq: rand::random::<u64>() % 100,
                    hot: rand::random::<bool>(),
                    timestamp: now,
                };

                yield resp;
            }
        };

        Ok(Response::new(Box::pin(output) as Self::StreamMetricsStream))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "[::1]:50051".parse()?;
    let telemetry_service = MyTelemetry::default();

    println!("TelemetryServer listening on {}", addr);

    Server::builder()
        .add_service(TelemetryServer::new(telemetry_service))
        .serve(addr)
        .await?;

    Ok(())
}
