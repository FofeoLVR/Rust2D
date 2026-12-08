pub struct Mesh{
    data: Vec<f64>
}

impl Mesh{
    pub (crate) fn new() -> Mesh{
        Mesh{
            data: Vec::new()
        }
    }
}