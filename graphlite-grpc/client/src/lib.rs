// =====================================================================
// GRAPHLITE gRPC CLIENT LIBRARY
// =====================================================================

// Library crate that other applications can use to connect to 
// the GraphLite gRPC server 

// ----------------------------------------------------------------------
// IMPORTS
// ----------------------------------------------------------------------
use tonic::transport::Channel;
use tonic::Request;


// Include the generated code from the .proto file
tonic::include_proto!("graphlite");
// Now we have access to :
// - QueryRequest, QueryResponse (messages)
// - query_service_client::QueryServiceClient (client struct to call server methods)

// Re-Export public types for users of this library
pub use query_service_client::QueryServiceClient;

// ----------------------------------------------------------------------
// HIGH LEVEL CLIENT API
// ----------------------------------------------------------------------
pub struct GraphLiteClient {
    client: QueryServiceClient<Channel>,
}

impl GraphLiteClient{
    // Connect to a GraphLite gRPC server
    /// 
    /// # Arguments
    /// * `addr` - The address of the GraphLite gRPC server (e.g., "http://[::1]:50051")
    ///
    /// # Example
    /// ```no_run
    /// # use graphlite_grpc_client::GraphLiteClient;
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = GraphLiteClient::connect("http://[::1]:50051").await?;
    /// # Ok(())
    /// }
    /// ```
    pub async fn connect(addr: impl Into<String>) -> Result<Self, tonic::transport::Error> {
        let client = QueryServiceClient::connect(addr.into()).await?;
        Ok(Self { client })
    }
    /// Execute a GQL query
    /// 
    /// # Arguments
    /// * `query` - The GQL query string
    /// * `session_id` - Session ID for this query
    /// 
    /// # Example
    /// ```no_run
    /// # use graphlite_grpc_client::GraphLiteClient;
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// # let mut client = GraphLiteClient::connect("http://[::1]:50051").await?;
    /// let response = client.execute_query(
    ///     "MATCH (n) RETURN n",
    ///     "test-session-id"
    /// ).await?;
    /// 
    /// if response.success {
    ///     println!("Result: {}", response.result_json);
    /// } else {
    ///     println!("Error: {}", response.error);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn execute_query(
        &mut self,
        query: impl Into<String>,
        session_id: impl Into<String>,
    ) -> Result<QueryResponse, tonic::Status> {
        // Build the request 
        let request = Request::new(
            QueryRequest{
                query: query.into(),
                session_id: session_id.into(),
            }
        );
        // Call the server  
        let response = self.client.execute_query(request).await?;
        // Extract the response  
        Ok(response.into_inner())
    }
}

// =====================================================================
// Tests
// =====================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore] 
    async fn test_execute_query()-> Result<(), Box<dyn std::error::Error>> {
        // requires a running GraphLite gRPC server
        let mut client = GraphLiteClient::connect("http://[::1]:50051").await?;

        let response = client.execute_query(
            "MATCH (n) RETURN n",
            "test-session"
        ).await?;
        assert!(response.success);
        Ok(())
    }
}