use chrono::NaiveDate;

mod prompt {
    use chrono::NaiveDate;

    use crate::cli::{
        date_select::DateSelect,
        number::Number,
        select::{Option, Select},
    };

    pub fn command() -> Result<String, String> {
        let select = Select::new(vec![
            Option::new("add", "Добавить"),
            Option::new("remove", "Удалить"),
            Option::new("update", "Исправить"),
        ]);

        let selection = select.prompt("Действие")?;
        return Ok(selection);
    }

    pub fn category() -> Result<String, String> {
        let select = Select::new(vec![
            Option::new("products", "Продукты"),
            Option::new("entertainment", "Развлечения"),
            Option::new("education", "Образование"),
            Option::new("living", "Проживание"),
            Option::new("utilities", "Бытовые расходы"),
            Option::new("other", "Другое"),
        ]);

        let selection = select.prompt("Категория")?;
        return Ok(selection);
    }

    pub fn date() -> Result<NaiveDate, String> {
        let date = DateSelect::new().prompt("Дата")?;
        return Ok(date);
    }

    pub fn amount() -> Result<f32, String> {
        let amount = Number::new().prompt("Сумма в рублях:")?;
        return Ok(amount);
    }
}

#[derive(Debug)]
#[allow(dead_code)]
pub struct Expense {
    pub amount: f32,
    pub category: String,
    pub date: NaiveDate,
}

impl Expense {
    fn new(amount: f32, category: String, date: NaiveDate) -> Self {
        Self {
            amount,
            category,
            date,
        }
    }
}

pub fn prompt() -> Result<(String, Expense), String> {
    let command = prompt::command()?;
    let expense = Expense::new(prompt::amount()?, prompt::category()?, prompt::date()?);

    Ok((command, expense))
}
