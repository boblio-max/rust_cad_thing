use std::sync::Arc;
use axum::{routing::get, Router, Json, extract::Query};
use serde::Deserialize;
use protocol::*;
use load_obj::*;

// Simple test route that returns a static string
async fn root() -> &'static str {
    "Hello, World!"
}

#[derive(Deserialize)]
struct ModelQuery {
    path: String,
}

#[derive(Deserialize)]
struct MeshResponse {
    header: MeshHeader,
    vertex: Vec<Vertex>,
}
// Parses the model and returns the mesh header as JSON
async fn get_mesh(Query(model_query): Query<ModelQuery>) -> Json<MeshResponse> {
    let meshs = load_obj::load_obj(&model_query.path).unwrap();
    let mut vertices = Vec::new();

    for models in &meshs {
        let mesh = &models.mesh;
        println!("Positions: {:?}", mesh.positions);
        println!("Indices: {:?}", mesh.indices);

        for i in (0..mesh.positions.len()).step_by(3) {
            let vertex = Vertex {
                position: [
                    mesh.positions[i],
                    mesh.positions[i + 1],
                    mesh.positions[i + 2],
                ],
                normal: [
                    mesh.normals[i],
                    mesh.normals[i + 1],
                    mesh.normals[i + 2],
                ],
                
            };
            vertices.push(vertex);
        }
    }
    let header = MeshHeader {
        vertex_count: vertices.len() as u32,
        index_count: meshs.iter().map(|m| m.mesh.indices.len() as u32).sum(),
        version: 1,
        magic: 0x4D455348,
    };
    Json(MeshResponse { header: header, vertex: vertices })
}

// Main endpoint streaming the model data as JSON
#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(root))
        .route("/model", get(get_mesh));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    axum::serve(listener, app).await.unwrap();
}