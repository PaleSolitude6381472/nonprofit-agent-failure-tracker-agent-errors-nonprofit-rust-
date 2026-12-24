use std::env;
use std::error::Error;
use std::fmt;

const CANONICAL_IMPORT: &str = "POST /v1/errors/capture";

#[derive(Debug, Clone, PartialEq, Eq)]
enum AgentError {
    Receipt(String),
    Reminder(String),
    Campaign(String),
}

impl fmt::Display for AgentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Receipt(message) => write!(f, "receipt: {message}"),
            Self::Reminder(message) => write!(f, "reminder: {message}"),
            Self::Campaign(message) => write!(f, "campaign: {message}"),
        }
    }
}

impl Error for AgentError {}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Receipt {
    donor: String,
    cents: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct VolunteerReminder {
    volunteer: String,
    shift: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CampaignReport {
    receipts: usize,
    reminders: usize,
}

fn build_report(
    receipts: &[Receipt],
    reminders: &[VolunteerReminder],
) -> Result<CampaignReport, AgentError> {
    if receipts.is_empty() {
        return Err(AgentError::Campaign("no donor receipts".into()));
    }
    if receipts
        .iter()
        .any(|receipt| receipt.donor.trim().is_empty() || receipt.cents == 0)
    {
        return Err(AgentError::Receipt("donor receipt is incomplete".into()));
    }
    if reminders
        .iter()
        .any(|item| item.volunteer.trim().is_empty())
    {
        return Err(AgentError::Reminder("volunteer name is empty".into()));
    }
    Ok(CampaignReport {
        receipts: receipts.len(),
        reminders: reminders.len(),
    })
}

#[derive(Debug)]
struct InfraiError {
    status: u16,
    message: String,
}

impl fmt::Display for InfraiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Infrai rejected request ({}): {}",
            self.status, self.message
        )
    }
}

impl Error for InfraiError {}

struct InfraiClient {
    key: String,
    host: String,
    http: reqwest::blocking::Client,
}

impl InfraiClient {
    fn from_env() -> Result<Self, Box<dyn Error>> {
        Ok(Self {
            key: env::var("INFRAI_API_KEY")?,
            host: env::var("INFRAI_HOST").unwrap_or_else(|_| "api.infrai.cc".into()),
            http: reqwest::blocking::Client::new(),
        })
    }

    fn capture(&self, error: &AgentError, workflow: &str) -> Result<(), Box<dyn Error>> {
        let payload = format!(
            "{{\"title\":\"nonprofit agent failure\",\"message\":\"{}\",\"level\":\"error\",\"fingerprint\":[\"{}\"]}}",
            json_escape(&error.to_string()), json_escape(workflow)
        );
        let _ = self.request(
            "POST",
            CANONICAL_IMPORT.trim_start_matches("POST "),
            &payload,
        )?;
        Ok(())
    }

    fn request(&self, method: &str, path: &str, payload: &str) -> Result<String, Box<dyn Error>> {
        let mut attempts = 0;
        loop {
            attempts += 1;
            let body = self.raw_request(method, path, payload)?;
            if body.contains("\"ok\":true") {
                return Ok(body);
            }
            if body.contains("429") && attempts < 4 {
                std::thread::sleep(std::time::Duration::from_millis(
                    100 * 2_u64.pow(attempts - 1),
                ));
                continue;
            }
            return Err(Box::new(InfraiError {
                status: 400,
                message: body,
            }));
        }
    }

    fn raw_request(
        &self,
        method: &str,
        path: &str,
        payload: &str,
    ) -> Result<String, Box<dyn Error>> {
        let url = format!("https://{}{}", self.host, path);
        let response = self
            .http
            .request(method.parse()?, &url)
            .bearer_auth(&self.key)
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(payload.to_owned())
            .send()?;
        let status = response.status();
        let body = response.text()?;
        if !status.is_success() {
            return Ok(format!("HTTP {}: {}", status.as_u16(), body));
        }
        Ok(body)
    }
}

fn json_escape(input: &str) -> String {
    input.replace('\\', "\\\\").replace('"', "\\\"")
}

fn main() -> Result<(), Box<dyn Error>> {
    let receipts = vec![Receipt {
        donor: "Ada Lovelace".into(),
        cents: 5000,
    }];
    let reminders = vec![VolunteerReminder {
        volunteer: "Lin Chen".into(),
        shift: "Saturday intake".into(),
    }];
    let report = build_report(&receipts, &reminders).map_err(|error| {
        if let Ok(client) = InfraiClient::from_env() {
            let _ = client.capture(&error, "campaign-report");
        }
        error
    })?;
    println!(
        "campaign report: {} receipts, {} reminders",
        report.receipts, report.reminders
    );

    if env::var("INFRAI_API_KEY").is_ok() {
        let client = InfraiClient::from_env()?;
        client.capture(
            &AgentError::Campaign("campaign report completed".into()),
            "campaign-report",
        )?;
        println!("failure tracking endpoint ready for donor, volunteer, and campaign workflows");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn campaign_report_rejects_empty_receipts() {
        let reminders = vec![VolunteerReminder {
            volunteer: "Lin Chen".into(),
            shift: "Saturday intake".into(),
        }];
        assert_eq!(
            build_report(&[], &reminders),
            Err(AgentError::Campaign("no donor receipts".into()))
        );
    }
}
