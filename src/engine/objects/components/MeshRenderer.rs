use crate::engine::objects::component::ComponentTrait;
use crate::engine::objects::mesh::Mesh;

pub struct MeshRenderer {
    pub mesh: Mesh
}

impl ComponentTrait for MeshRenderer{}