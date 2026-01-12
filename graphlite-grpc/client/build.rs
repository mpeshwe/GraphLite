fn main() -> Result<() , Box<dyn std::error::Error>> {
    // Same as server/build.rs but path adjusted for client
    // Instead of a trait to implement, we simply get a client struct 
    // to call methods on the server
    tonic_build::compile_protos("../proto/graphlite.proto")?;
    Ok(())
}