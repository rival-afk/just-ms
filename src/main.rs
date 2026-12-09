#[derive(Clone)]
enum Stage { Hidden, Revealed, Flagged }

struct Board {
    width: u16,
    height: u16,
    mines: Vec<bool>,
    state: Vec<Stage>
}

impl Board {
    fn new(width: u16, height: u16, mines: u16) -> Result<Board, String> {
        let cells: usize = (width * height).into();
        if usize::from(mines) >= cells { return Err("fuck u, Sahur".to_string()) }
        let mut i: u16 = 0;
        let mut result: Board = Board { width, height, mines: vec![false; cells], state: vec![Stage::Hidden; cells] };
        while i < mines {
            let addr = fastrand::usize(..cells); 
            println!("{}", addr);
            if result.mines[addr] == false {
                result.mines[addr] = true;
                i += 1;
            }
        }
        Ok(result)
    }
}

fn main() {
    let mut board = match Board::new(30, 30, 1501) {
        Ok(b) => b,
        Err(err) => { println!("[ERR] {}", err); return }
    };
}
