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
        T::data().owner = self;
        T::data().go_index = self.components.len();
        let c = T::create();
        for i in self.components.iter(){
            if i.get_type_id() == std::any::TypeId::of::<T>(){
                
                println!("Error, cannot add multiple component {} on GameObject {} ", {c}, self);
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

    pub(crate) fn remove_component<T: ComponentTrait>(&self){


    }
}

impl Display for GameObject {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)
    }
}



#[cfg(test)]
mod tests {
    use crate::engine::objects::component::Component::Rigidbody;
    use super::*;
    #[test]
    fn test() {
        let mut game_object = GameObject::new("Test", 1);
        {
            game_object.add_component::<crate::engine::objects::components::rigidbody::Rigidbody>();
            let rb = game_object.get_component::<crate::engine::objects::components::rigidbody::Rigidbody>();
            assert!(rb.is_some());
        }

        {
            game_object.add_component::<crate::engine::objects::components::rigidbody::Rigidbody>();
            assert_eq!(game_object.components.len(), 1);
        }


        {
            let mr = game_object.get_component::<crate::engine::objects::components::MeshRenderer::MeshRenderer>();


            assert!(mr.is_none());
        }
    }
}


