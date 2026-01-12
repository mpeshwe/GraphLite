//! Simple test client for GraphLite gRPC server
//! 
//! Run with: cargo run --example simple_client

use graphlite_grpc_client::GraphLiteClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let session_id = "bb79ff13-6ebf-499a-9f76-1a29514254d2"; 
    println!(" Connecting to GraphLite gRPC server...");
    
    // Connect to server
    let mut client = GraphLiteClient::connect("http://[::1]:50051").await?;
    println!(" Connected!\n");

    // Step 1: Create schema
    println!(" Step 1: Creating schema...");
    let response = client.execute_query(
        "CREATE SCHEMA IF NOT EXISTS /grpc_test",
        session_id
    ).await?;
    
    if response.success {
        println!("    Schema created");
    } else {
        println!("     Error: {}", response.error);
    }

    // Step 2: Set schema
    println!("\n Step 2: Setting active schema...");
    let response = client.execute_query(
        "SESSION SET SCHEMA /grpc_test",
        session_id
    ).await?;
    
    if response.success {
        println!("    Schema set");
    } else {
        println!("     Error: {}", response.error);
    }

    // Step 3: Create graph
    println!("\n Step 3: Creating graph...");
    let response = client.execute_query(
        "CREATE GRAPH IF NOT EXISTS social",
        session_id
    ).await?;
    
    if response.success {
        println!("    Graph created");
    } else {
        println!("     Error: {}", response.error);
    }

    // Step 4: Set graph
    println!("\n Step 4: Setting active graph...");
    let response = client.execute_query(
        "SESSION SET GRAPH social",
        session_id
    ).await?;
    
    if response.success {
        println!("    Graph set");
    } else {
        println!("     Error: {}", response.error);
    }

    // Step 5: Insert some data
    println!("\n Step 5: Inserting data...");
    let response = client.execute_query(
        "INSERT (:Person {name: 'Alice', age: 30}), (:Person {name: 'Bob', age: 25})",
        session_id
    ).await?;
    
    if response.success {
        println!("    Data inserted ({}ms)", response.execution_time_ms);
    } else {
        println!("     Error: {}", response.error);
    }

    // Step 6: Query the data
    println!("\n Step 6: Querying data...");
    let response = client.execute_query(
        "MATCH (p:Person) RETURN p.name, p.age",
        session_id,
    ).await?;

    println!("\n Response received:");
    println!("   Success: {}", response.success);
    println!("   Execution time: {}ms", response.execution_time_ms);
    
    if response.success {
        println!("   Result JSON:\n{}", response.result_json);
    } else {
        println!("    Error: {}", response.error);
    }

    println!("\n Test completed successfully!");

    Ok(())
}
