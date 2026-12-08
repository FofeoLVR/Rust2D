use std::fmt::{format, Display, write};
use crate::engine::objects::component::{Component, ComponentTrait};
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

    pub(crate) fn add_component<T: ComponentTrait>(&mut self){
        let c = T::create();
        for i in self.components.iter(){
            if i.get_type_id() == std::any::TypeId::of::<T>(){
                return;
            }
        }
        self.components.push(c);
    }

    pub(crate) fn get_component<T: ComponentTrait>(&self) -> Option<&T>{
        for component in self.components.iter(){
            match component.as_any().downcast_ref::<T>() {
                Some(value) => return Some(value),
                None => continue
            }
        }
        println!("component {} not found on GameObject {}", std::any::type_name::<T>(), self);
        None
    }
}

impl Display for GameObject {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)
    }
}