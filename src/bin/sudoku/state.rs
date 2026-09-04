pub struct State {
    pub board: [[Option<u8>; 9]; 9],
    pub selected_num: u8,
    pub highlighted_num: Option<u8>,
    pub highlighted_cell: Option<(u8, u8)>,
}

impl State {
    pub fn new() -> Self {
        Self {
            board: [[None; 9]; 9],
            selected_num: 1,
            highlighted_num: None,
            highlighted_cell: None,
        }
    }
}
