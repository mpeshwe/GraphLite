fn main() -> Result<(), Box<dyn std::error::Error>> {
    //tonic_build :: compile_protos("proto/graphlite.proto")?;
    // This function : 
    // 1. Reads the .proto file located at "proto/graphlite.proto"
    // 2. Generates Rust code for gRPC services and messages defined in the .proto (QueryRequest, QueryResponse)
    // 3. Generates Rust trait for service (QueryService)
    // 4. Generates server boilerplate code  
    tonic_build::compile_protos("../proto/graphlite.proto")?;
    // Generated code wil be available as a module in our main.rs 
    // we can use it like : crate::graphlite::*;
    Ok(())
}