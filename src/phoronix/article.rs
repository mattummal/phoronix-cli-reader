use select::document::Document;
use select::predicate::{Class, Name};
use select::node::Node;

/// A Phoronix Article contains a title, link, summary and details of when the article was posted and how many comments
/// have been posted on that article.
pub struct Article {
    pub title:   String,
    pub link:    String,
    pub details: String,
    pub summary: String,
}

/// implementing Article's methods
/// get_articles() &  preview()
impl Article {
    pub fn get_articles(html: &str) -> Vec<Article> {
        // let html = open_testing(&html);
        let doc = Document::from(html);

        // debug: count articles found
        let num_art: Vec<_> = doc.find(Name("article")).collect();
        println!("Found {} article elements in the html page", num_art.len());
        
        doc.find(Name("article"))
            .filter_map(|node| Article::preview(&node))
            .collect()

    }

    fn preview(node: &Node) -> Option<Article> {
        // initialise the struct variables
        // header -> title
        let header = node.find(Name("a")).next()?;

        // url -> link
        let url = header.attr("href")?;
        if url.to_string().starts_with("/") {
            assert_eq!(url.to_string().remove(0), '/');
        }
        
        // info -> details
        let info = node.find(Class("details")).next()?;
        if info.text().contains("Add A Comment") {
            info.text().replace("Add A Comment", "0 Comment")
        } else {
            info.text()
        };
        
        // para -> summary
        let para = node.find(Name("p")).next()?;

        Some(Article {
            title: header.text(),
            link: url.to_string(),
            details: info.text(),
            summary: para.text(),
        })
            
    }
}

