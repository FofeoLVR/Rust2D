use crate::engine::objects::components::MeshRenderer::MeshRenderer;
use crate::engine::objects::components::rigidbody::Rigidbody;
use crate::math::transform::Transform;

pub enum Component{
    Transform(Transform),
    MeshRenderer(MeshRenderer),
    Rigidbody(Rigidbody),
}