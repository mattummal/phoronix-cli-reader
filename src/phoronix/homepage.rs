use reqwest;

// Downloading phoronix.com homepage
pub async fn download_phoronix_homepage() -> String {
    reqwest::get("https://www.phoronix.com/")
        .await
        .expect("Failed to send request")
        .text()
        .await
        .expect("Failed to read response body")
}

// test local html file
// fn open_testing(html_path: &str) -> String {
//     std::fs::read_to_string(html_path).expect("Failed to parse the html file!")
// }


