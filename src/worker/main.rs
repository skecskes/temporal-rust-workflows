use log::{error, info, LevelFilter};
use money_transfer_project_template_rust::activity::MoneyTransferActivities;
use money_transfer_project_template_rust::shared::{
    MONEY_TRANSFER_TASK_QUEUE_NAME, NAMESPACE, TEMPORAL_URL,
};
use money_transfer_project_template_rust::workflow::MoneyTransferWorkflow;
use simple_logger::SimpleLogger;
use temporalio_client::{Client, ClientOptions, Connection, ConnectionOptions, Url};
use temporalio_sdk::{Runtime, Worker, WorkerOptions};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    SimpleLogger::new()
        .with_level(LevelFilter::Info)
        .init()
        .unwrap();

    let runtime = Runtime::from_current_tokio(Default::default())?;

    let connection =
        Connection::connect(ConnectionOptions::new(Url::try_from(TEMPORAL_URL)?).build()).await?;
    let client = Client::new(connection, ClientOptions::new(NAMESPACE).build())?;

    let worker_options = WorkerOptions::new(MONEY_TRANSFER_TASK_QUEUE_NAME)
        .register_workflow::<MoneyTransferWorkflow>()?
        .register_activities(MoneyTransferActivities)
        .build();

    let mut worker = Worker::new(&runtime, client, worker_options)?;

    match worker.run().await {
        Ok(_) => info!("Worker finished succesfully"),
        Err(e) => error!("Error occur while running worker: {}", e),
    }
    Ok(())
}
