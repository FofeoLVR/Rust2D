use std::any::Any;
use crate::engine::objects::component::ComponentTrait;
use crate::math::vec2::Vec2;

pub struct Rigidbody{
    pub velocity: Vec2
}

impl ComponentTrait for Rigidbody{
    fn as_any(&self) -> &dyn Any {
        self
    }
}