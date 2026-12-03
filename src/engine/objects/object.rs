use std::fmt::format;
use crate::engine::objects::component::Component;
use crate::math::transform::Transform;

pub struct  GameObject {
    id: u64,
    name: String,
    components: Vec<Component>,
    transform:Transform
}

impl GameObject {
    pub(crate) fn new(name:&str, id:u64)->GameObject{

        GameObject{
            id,
            name: name.to_string(),
            components: Vec::new(),
            transform:Transform::new()
        }
    }

    pub(crate) fn add_component(&mut self, component: Component) {
        if !self.components.iter().any(|c| c.is_same_type(&component)) {
            self.components.push(component);
        }
    }

    pub(crate) fn get_component(&self, component: Component) -> Result<&Component, String>{
        for i in self.components.iter() {
            if i.is_same_type(&component){
                return Ok(i);
            }

        }

        Err(format!("Component {} not found in {}", component, self.name))
    }
}