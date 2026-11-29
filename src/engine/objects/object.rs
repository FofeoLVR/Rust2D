use crate::engine::objects::component::Component;

pub struct  GameObject {
    id: u64,
    name: String,
    components: Vec<Component>
}

impl GameObject {
    pub(crate) fn new(name:&str, id:u64)->GameObject{

        GameObject{
            id,
            name: name.to_string(),
            components: Vec::new(),
        }
    }
}