use std::fmt::Display;
use crate::engine::objects::components::MeshRenderer::MeshRenderer;
use crate::engine::objects::components::rigidbody::Rigidbody;
use crate::math::transform::Transform;
use std::any::{Any, TypeId};
use crate::engine::objects::object::GameObject;

pub enum Component{
    MeshRenderer(MeshRenderer),
    Rigidbody(Rigidbody),
}

pub struct ComponentData{
    pub go_index:u64,
    pub owner:GameObject
}

pub trait ComponentTrait: Any{
    fn as_any(&self) ->&dyn Any;
    fn create() -> Component;
    fn data(&self) -> &ComponentData;

    
}

impl Component {
    pub (crate)fn is_same_type(&self, other: &Component) -> bool {
        matches!(
            (self, other),
            (Component::Rigidbody(_), Component::Rigidbody(_))
                | (Component::MeshRenderer(_), Component::MeshRenderer(_))
        )
    }

    pub(crate) fn get_type_id(&self) -> TypeId{
        match self {
            Component::Rigidbody(_) => TypeId::of::<Rigidbody>(),
            Component::MeshRenderer(_) => TypeId::of::<MeshRenderer>(),
        }
    }
    pub(crate) fn as_any(&self) -> &dyn Any{
        match self{
            Component::Rigidbody(rigidbody) =>{
                rigidbody.as_any()
            }
            Component::MeshRenderer(mesh_renderer) =>{
                mesh_renderer.as_any()
            }
        }
    }



}

impl Display for Component {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Component::Rigidbody(_) => {
                write!(f, "Rigidbody")
            }
            Component::MeshRenderer(_) => {
                write!(f, "MeshRenderer")
            }
        }
    }
}