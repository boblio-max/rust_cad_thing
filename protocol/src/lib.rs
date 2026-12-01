use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MeshHeader {
    pub vertex_count: u32,
    pub index_count: u32,
    pub version: u32,
    pub magic: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MeshController {
    pub header: MeshHeader,
}

impl MeshController {
    pub fn new() -> Self {
        Self {
            header: MeshHeader {
                vertex_count: 0,
                index_count: 0,
                version: 1,
                magic: 0x4D455348, // "MESH" in ASCII
            },
        }
    }

    pub fn mesh_header(&mut self, vertex_count: u32, index_count: u32) {
        self.header.vertex_count = vertex_count;
        self.header.index_count = index_count;
    }

    pub fn vertex(&self, position: [f32; 3], normal: [f32; 3]) -> Vertex {
        Vertex { position, normal }
    }

    pub fn mesh_header_to_string(&self) -> String {
        format!(
            "MeshHeader {{ vertex_count: {}, index_count: {}, version: {}, magic: {} }}",
            self.header.vertex_count,
            self.header.index_count,
            self.header.version,
            self.header.magic
        )
    }

    pub fn vertex_to_string(vertex: &Vertex) -> String {
        format!(
            "Vertex {{ position: {:?}, normal: {:?} }}",
            vertex.position, vertex.normal
        )
    }

    // Generic serialize: works for BOTH &Vertex and &self.header!
    pub fn serialize<T: Serialize>(&self, item: &T) -> Result<String, serde_json::Error> {
        Ok(serde_json::to_string(&item).unwrap())
    }
    pub fn deserialize<T: for<'de> Deserialize<'de>>(&self, json_str: &str) -> Result<T, serde_json::Error> {
        Ok(serde_json::from_str(json_str).unwrap())
    }
}

