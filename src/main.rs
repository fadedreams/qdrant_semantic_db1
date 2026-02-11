use qdrant_client::{Qdrant, Payload};
use qdrant_client::qdrant::{
    CreateCollectionBuilder, Distance, VectorParamsBuilder,
    PointStruct, SearchPointsBuilder, UpsertPointsBuilder,
};
use serde_json::json;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Step 1: Connect to Qdrant
    let mut config = Qdrant::from_url("http://localhost:6333");
    config.check_compatibility = false;
    let client = config.build()?;
    println!("✓ Connected to Qdrant");

    // Step 2: Create a collection (like a table in SQL)
    let collection_name = "movies";
    
    // Try to create collection, ignore error if it already exists
    match client.create_collection(
        CreateCollectionBuilder::new(collection_name)
            .vectors_config(VectorParamsBuilder::new(3, Distance::Cosine))
            .build()
    ).await {
        Ok(_) => println!("✓ Created collection '{}'", collection_name),
        Err(e) => {
            // Collection might already exist, try to delete and recreate
            println!("Collection might exist, deleting and recreating...");
            let _ = client.delete_collection(collection_name).await;
            client.create_collection(
                CreateCollectionBuilder::new(collection_name)
                    .vectors_config(VectorParamsBuilder::new(3, Distance::Cosine))
                    .build()
            ).await?;
            println!("✓ Created collection '{}'", collection_name);
        }
    }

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
            let payload: Payload = json!({ "description": description }).try_into().unwrap();
            PointStruct::new(
                *id,
                vector.clone(),
                payload,
            )
        })
        .collect();

    client.upsert_points(
        UpsertPointsBuilder::new(collection_name, points).build()
    ).await?;
    println!("✓ Inserted {} movies", movies.len());

    // Step 5: Search for similar movies
    let search_vector = vec![0.85, 0.15, 0.25];
    
    let search_result = client.search_points(
        SearchPointsBuilder::new(collection_name, search_vector, 2)
            .with_payload(true)
            .build()
    ).await?;

    println!("\n🔍 Top 2 similar movies:");
    for point in search_result.result {
        let description = point.payload.get("description").unwrap();
        println!("  - {} (score: {:.3})", description, point.score);
    }

    Ok(())
}
