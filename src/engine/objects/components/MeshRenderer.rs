use std::any::Any;
use std::ptr::null;
use gl::NONE;
use crate::engine::objects::component::{Component, ComponentTrait};
use crate::engine::objects::components::rigidbody::Rigidbody;
use crate::engine::objects::mesh::Mesh;
use crate::math::vec2::Vec2;

pub struct MeshRenderer {
    pub mesh: Mesh
}

impl ComponentTrait for MeshRenderer{
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn create() -> Component {
        Component::MeshRenderer(MeshRenderer{
            mesh: Mesh::new()
        })
    }
}