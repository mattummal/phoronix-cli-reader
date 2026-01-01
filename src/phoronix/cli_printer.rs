use crate::phoronix::article;
use crate::phoronix::homepage;

#[tokio::main]
pub async fn cli_print() {
    let body = homepage::download_phoronix_homepage().await;
    
    let phoronix_articles = article::Article::get_articles(&body);
    println!("\n--- Results ---");
    println!("Total articles parsed: {}", phoronix_articles.len());
    for article in phoronix_articles {
        println!("Title: {}", article.title);
        println!("Link: https://www.phoronix.com/{}", article.link);
        println!("Details: {}", article.details);
        println!("Summary: {}\n", article.summary);
    }
    
}

