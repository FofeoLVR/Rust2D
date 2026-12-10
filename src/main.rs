use crate::engine::engine::Engine;
use sdl2;
use crate::engine::objects::component::Component;
use crate::engine::objects::components::rigidbody::Rigidbody;
use crate::engine::scene::scene::Scene;
use math::vec2::Vec2;
use crate::engine::objects::components::MeshRenderer::MeshRenderer;

mod math;
mod engine;


fn main() {
    let mut engine = match Engine::new("Rust 2D", 720, 720){
        Ok(e) =>  e,
        Err(e) => {
            println!("Error while creating engine : {}",e  );
            std::process::exit(0)
        }
    };
    let scene_id = engine.new_scene("Exemple Scene");


    let scene = engine.get_scene(scene_id);
    println!("{}", scene);
    let gb = scene.create_gameobject("xxx");
    println!("{}",gb );
    gb.add_component::<Rigidbody>();
    let m = gb.get_component::<MeshRenderer>();
    let rb = gb.get_component::<Rigidbody>();
    engine.run();
    
    

}






