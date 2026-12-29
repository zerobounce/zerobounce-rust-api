use chrono::NaiveDate;
use serde::Deserialize;

use crate::utility::structures::custom_deserialize::{deserialize_only_date, null_as_default};
use crate::utility::structures::custom_deserialize::deserialize_stringified_uint;

#[derive(Clone, Debug, Deserialize)]
/// LIVE: the API returns only the counters that apply to the account and the
/// date range asked for — `sub_status_gold` and
/// `sub_status_role_based_accept_all` are absent from an ordinary response.
/// Deserializing them as required fields failed the whole call, so every
/// counter defaults to 0 and a counter added later is ignored rather than
/// fatal.
///
/// `#[non_exhaustive]`: a counter added to this struct later is not a breaking
/// change. Values come from the API (or from `serde_json` in tests).
#[non_exhaustive]
pub struct ApiUsage {
    #[serde(default, deserialize_with = "null_as_default")]
    pub total: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub status_valid: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub status_invalid: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub status_catch_all: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub status_do_not_mail: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub status_spamtrap: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub status_unknown: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub sub_status_toxic: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub sub_status_disposable: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub sub_status_role_based: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub sub_status_possible_trap: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub sub_status_global_suppression: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub sub_status_timeout_exceeded: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub sub_status_mail_server_temporary_error: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub sub_status_mail_server_did_not_respond: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub sub_status_greylisted: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub sub_status_antispam_system: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub sub_status_does_not_accept_mail: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub sub_status_exception_occurred: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub sub_status_failed_syntax_check: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub sub_status_mailbox_not_found: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub sub_status_unroutable_ip_address: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub sub_status_possible_typo: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub sub_status_no_dns_entries: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub sub_status_role_based_catch_all: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub sub_status_accept_all: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub sub_status_mailbox_quota_exceeded: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub sub_status_forcible_disconnect: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub sub_status_failed_smtp_connection: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub sub_status_mx_forward: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub sub_status_alternate: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub sub_status_allowed: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub sub_status_blocked: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub sub_status_gold: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub sub_status_role_based_accept_all: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub sub_status_leading_period_removed: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub sub_status_alias_address: u64,

    #[serde(deserialize_with="deserialize_only_date")]
    pub start_date: NaiveDate,

    #[serde(deserialize_with="deserialize_only_date")]
    pub end_date: NaiveDate,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ActivityData {
    #[serde(deserialize_with = "null_as_default")]
    pub found: bool,

    /// The day count. The API caps it and answers `"365+"`, which is 365 here;
    /// `ZeroBounce::get_activity_data_with_text` also returns the API's own text.
    #[serde(deserialize_with="deserialize_stringified_uint")]
    pub active_in_days: Option<u128>,
}

/// The `active_in_days` of an activity answer as the API sent it.
#[derive(Deserialize)]
pub(crate) struct ActivityDaysText {
    pub(crate) active_in_days: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ScoreEmailResponse {
    #[serde(deserialize_with = "null_as_default")]
    pub email: String,
    #[serde(deserialize_with = "null_as_default")]
    pub score: i64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DomainFormats {
    #[serde(deserialize_with = "null_as_default")]
    pub format: String,
    #[serde(deserialize_with = "null_as_default")]
    pub confidence: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct FindEmailResponse {
    #[serde(deserialize_with = "null_as_default")]
    pub email: String,
    #[serde(deserialize_with = "null_as_default")]
    pub domain: String,
    #[serde(deserialize_with = "null_as_default")]
    pub format: String,
    #[serde(deserialize_with = "null_as_default")]
    pub status: String,
    #[serde(deserialize_with = "null_as_default")]
    pub sub_status: String,
    #[serde(deserialize_with = "null_as_default")]
    pub confidence: String,
    #[serde(deserialize_with = "null_as_default")]
    pub did_you_mean: String,
    #[serde(deserialize_with = "null_as_default")]
    pub failure_reason: String,
    #[serde(deserialize_with = "null_as_default")]
    pub other_domain_formats: Vec<DomainFormats>,
}

/// Response structure for the new find_email_v2 API endpoint.
/// This structure matches the new API response format which includes
/// `email_confidence` and `company_name` fields.
#[derive(Clone, Debug, Deserialize)]
pub struct FindEmailResponseV2 {
    #[serde(deserialize_with = "null_as_default")]
    pub email: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub domain: String,
    #[serde(rename = "email_confidence", default, deserialize_with = "null_as_default")]
    pub confidence: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub company_name: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub did_you_mean: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub failure_reason: String,
}

/// Response structure for the new domain_search_v2 API endpoint.
/// This structure matches the domain search API response format which includes
/// `format`, `confidence`, and `other_domain_formats` fields.
#[derive(Clone, Debug, Deserialize)]
pub struct DomainSearchResponseV2 {
    #[serde(default, deserialize_with = "null_as_default")]
    pub domain: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub company_name: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub format: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub confidence: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub did_you_mean: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub failure_reason: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub other_domain_formats: Vec<DomainFormats>,
}

/// JSON names of [`DomainSearchResponseV2`]'s fields. A body with none of them
/// is not a domain search answer.
pub(crate) const DOMAIN_SEARCH_V2_FIELD_NAMES: [&str; 7] = [
    "domain",
    "company_name",
    "format",
    "confidence",
    "did_you_mean",
    "failure_reason",
    "other_domain_formats",
];


#[cfg(test)]
mod tests {
    use super::*;
    use crate::utility::mock_constants::API_USAGE_RESPONSE;
    use crate::utility::mock_constants::ACTIVITY_DATA_RESPONSE_ACTIVE;
    use crate::utility::mock_constants::ACTIVITY_DATA_RESPONSE_INACTIVE;
    use crate::utility::mock_constants::MOCK_FIND_MAIL_INVALID;
    use crate::utility::mock_constants::MOCK_FIND_MAIL_VALID;

    #[test]
    fn the_domain_search_field_names_are_the_struct_fields() {
        let all = serde_json::json!({
            "domain": 1, "company_name": 1, "format": 1, "confidence": 1,
            "did_you_mean": 1, "failure_reason": 1, "other_domain_formats": 1,
        });
        let mut names: Vec<&str> = all.as_object().unwrap().keys().map(String::as_str).collect();
        let mut listed = DOMAIN_SEARCH_V2_FIELD_NAMES.to_vec();
        names.sort_unstable();
        listed.sort_unstable();
        assert_eq!(names, listed);
        // Each listed name is a field serde reads (a wrong type fails it).
        for name in DOMAIN_SEARCH_V2_FIELD_NAMES {
            let body = serde_json::json!({ name: [1, 2, 3, {"x": 1}] });
            assert!(serde_json::from_value::<DomainSearchResponseV2>(body).is_err(), "{name}");
        }
    }

    #[test]
    fn parse_activity_date_without_amount() {
        let activity_data_res = serde_json::from_str::<ActivityData>(
            ACTIVITY_DATA_RESPONSE_INACTIVE
        );
        assert!(activity_data_res.is_ok(), "error: {}", activity_data_res.unwrap_err());

        let activity_data = activity_data_res.unwrap();
        assert!(!activity_data.found);
        assert_eq!(activity_data.active_in_days, None);
    }

    #[test]
    fn parse_activity_date_with_amount() {
        let activity_data_res: serde_json::Result<ActivityData> = serde_json::from_str(ACTIVITY_DATA_RESPONSE_ACTIVE);
        assert!(activity_data_res.is_ok());

        let activity_data = activity_data_res.unwrap();
        assert!(activity_data.found);
        assert_eq!(activity_data.active_in_days, Some(180));
    }

    #[test]
    fn parse_activity_data_with_a_capped_amount() {
        let parse = |days: &str| {
            serde_json::from_str::<ActivityData>(&format!(r#"{{"found":true,"active_in_days":"{days}"}}"#))
        };
        assert_eq!(parse("365+").unwrap().active_in_days, Some(365));
        for bad in ["+", "365++", "many", ""] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn parse_api_usage() {
        let api_usage: serde_json::Result<ApiUsage> = serde_json::from_str(API_USAGE_RESPONSE);
        assert!(api_usage.is_ok());

        let api_usage_obj = api_usage.unwrap();
        let expected_start_date = NaiveDate::from_ymd_opt(2010, 1, 12).unwrap();
        let expected_end_date = NaiveDate::from_ymd_opt(2030, 12, 1).unwrap();
        assert_eq!(api_usage_obj.start_date, expected_start_date);
        assert_eq!(api_usage_obj.end_date, expected_end_date);
    }

    #[test]
    fn parse_find_mail_invalid_status() {
        let find_mail: serde_json::Result<FindEmailResponse> = serde_json::from_str(MOCK_FIND_MAIL_INVALID);
        assert!(find_mail.is_ok());

        let find_mail_object = find_mail.unwrap();
        assert_eq!(find_mail_object.email, "");
        assert_eq!(find_mail_object.other_domain_formats.len(), 0);
    }

    #[test]
    fn parse_find_mail_valid_status() {
        let find_mail: serde_json::Result<FindEmailResponse> = serde_json::from_str(MOCK_FIND_MAIL_VALID);
        assert!(find_mail.is_ok());

        let find_mail_object = find_mail.unwrap();
        assert_eq!(find_mail_object.email, "john.doe@example.com");
        assert_eq!(find_mail_object.other_domain_formats.len(), 2);
        assert_eq!(find_mail_object.other_domain_formats[0].confidence, "high");
        assert_eq!(find_mail_object.other_domain_formats[1].confidence, "medium");
    }


}
