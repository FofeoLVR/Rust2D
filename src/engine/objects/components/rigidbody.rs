use std::any::Any;
use crate::engine::objects::component::{Component, ComponentTrait};
use crate::math::vec2::Vec2;

pub struct Rigidbody{
    pub velocity: Vec2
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

    
}