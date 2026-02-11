use reqwest::Client;
use serde_json::json;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    let base_url = "http://localhost:6333";
    
    println!("✓ Connected to Qdrant");

    // Step 2: Create a collection
    let collection_name = "movies";
    
    // Delete collection if exists (ignore errors)
    let _ = client
        .delete(format!("{}/collections/{}", base_url, collection_name))
        .send()
        .await;
    
    // Create collection
    let create_response = client
        .put(format!("{}/collections/{}", base_url, collection_name))
        .json(&json!({
            "vectors": {
                "size": 3,
                "distance": "Cosine"
            }
        }))
        .send()
        .await?;
    
    if create_response.status().is_success() {
        println!("✓ Created collection '{}'", collection_name);
    } else {
        eprintln!("Failed to create collection: {:?}", create_response.text().await?);
        return Err("Collection creation failed".into());
    }

    // Step 3: Prepare data
    let movies = vec![
        (1, "Action movie with explosions", vec![0.9, 0.1, 0.2]),
        (2, "Romantic comedy", vec![0.1, 0.9, 0.1]),
        (3, "Action thriller", vec![0.8, 0.2, 0.3]),
        (4, "Love story", vec![0.2, 0.8, 0.1]),
    ];

    // Step 4: Insert points
    let points: Vec<_> = movies
        .iter()
        .map(|(id, description, vector)| {
            json!({
                "id": id,
                "vector": vector,
                "payload": {
                    "description": description
                }
            })
        })
        .collect();

    let upsert_response = client
        .put(format!("{}/collections/{}/points", base_url, collection_name))
        .json(&json!({
            "points": points
        }))
        .send()
        .await?;
    
    if upsert_response.status().is_success() {
        println!("✓ Inserted {} movies", movies.len());
    } else {
        eprintln!("Failed to insert points: {:?}", upsert_response.text().await?);
        return Err("Point insertion failed".into());
    }

    // Step 5: Search for similar movies
    let search_vector = vec![0.85, 0.15, 0.25];
    
    let search_response = client
        .post(format!("{}/collections/{}/points/search", base_url, collection_name))
        .json(&json!({
            "vector": search_vector,
            "limit": 2,
            "with_payload": true
        }))
        .send()
        .await?;
    
    let search_result: serde_json::Value = search_response.json().await?;
    
    println!("\n🔍 Top 2 similar movies:");
    if let Some(results) = search_result["result"].as_array() {
        for point in results {
            let description = point["payload"]["description"].as_str().unwrap_or("Unknown");
            let score = point["score"].as_f64().unwrap_or(0.0);
            println!("  - {} (score: {:.3})", description, score);
        }
    }

    Ok(())
}
