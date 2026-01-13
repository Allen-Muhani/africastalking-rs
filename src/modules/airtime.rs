// src/modules/airtime.rs
//! Airtime module implementation

use crate::{Currency, client::AfricasTalkingClient, error::Result};
use serde::{Deserialize, Serialize};

/// Airtime module for sending airtime
#[derive(Debug, Clone)]
pub struct AirtimeModule {
    client: AfricasTalkingClient,
}

impl AirtimeModule {
    pub(crate) fn new(client: AfricasTalkingClient) -> Self {
        Self { client }
    }

    /// Send airtime to recipients
    pub async fn send(&self, request: SendAirtimeRequest) -> Result<SendAirtimeResponse> {
        println!("Sending airtime request: {request:#?}");
        self.client
            .post_json("/version1/airtime/send", &request)
            .await
    }

    /**
     * Find the status of an airtime transaction by its ID.
     * @param transaction_id The ID of the transaction to query.
     * @returns A Result containing the TransactionStatusResponse or an error.
     */
    pub async fn find_transaction_status(
        &self,
        transaction_id: String,
    ) -> Result<TransactionStatusResponse> {
        let user_name = self.client.config.username.clone();
        let endpoint =
            format!("/query/transaction/find?username={user_name}&transactionId={transaction_id}");

        self.client.get(&endpoint).await
    }
}

#[derive(Debug, Serialize)]
pub struct SendAirtimeRequest {
    #[serde(rename = "username")]
    pub user_name: String,
    pub recipients: Vec<AirtimeRecipient>,
}

#[derive(Debug, Serialize)]
pub struct AirtimeRecipient {
    #[serde(rename = "phoneNumber")]
    pub phone_number: String,
    // #[serde(rename = "currencyCode")]
    // pub currency_code: String,
    pub amount: String,
}

impl AirtimeRecipient {
    pub fn new<S: Into<String>>(phone_number: S, amount: u128, currency: Currency) -> Self {
        Self {
            phone_number: phone_number.into(),
            // currency_code: currency.as_str().to_string(),
            amount: amount.to_string() + " " + currency.as_str(),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct SendAirtimeResponse {
    #[serde(rename = "errorMessage")]
    pub error_message: String,
    #[serde(rename = "numSent")]
    pub num_sent: u32,
    #[serde(rename = "totalAmount")]
    pub total_amount: String,
    #[serde(rename = "totalDiscount")]
    pub total_discount: String,
    #[serde(rename = "responses")]
    pub responses: Vec<AirtimeResponse>,
}

#[derive(Debug, Deserialize)]
pub struct AirtimeResponse {
    #[serde(rename = "phoneNumber")]
    pub phone_number: String,
    #[serde(rename = "amount")]
    pub amount: String,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "requestId")]
    pub request_id: String,
    #[serde(rename = "discount")]
    pub discount: String,
    #[serde(rename = "errorMessage")]
    pub error_message: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub enum TransactionStatus {
    Queued,
    Sent,
    Success,
    #[default]
    Failed,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TransactionStatusResponse {
    #[serde(default)]
    pub status: TransactionStatus,
}
