use crate::engine::engine::Engine;
use sdl2;
use crate::engine::objects::component::Component;
use crate::engine::objects::component::Component::Rigidbody;
use crate::engine::scene::scene::Scene;
use math::vec2::Vec2;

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


    let scene = engine.get_scene(scene_id - 1);
    println!("{}", scene);
    let gb = scene.create_gameobject("xxx");
    println!("{}",gb );
    gb.add_component(
        Component::Rigidbody(
            Rigidbody {
                velocity: Vec2::new(0.0, 0.0)
            }
        )
    );






}






