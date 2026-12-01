use protocol::*;
fn main() -> Result<(), serde_json::Error> {
    let mut mesh_header = MeshController::new();
    mesh_header.mesh_header(100, 200);
    let vertex = mesh_header.vertex([0.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    println!("Mesh header: {}", mesh_header.mesh_header_to_string());
    println!("Vertex: {}", MeshController::vertex_to_string(&vertex));
    let json = mesh_header.serialize(&vertex)?;
    println!("JSON Vertex Serialized: {}", json);
    println!("");
    let json_header = mesh_header.serialize(&mesh_header.header)?;
    println!("JSON Header Serialized: {}", json_header);

    let deserialized_vertex = mesh_header.deserialize(&json)?;
    println!("Deserialized Vertex: {}", MeshController::vertex_to_string(&deserialized_vertex));
    
    Ok(())
}