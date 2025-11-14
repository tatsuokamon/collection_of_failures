use reqwest::Client;
use std::sync::mpsc;
use tokio::sync::Semaphore;
use std::sync::Arc;

struct EzClient {
    client: Client,
    semaphore: Arc<Semaphore>,
}

impl EzClient {
    pub fn new(limit: usize) -> EzClient {
        EzClient {
            client: Client::new(),
            semaphore: Arc::new(Semaphore::new(limit)),
        }
    }
    
    pub fn stream_get(&self, urls: Vec<&'static str>) -> mpsc::Receiver<String> {
        let (tx, rx) = mpsc::channel();
        let semaphore = self.semaphore.clone();
        let client = self.client.clone();
        
        tokio::spawn(async move {
            let mut tasks = Vec::new();
            
            for url in urls {
                let sem = semaphore.clone();
                let cli = client.clone();
                let tx = tx.clone();
                
                let task = tokio::spawn(async move {
                    let _permit = sem.acquire().await.unwrap();
                    let text = cli.get(url).send().await.unwrap().text().await.unwrap();
                    tx.send(text).unwrap();
                });
                
                tasks.push(task);
            }
            
            // 元のtxをここでドロップ
            drop(tx);
            
            // すべてのタスクの完了を待つ
            for task in tasks {
                task.await.unwrap();
            }
        });
        
        rx
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let ec = EzClient::new(2);
    let urls = vec![
        "https://www.rust-lang.org",
        "https://example.com",
        "https://www.google.com",
    ];
    
    let rx = ec.stream_get(urls);
    
    for received in rx {
        println!("受信: {} bytes", received.len());
    }
    
    Ok(())
}
