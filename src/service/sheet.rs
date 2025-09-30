use google_sheets4::{self as sheets4, api::ValueRange};
use sheets4::{Sheets, oauth2, oauth2::ServiceAccountAuthenticator};

// is not secret
const SPREADSHEET_ID: &str = "1wNtfNZLxNSzUmaXzSqnVf_8AzhTI5XK2lDZVoCcrWBA";

pub struct Sheet {
    hub: Sheets<hyper_rustls::HttpsConnector<hyper::client::HttpConnector>>,
}

impl Sheet {
    pub async fn new() -> Self {
        let connector = hyper::Client::builder().build(
            hyper_rustls::HttpsConnectorBuilder::new()
                .with_native_roots()
                .https_only()
                .enable_http1()
                .build(),
        );

        let credentials = oauth2::read_service_account_key("./keys.json")
            .await
            .expect("read credentials");

        let auth = ServiceAccountAuthenticator::builder(credentials)
            .build()
            .await
            .expect("build authenticator");

        let hub = Sheets::new(connector, auth);

        return Sheet { hub };
    }

    pub async fn get_column(&self, column: &str) -> Result<Vec<String>, String> {
        let full_column = format!("{}1:{}", column, column);
        let result = self
            .hub
            .spreadsheets()
            .values_get(SPREADSHEET_ID, full_column.as_str())
            .doit()
            .await;

        return match result {
            Err(err) => Err(err.to_string()),
            Ok(result) => {
                if let Some(values) = result.1.values {
                    return Ok(values
                        .iter()
                        .filter(|v| !v.is_empty())
                        .flatten()
                        .map(|v| v.as_str().unwrap().to_string())
                        .collect::<Vec<_>>());
                }

                Ok(vec![])
            }
        };
    }

    pub async fn get_rows(&self, range: &str) -> Result<Vec<Vec<String>>, String> {
        let result = self
            .hub
            .spreadsheets()
            .values_get(SPREADSHEET_ID, range)
            .doit()
            .await;

        return match result {
            Err(err) => Err(err.to_string()),
            Ok(result) => {
                if let Some(values) = result.1.values {
                    return Ok(values
                        .iter()
                        .map(|v| v.iter().map(|v| v.as_str().unwrap().to_string()).collect())
                        .collect::<Vec<_>>());
                }

                Ok(vec![])
            }
        };
    }

    pub async fn update_row(&self, row: u32, values: Vec<String>) -> Result<(), String> {
        let row = format!("A{}", row);
        let values = values
            .iter()
            .map(|s| vec![serde_json::Value::String(s.to_string())])
            .collect::<Vec<_>>();

        let request = ValueRange {
            range: Some(row.clone()),
            major_dimension: Some("COLUMNS".to_string()),
            values: Some(values),
        };

        let result = self
            .hub
            .spreadsheets()
            .values_update(request, SPREADSHEET_ID, row.as_str())
            .value_input_option("USER_ENTERED")
            .doit()
            .await;

        return match result {
            Err(err) => Err(err.to_string()),
            Ok(_) => Ok(()),
        };
    }

    pub async fn append_row(&self, values: Vec<String>) -> Result<(), String> {
        let row = "A1".to_string();
        let values = values
            .iter()
            .map(|s| vec![serde_json::Value::String(s.to_string())])
            .collect::<Vec<_>>();

        let request = ValueRange {
            range: Some(row.clone()),
            major_dimension: Some("COLUMNS".to_string()),
            values: Some(values),
        };

        let result = self
            .hub
            .spreadsheets()
            .values_append(request, SPREADSHEET_ID, row.as_str())
            .value_input_option("USER_ENTERED")
            .doit()
            .await;

        return match result {
            Err(err) => Err(err.to_string()),
            Ok(_) => Ok(()),
        };
    }

    pub async fn clear_row(&self, row: u32) -> Result<(), String> {
        return self
            .update_row(
                row,
                vec![
                    "".to_string(),
                    "".to_string(),
                    "".to_string(),
                    "".to_string(),
                ],
            )
            .await;
    }
}
