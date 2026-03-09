use telemetry::telemetry_client::TelemetryClient;
use telemetry::MetricRequest;

pub mod telemetry {
    tonic::include_proto!("telemetry");
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = TelemetryClient::connect("http://[::1]:50051").await?;

    let request = tonic::Request::new(MetricRequest {
        client_id: "Droid-01".into(),
    });

    let mut stream = client.stream_metrics(request).await?.into_inner();

    println!("--- Receiving Real-time Telemetry ---");
    while let Some(response) = stream.message().await? {
        println!(
            "[{}] Size: {} | Align: {} | Freq: {} | Hot: {}",
            response.timestamp, response.size, response.align, response.freq, response.hot
        );
    }

    Ok(())
}
