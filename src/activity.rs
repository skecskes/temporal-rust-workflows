use anyhow::Error;
use log::info;
use temporalio_macros::activities;
use temporalio_sdk::activities::{ActivityContext, ActivityError};

use crate::banking_client::BankingService;
use crate::shared::PaymentDetails;

pub struct MoneyTransferActivities;

#[activities]
impl MoneyTransferActivities {
    #[activity(name = "withdraw_activity")]
    pub async fn withdraw(_ctx: ActivityContext, data: PaymentDetails) -> Result<String, ActivityError> {
        info!("Start withdraw of {} from account {}\n\n", data.amount, data.source_account);

        let bank = BankingService { hostname: "bank-api.example.com" };
        bank.withdraw(&data.source_account, data.amount).map_err(to_activity_error)
    }

    #[activity(name = "deposit_activity")]
    pub async fn deposit(_ctx: ActivityContext, data: PaymentDetails) -> Result<String, ActivityError> {
        info!("Start deposit of {} to account {}\n\n", data.amount, data.source_account);

        let bank = BankingService { hostname: "bank-api.example.com" };
        bank.deposit(&data.source_account, data.amount).map_err(to_activity_error)
    }
}

fn to_activity_error(e: Error) -> ActivityError {
    ActivityError::from(e)
}
