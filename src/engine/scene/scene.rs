use std::fmt::Display;
use crate::engine::objects::object::GameObject;

pub struct Scene{
    id:u64,
    name:String,
    object_id:u64,
    game_objects: Vec<GameObject>
}

impl Scene{
    pub(crate) fn new(id:u64, name:&str) -> Scene{
        Scene{
            id,
            name:name.to_string(),
            object_id:0,
            game_objects: Vec::new()

        }
    }

    pub(crate) fn create_gameobject(&mut self, name: &str) -> &mut GameObject {
        self.object_id += 1;

        let obj = GameObject::new(name, self.object_id);
        self.game_objects.push(obj);

        self.game_objects.last_mut().unwrap()
    }

    pub (crate) fn id(&self) -> String{
        self.id.to_string()
    }
}

impl Display for Scene {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)
    }
}