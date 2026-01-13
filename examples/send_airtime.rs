use africastalking::{
    AfricasTalkingClient, AfricasTalkingError, Config, Environment, Result,
    airtime::{AirtimeRecipient, SendAirtimeRequest},
};

#[tokio::main]
async fn main() -> Result<()> {
    // Load .env (ignoring “file not found” errors)
    dotenvy::dotenv().ok();

    // Now you can read env vars:
    let api_key = std::env::var("AFRICASTALKING_API_KEY").map_err(|_| {
        AfricasTalkingError::Config("AFRICASTALKING_API_KEY config not set".to_string())
    })?;
    let username = std::env::var("AFRICASTALKING_USERNAME").map_err(|_| {
        AfricasTalkingError::Config("AFRICASTALKING_USERNAME config not set".to_string())
    })?;

    let config = Config::new(api_key, username.clone()).environment(Environment::Production);

    let client = AfricasTalkingClient::new(config).unwrap();

    let airtime = client.airtime();

    // send airtime
    let request = SendAirtimeRequest {
        user_name: "rust-sdk".to_string(),
        recipients: vec![AirtimeRecipient::new(
            "+254717135176",
            "5",
            africastalking::Currency::Kes,
        )],
    };

    println!("Sending airtime..."); 
    let send_airtime_response = airtime.send(request).await?;
    println!("{send_airtime_response:#?}");

    Ok(())
}
