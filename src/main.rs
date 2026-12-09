enum Stage { Hidden, Revealed, Flagged }

struct Board {
    width: u16,
    height: u16,
    mines: Vec<bool>,
    state: Vec<Stage>
}

impl Board {
    fn new(width: u16, height: u16, mines: u16) -> Result<Board, String> {
        let cells: usize = width * height;
        if mines == 0 { return Err("fuck u, Sahur".to_string()) }
        while i <= mines {
            let addr = fastrand::usize(..cells); 
            println!("{}", addr);
        }
        Ok(Board)
    }
}

fn main() {
    
}
