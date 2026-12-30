use crate::{
    conf::{STRIP_LENGTH, STRIP_NUM},
    button::ButtonState,
    interface::{Canvas, Interface},
    led::{Color, BLACK, WHITE},
    player::{Show, StepResult},
};

pub struct GameOfLife {
    cells: [[Cell; STRIP_LENGTH]; STRIP_NUM],
}

#[derive(Clone, Copy)]
enum Cell {
    DEAD,
    ALIVE,
}

impl Cell {
    fn to_color(&self) -> Color {
        match self {
            Cell::DEAD => BLACK,
            Cell::ALIVE => WHITE,
        }
    }

    fn to_uint(self) -> u8 {
        match self {
            Cell::DEAD => 0,
            Cell::ALIVE => 1,
        }
    }

    fn after_update(&self, num_alive_neighbours: u8) -> Cell {
        match (self, num_alive_neighbours) {
            (_, 3) => Cell::ALIVE,
            (Cell::ALIVE, 2) => Cell::ALIVE,
            _ => Cell::DEAD,
        }
    }
}

fn neighbours(cells: &[[Cell; STRIP_LENGTH]; STRIP_NUM], pos: (usize, usize)) -> [Cell; 8] {
    let (col_idx, row_idx) = pos;
    let left   = ((col_idx as isize - 1).rem_euclid(STRIP_NUM as isize)) as usize;
    let right  = ((col_idx as isize + 1).rem_euclid(STRIP_NUM as isize)) as usize;
    let bottom = ((row_idx as isize - 1).rem_euclid(STRIP_LENGTH as isize)) as usize;
    let top    = ((row_idx as isize + 1).rem_euclid(STRIP_LENGTH as isize)) as usize;
    [
        cells[left][top]    , cells[col_idx][top],    cells[right][top],
        cells[left][row_idx],                         cells[right][row_idx],
        cells[left][bottom] , cells[col_idx][bottom], cells[right][bottom],
    ]
}

impl GameOfLife {
    pub fn new() -> GameOfLife {
        let cells = [[Cell::DEAD; STRIP_LENGTH]; STRIP_NUM];
        GameOfLife { cells }
    }

    fn perform_step(&mut self) {
        let prev_cells = self.cells;
        self.cells = self.map_cells(|cell, pos| {
            let num_alive_neighbours: u8 =
                neighbours(&prev_cells, pos).map(Cell::to_uint).iter().sum();
            cell.after_update(num_alive_neighbours)
        });
    }

    fn for_each_cell_enumerated<F: FnMut(Cell, usize) -> ()>(&self, mut f: F) {
        let mut i = 0;
        for column in &self.cells {
            for cell in column {
                f(*cell, i);
                i += 1;
            }
        }
    }

    fn map_cells<F: FnMut(Cell, (usize, usize)) -> Cell>(
        &self,
        mut f: F,
    ) -> [[Cell; STRIP_LENGTH]; STRIP_NUM] {
        let mut new = [[Cell::DEAD; STRIP_LENGTH]; STRIP_NUM];
        for (col_idx, column) in self.cells.iter().enumerate() {
            for (row_idx, cell) in column.iter().enumerate() {
                new[col_idx][row_idx] = f(*cell, (col_idx, row_idx));
            }
        }
        new
    }

    fn draw_to_canvas(&self, canvas: &mut Canvas) {
        self.for_each_cell_enumerated(|c, i| {
            canvas.paint(i, c.to_color(), 127);
        })
    }
}

impl Show for GameOfLife {
    fn title(&self) -> &'static str {
        "Game of Life"
    }

    fn reset(&mut self, iface: &mut Interface<'_>) {
        let random = iface.random();
        self.cells = core::array::from_fn(|_| {
            core::array::from_fn(|_| {
                if random.value32(100) < 45 {
                    Cell::ALIVE
                } else {
                    Cell::DEAD
                }
            })
        });
    }

    fn step(&mut self, iface: &mut Interface<'_>) -> StepResult {
        match iface.button_state() {
            ButtonState::LongPressed => self.reset(iface),
            _ => {},
        }
        self.perform_step();
        self.draw_to_canvas(iface.canvas());
        iface.write_out_canvas();
        StepResult::Running
    }
}
