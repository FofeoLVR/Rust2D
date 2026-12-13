use std::any::Any;
use crate::engine::objects::component::{Component, ComponentData, ComponentTrait};
use crate::engine::objects::object::GameObject;
use crate::math::vec2::Vec2;

pub struct Rigidbody{
    pub velocity: Vec2,
    pub component_data: ComponentData
}

impl ComponentTrait for Rigidbody{
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn create() -> Component {
        Component::Rigidbody(Rigidbody{
            velocity: Vec2::new(0.0, 0.0)
        })
    }

    fn data(&self) -> &ComponentData {
        self.component_data
    }

    
}