use scraper::{Html, Selector};
use tokio::sync::mpsc;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = match std::env::args().nth(1) {
        Some(arg) => arg,
        None => {
            println!("A url needs to be provided as the first argument");
            return Ok(());
        }
    };
    let body = reqwest::get(url).await?.text().await?;

    let fragments = Html::parse_fragment(&body);
    let selector = Selector::parse("a")?;

    let links: Vec<String> = fragments
        .select(&selector)
        .filter_map(|element| element.value().attr("href"))
        .filter(|href| href.starts_with("http") || href.starts_with("https"))
        .map(|href| href.to_string())
        .collect();

    println!("Amount of links: {}", links.len());

    let (tx, mut rx) = mpsc::channel(100);

    for link in links {
        let task_tx = tx.clone();

        tokio::spawn(async move {
            let result = match reqwest::get(&link).await {
                Ok(response) => format!("{} - Status: {}", link, response.status()),
                Err(err) => format!("{} - Error: {}", link, err),
            };
            task_tx.send(result).await.unwrap()
        });
    }

    drop(tx);

    while let Some(message) = rx.recv().await {
        println!("{}", message);
    }

    Ok(())
}

