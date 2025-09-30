use chrono::{NaiveDate, Weekday};
use inquire::DateSelect as InquireDateSelect;

pub struct DateSelect {}

impl DateSelect {
    pub fn new() -> Self {
        Self {}
    }
    pub fn prompt(&self, prompt: &str) -> Result<NaiveDate, String> {
        let today = NaiveDate::from(chrono::Local::now().naive_local());

        let date = InquireDateSelect::new(prompt)
            .with_starting_date(today)
            .with_week_start(Weekday::Mon)
            .without_help_message()
            .prompt();

        match date {
            Ok(date) => return Ok(date),
            Err(_) => return Err("invalid date".to_string()),
        }
    }
}
