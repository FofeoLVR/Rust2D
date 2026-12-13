use std::any::Any;
use std::ptr::null;
use gl::NONE;
use crate::engine::objects::component::{Component, ComponentData, ComponentTrait};
use crate::engine::objects::components::rigidbody::Rigidbody;
use crate::engine::objects::mesh::Mesh;
use crate::engine::objects::object::GameObject;
use crate::math::vec2::Vec2;

pub struct MeshRenderer {
    pub mesh: Mesh,
    pub component_data: ComponentData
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
    fn data(&self) -> &ComponentData {
        self.component_data
    }
}