use std::path::Path;

pub fn load_obj(model_path: &str) -> Result<Vec<tobj::Model>, Box<dyn std::error::Error>> {
    let obj_path = Path::new(model_path);

    // Load the OBJ and its associated MTL files
    let (models, materials) = tobj::load_obj(
        obj_path,
        &tobj::GPU_LOAD_OPTIONS // Automatically triangulates faces and merges indices
    )?;

    let _materials = materials?;

    // for model in &models {
    //     let mesh = &model.mesh;
    //     println!("Loaded mesh: {}", model.name);
    //     println!("Vertices (x, y, z): {:?}", mesh.positions);
    //     println!("Indices: {:?}", mesh.indices);
    // }

    return Ok(models);
}
