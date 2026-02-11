use qdrant_client::prelude::*;
use qdrant_client::qdrant::{
    CreateCollectionBuilder, Distance, VectorParamsBuilder,
    PointStruct, UpsertPointsBuilder, SearchPointsBuilder,
};
use serde_json::json;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Step 1: Connect to Qdrant
    let client = QdrantClient::from_url("http://localhost:6333").build()?;
    println!("✓ Connected to Qdrant");

    // Step 2: Create a collection (like a table in SQL)
    let collection_name = "movies";
    
    client.create_collection(
        CreateCollectionBuilder::new(collection_name)
            .vectors_config(VectorParamsBuilder::new(3, Distance::Cosine))
    ).await?;
    println!("✓ Created collection '{}'", collection_name);

    // Step 3: Prepare some data with vector embeddings
    let movies = vec![
        (1, "Action movie with explosions", vec![0.9, 0.1, 0.2]),
        (2, "Romantic comedy", vec![0.1, 0.9, 0.1]),
        (3, "Action thriller", vec![0.8, 0.2, 0.3]),
        (4, "Love story", vec![0.2, 0.8, 0.1]),
    ];

    // Step 4: Insert points (data) into the collection
    let points: Vec<PointStruct> = movies
        .iter()
        .map(|(id, description, vector)| {
            PointStruct::new(
                *id,
                vector.clone(),
                json!({ "description": description }).try_into().unwrap(),
            )
        })
        .collect();

    client.upsert_points(
        UpsertPointsBuilder::new(collection_name, points)
    ).await?;
    println!("✓ Inserted {} movies", movies.len());

    // Step 5: Search for similar movies
    // Let's search for movies similar to "action" [0.85, 0.15, 0.25]
    let search_vector = vec![0.85, 0.15, 0.25];
    
    let search_result = client.search_points(
        SearchPointsBuilder::new(collection_name, search_vector, 2)
            .with_payload(true)
    ).await?;

    println!("\n🔍 Top 2 similar movies:");
    for point in search_result.result {
        let description = point.payload.get("description").unwrap();
        println!("  - {} (score: {:.3})", description, point.score);
    }

    Ok(())
}
