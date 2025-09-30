mod cli;
mod service;

#[tokio::main]
async fn main() {
    let sheet = service::sheet::Sheet::new().await;

    let prompt = service::expense::prompt();

    match prompt {
        Err(_) => println!("Error: {}", prompt.unwrap_err()),
        Ok((command, expense)) => match command.as_str() {
            "add" => {
                sheet
                    .append_row(vec![
                        expense.amount.to_string(),
                        expense.category.clone(),
                        expense.date.to_string(),
                    ])
                    .await
                    .unwrap();
            }
            "remove" => {}
            "update" => {}
            _ => {
                println!("Unknown command");
                std::process::exit(1);
            }
        },
    }
}
