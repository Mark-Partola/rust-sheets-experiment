use crate::cli::select::{Option, Select};

mod cli;
mod service;

#[tokio::main]
async fn main() {
    use service::expense::{Command, Expense, prompt_command, prompt_expense};
    use service::sheet::Sheet;

    let sheet = Sheet::new().await;
    let command = prompt_command().unwrap();

    match command {
        Command::Add => {
            let categories = sheet.get_column("J").await;
            let prompt: Result<Expense, String> = match categories {
                Err(err) => Err(err),
                Ok(categories) => prompt_expense(categories),
            };

            match prompt {
                Err(err) => println!("❌ {}", err),
                Ok(expense) => {
                    let result = sheet
                        .append_row(vec![
                            expense.date.to_string(),
                            expense.amount.to_string(),
                            expense.category.to_string(),
                            expense.comment.to_string(),
                        ])
                        .await;

                    match result {
                        Err(err) => println!("❌ {}", err),
                        Ok(_) => println!("\n✅\n"),
                    }
                }
            }
        }
        Command::Remove => {
            let raw_rows = sheet.get_rows("A2:D").await.unwrap();
            let rows = raw_rows
                .iter()
                .enumerate()
                .map(|(idx, it)| {
                    if it.len() < 3 {
                        return (idx + 2, "".to_string());
                    }

                    return (idx + 2, format!("{} {:7}({})", it[0], it[1], it[2]));
                })
                .collect::<Vec<_>>();

            let line = Select::new(
                rows.iter()
                    .rev()
                    .enumerate()
                    .map(|(idx, (id, it))| {
                        if it.is_empty() {
                            return Option::new("".to_string(), "".to_string());
                        }

                        return Option::new(
                            id.to_string(),
                            format!("{}: {}", idx + 1, it.to_string()),
                        );
                    })
                    .filter(|it| !it.label.is_empty())
                    .collect(),
            )
            .prompt("Выберите расход");

            match line {
                Err(err) => println!("❌ {}", err),
                Ok(line) => {
                    let line = line.parse::<u32>().unwrap();
                    let result = sheet.clear_row(line).await;
                    match result {
                        Err(err) => println!("❌ {}", err),
                        Ok(_) => println!("\n✅\n"),
                    }
                }
            }
        }
    };
}
