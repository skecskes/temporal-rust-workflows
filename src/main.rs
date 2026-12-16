use anyhow::{self, bail};
use money_transfer_project_template_rust::shared::{
    PaymentDetails, MONEY_TRANSFER_TASK_QUEUE_NAME, NAMESPACE, TEMPORAL_URL, WORKFLOW_NAME,
};
use money_transfer_project_template_rust::workflow::MoneyTransferWorkflow;
use temporalio_client::{
    Client, ClientOptions, Connection, ConnectionOptions, Url, WorkflowGetResultOptions,
    WorkflowStartOptions,
};
mod banking_client;
use log::{error, info, LevelFilter};
use simple_logger::SimpleLogger;

use actix_web::{
    post,
    web::{self},
    App, HttpResponse, HttpServer, ResponseError, Result,
};
use derive_more::Display;

#[derive(Debug, Display)]
pub enum WorkflowError {
    #[display(fmt = "Workflow Failure")]
    WorkflowFailure,
}

impl ResponseError for WorkflowError {
    fn error_response(&self) -> HttpResponse {
        match self {
            WorkflowError::WorkflowFailure => HttpResponse::InternalServerError().finish(),
        }
    }
}

#[post("/transfer")]
pub async fn transfer(input: web::Json<PaymentDetails>) -> Result<HttpResponse, WorkflowError> {
    match start_workflow(input.into_inner()).await {
        Ok(_) => Ok(HttpResponse::Ok().body("Success!")),
        Err(_) => Err(WorkflowError::WorkflowFailure),
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    SimpleLogger::new()
        .with_level(LevelFilter::Info)
        .init()
        .unwrap();

    return HttpServer::new(|| {
        App::new()
            .wrap(actix_cors::Cors::permissive())
            .wrap(actix_web::middleware::Logger::default())
            .service(transfer)
    })
    .bind(("127.0.0.1", 8000))?
    .run()
    .await;
}

pub enum WorkflowResult {
    Success,
    Failure(String),
}

pub async fn start_workflow(input: PaymentDetails) -> Result<WorkflowResult, anyhow::Error> {
    let connection = Connection::connect(
        ConnectionOptions::new(Url::try_from(TEMPORAL_URL).unwrap()).build(),
    )
    .await
    .expect("Must connect");
    let client = Client::new(connection, ClientOptions::new(NAMESPACE).build())
        .expect("Must create client");

    info!(
        "Starting transfer of {} from account {} to account {}",
        input.amount, input.source_account, input.target_account
    );

    let wf_exec_res = client
        .start_workflow(
            MoneyTransferWorkflow::run,
            input,
            WorkflowStartOptions::new(MONEY_TRANSFER_TASK_QUEUE_NAME, WORKFLOW_NAME).build(),
        )
        .await;

    match wf_exec_res {
        Ok(handle) => {
            if handle
                .get_result(WorkflowGetResultOptions::default())
                .await
                .is_ok()
            {
                info!("Workflow executed sucessfully")
            } else {
                error!("Workflow failed");
                return Ok(WorkflowResult::Failure("Failed!".to_owned()));
            }
        }
        Err(status) => {
            bail!("Error executing workflow: {}", status);
        }
    }

    return Ok(WorkflowResult::Success);
}
