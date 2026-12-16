use std::time::Duration;

use log::info;
use temporalio_macros::{workflow, workflow_methods};
use temporalio_sdk::{ActivityOptions, WorkflowContext, WorkflowResult};

use crate::activity::MoneyTransferActivities;
use crate::shared::PaymentDetails;

#[workflow]
#[derive(Default)]
pub struct MoneyTransferWorkflow;

#[workflow_methods]
impl MoneyTransferWorkflow {
    #[run(name = "money_transfer")]
    pub async fn run(ctx: &mut WorkflowContext<Self>, payment_details: PaymentDetails) -> WorkflowResult<()> {
        let withdraw_tx = ctx
            .execute_activity(
                MoneyTransferActivities::withdraw,
                payment_details.clone(),
                ActivityOptions::start_to_close_timeout(Duration::from_secs(5)),
            )
            .await?;
        info!("withdraw_activity completed successfully: {}", withdraw_tx);

        let deposit_tx = ctx
            .execute_activity(
                MoneyTransferActivities::deposit,
                payment_details,
                ActivityOptions::start_to_close_timeout(Duration::from_secs(5)),
            )
            .await?;
        info!("deposit_activity completed successfully: {}", deposit_tx);

        Ok(())
    }
}
