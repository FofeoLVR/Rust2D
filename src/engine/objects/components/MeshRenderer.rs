use std::any::Any;
use crate::engine::objects::component::ComponentTrait;
use crate::engine::objects::mesh::Mesh;

pub struct MeshRenderer {
    pub mesh: Mesh
}

impl ComponentTrait for MeshRenderer{
    fn as_any(&self) -> &dyn Any {
        self
    }
}