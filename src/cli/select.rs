use inquire::Select as InquireSelect;

pub struct Select {
    options: Vec<Option>,
}

impl Select {
    pub fn new(options: Vec<Option>) -> Self {
        Self { options }
    }

    pub fn prompt(&self, prompt: &str) -> Result<String, String> {
        let labels = self.options.iter().map(|it| it.label.clone()).collect();
        let selection = InquireSelect::new(&prompt, labels)
            .without_filtering()
            .without_help_message()
            .prompt();

        match selection {
            Ok(selection) => {
                let option = self.options.iter().find(|it| it.label == selection);
                match option {
                    Some(option) => return Ok(option.key.clone()),
                    None => return Err("invalid selection".to_string()),
                }
            }
            Err(_) => return Err("invalid selection".to_string()),
        }
    }
}

#[derive(Clone)]
pub struct Option {
    pub key: String,
    pub label: String,
}

impl Option {
    pub fn new(key: &str, label: &str) -> Self {
        Self {
            key: key.to_string(),
            label: label.to_string(),
        }
    }
}
