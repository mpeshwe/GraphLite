# Graphlite GRPC

Network layer for GraphLite using gRPC

## Status

**Vertical 1 Complete** - Basic Query Execution

## What works? 

- Remote query execution via gRPC.
- Schema and graph creation.
- Data insertion and querying.
- JSON result serialization.

## Current Limitations :

- Mannual session management (hardcoded session ID)
- NO auth.
- Results are JSON strings (not structured protobuf)

## Quick Start

### 1. Start the server :

```bash
cargo run --bin graphlite-grpc-server
```

### 2. Update the Client 

Edit examples/simple_client.rs and set :

`let session_id = "<paste-session-id-from-server>"`

### 3. Run the client : 

```bash
cargo run --example simple_client
```

## Next Steps :

- Vertical 2 : Dynamic Session Management (CreateSession/CloseSession RPCs)
- Vertical 3: Authentication with passwords.
- Vertical 4 : Write operation validation.