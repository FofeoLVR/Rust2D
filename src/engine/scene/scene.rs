use crate::engine::objects::object::GameObject;

pub struct Scene{
    id:u64,
    name:String,
    object_id:u64,
    game_object: Vec<GameObject>
}

impl Scene{
    pub(crate) fn new(id:u64, name:&str) -> Scene{
        Scene{
            id,
            name:name.to_string(),
            object_id:0,
            game_object: Vec::new()
            
        }
    }
}