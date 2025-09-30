use chrono::NaiveDate;

pub enum Command {
    Add,
    Remove,
}

use crate::cli::{
    date_select::DateSelect,
    number::Number,
    select::{Option, Select},
    text::Text,
};

pub fn command() -> Result<Command, String> {
    let select = Select::new(vec![
        Option::new("add".to_string(), "Добавить".to_string()),
        Option::new("remove".to_string(), "Удалить".to_string()),
        Option::new("update".to_string(), "Исправить".to_string()),
    ]);

    let selection = select.prompt("Действие")?;
    return match selection.as_str() {
        "add" => Ok(Command::Add),
        "remove" => Ok(Command::Remove),
        _ => Err("Unknown command".to_string()),
    };
}

pub fn category(categories: Vec<String>) -> Result<String, String> {
    let categories = categories
        .iter()
        .map(|it| Option::new(it.clone(), it.clone()))
        .collect::<Vec<_>>();

    let select = Select::new(categories);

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

pub fn comment() -> Result<String, String> {
    let comment = Text::new().prompt("Комментарий (опционально):")?;
    return Ok(comment);
}

#[derive(Debug)]
#[allow(dead_code)]
pub struct Expense {
    pub amount: f32,
    pub category: String,
    pub date: NaiveDate,
    pub comment: String,
}

impl Expense {
    pub fn new(amount: f32, category: String, date: NaiveDate, comment: String) -> Self {
        Self {
            amount,
            category,
            date,
            comment,
        }
    }
}

pub fn prompt_expense(categories: Vec<String>) -> Result<Expense, String> {
    let expense = Expense::new(amount()?, category(categories)?, date()?, comment()?);

    Ok(expense)
}

pub fn prompt_command() -> Result<Command, String> {
    let command = command()?;

    Ok(command)
}
