use std::env;
use zero_bounce::ZeroBounce;
use zero_bounce::utility::ZBResult;

// Shows the deprecated call; see the *_v2 examples for its replacement.
#[allow(deprecated)]
fn main() -> ZBResult<()> {
    // Load environment variables from .env file
    dotenvy::dotenv().ok();
    
    // Get API key from environment variable (standard: ZEROBOUNCE_API_KEY; legacy: ZERO_BOUNCE_API_KEY)
    let api_key = env::var("ZEROBOUNCE_API_KEY")
        .or_else(|_| env::var("ZERO_BOUNCE_API_KEY"))
        .expect("ZEROBOUNCE_API_KEY (or ZERO_BOUNCE_API_KEY) must be set in .env file");
    
    let domain_search = ZeroBounce::new(&api_key)
        .domain_search("example.com")?;

    println!("Response: {:#?}", domain_search);
    Ok(())
}