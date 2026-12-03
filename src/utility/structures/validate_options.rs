/// Options for a single `validate_email_with_options` call.
///
/// `#[non_exhaustive]`: options are added over time, so build it from
/// `ZBValidateOptions::default()` and assign fields. Outside this crate it cannot
/// be built with a struct literal (not even with `..Default::default()`): use
/// `let mut options = ZBValidateOptions::default();` and assign the fields.
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct ZBValidateOptions {
    pub timeout: Option<u16>,
    pub activity_data: Option<bool>,
    pub verify_plus: Option<bool>,
    /// Adds `domain_website_exists`, `domain_registrant_company_name` and
    /// `domain_detected_services` to the response.
    pub domain_info: Option<bool>,
    /// Waits for the domain lookup to finish before answering, so `domain_info` data and
    /// `domain_detected_services` are filled in. Only takes effect with `domain_info: Some(true)`
    /// and can add up to about 30 seconds: keep the HTTP timeout at 60 seconds or more (the
    /// default is 120). Sent as `await=true|false` only when set. Single validate only; it is
    /// never sent on `batch_validate`.
    pub await_domain_info: Option<bool>,
    /// Processes a greylisted address again instead of returning it as unknown.
    pub greylist_processing: Option<bool>,
    /// Where the result is sent once ready. Only valid with `greylist_processing: Some(true)`.
    pub callback_url: Option<String>,
    pub use_post: bool,
}
