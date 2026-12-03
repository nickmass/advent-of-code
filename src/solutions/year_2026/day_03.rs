pub fn part_one(input: &str) -> u32 {
    let grid = Grid::new(input);
    grid.count_aligned_squares()
}

pub fn part_two(input: &str) -> u32 {
    let grid = Grid::new(input);
    grid.count_rotated_squares()
}

struct Grid<'a> {
    cells: &'a [u8],
    width: usize,
    height: usize,
    stride: usize,
}

impl<'a> Grid<'a> {
    fn new(input: &'a str) -> Self {
        let cells = input.trim().as_bytes();
        let mut width = None;
        let mut stride = None;
        let mut height = 1;
        for (idx, &cell) in cells.iter().enumerate() {
            match cell {
                b'\n' => {
                    if width.is_none() {
                        width = Some(idx);
                        stride = Some(idx + 1);
                    }
                    height += 1;
                }
                _ => (),
            }
        }

        let width = width.unwrap();
        let stride = stride.unwrap();

        Self {
            cells,
            width,
            height,
            stride,
        }
    }

    fn get(&self, x: usize, y: usize) -> bool {
        if x >= self.width || y >= self.height {
            return false;
        }
        let idx = y * self.stride + x;
        self.cells[idx] == b'#'
    }

    fn get_i32(&self, x: i32, y: i32) -> bool {
        if x < 0 || y < 0 {
            return false;
        }

        let x = x as usize;
        let y = y as usize;

        self.get(x, y)
    }

    fn count_aligned_squares(&self) -> u32 {
        let mut count = 0;
        for x in 0..self.width {
            for y in 0..self.height {
                if self.get(x, y) {
                    count += self.count_child_squares(x, y);
                }
            }
        }
        count
    }

    fn count_child_squares(&self, x0: usize, y0: usize) -> u32 {
        let mut count = 0;
        let room = self.width - x0;
        for dim in 1..room {
            if self.get(x0 + dim, y0) && self.get(x0 + dim, y0 + dim) && self.get(x0, y0 + dim) {
                count += 1;
            }
        }

        count
    }

    fn count_rotated_squares(&self) -> u32 {
        let mut count = 0;
        let width = self.width as i32;
        let height = self.height as i32;
        for x in 0..width {
            for y in 0..height {
                if self.get_i32(x, y) {
                    count += self.count_rotated_child_squares(x, y);
                }
            }
        }

        count
    }

    fn count_rotated_child_squares(&self, x0: i32, y0: i32) -> u32 {
        let mut count = 0;
        let max_x = self.width as i32;
        let max_y = self.height as i32;

        for x in 0..max_x {
            if x0 + x >= max_x || y0 + x >= max_y {
                break;
            }

            for y in 1..max_y {
                if y0 - y < 0 || x0 + y >= max_x {
                    break;
                }

                let x1 = x0 + x;
                let y1 = y0 - y;
                let x2 = x0 + y;
                let y2 = y0 + x;
                let x3 = x2 + x;
                let y3 = y2 - y;

                if self.get_i32(x1, y1) && self.get_i32(x2, y2) && self.get_i32(x3, y3) {
                    count += 1;
                }
            }
        }

        count
    }
}

#[test]
fn test() {
    let input = r#"#.#.#
.....
#.#.#
.....
#.#.#"#;

    assert_eq!(5, part_one(input));

    let input = r#"#...#
.....
.....
.....
#...#"#;

    assert_eq!(1, part_two(input));

    let input = r#"#.###
.##.#
##.##
.#.#.
.##.#"#;

    assert_eq!(5, part_two(input));

    let input = r#"#######
#######
#######
#######
#######
#######
#######"#;

    assert_eq!(196, part_two(input));
}
