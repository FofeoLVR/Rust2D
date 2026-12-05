use std::fmt::Display;
use crate::engine::objects::components::MeshRenderer::MeshRenderer;
use crate::engine::objects::components::rigidbody::Rigidbody;
use crate::math::transform::Transform;
use std::any::TypeId;


pub enum Component{
    MeshRenderer(MeshRenderer),
    Rigidbody(Rigidbody),
}

pub trait ComponentTrait: 'static{
    
}

impl Component {
    pub (crate)fn is_same_type(&self, other: &Component) -> bool {
        matches!(
            (self, other),
            (Component::Rigidbody(_), Component::Rigidbody(_))
                | (Component::MeshRenderer(_), Component::MeshRenderer(_))
        )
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