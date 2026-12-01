use crate::solutions::Solution;
use crate::solutions::year2016::day08::Instruction::{Rect, RotateColumn, RotateRow};
use crate::utils::grid::Grid;
use crate::utils::point::Point;
use crate::utils::surface_range::SurfaceRange;
use std::str::FromStr;

pub struct Day08 {
    width: isize,
    height: isize,
}

impl Solution for Day08 {
    fn part_one(&self, input: &str) -> String {
        self.apply_on_screen(input).count_pixels_lit().to_string()
    }

    fn part_two(&self, input: &str) -> String {
        let screen = self.apply_on_screen(input);
        let grid = Grid::from(screen);

        println!("{}", grid);

        String::from("0")
    }
}

impl Day08 {
    fn parse<'a>(&self, input: &'a str) -> impl Iterator<Item = Instruction> + 'a + use<'a> {
        input.lines().map(|map| map.parse().unwrap())
    }

    fn apply_on_screen(&self, input: &str) -> Screen {
        let mut screen = Screen::new(self.width, self.height);

        self.parse(input)
            .for_each(|instruction| screen.apply(instruction));

        screen
    }
}

impl Default for Day08 {
    fn default() -> Self {
        Self {
            width: 50,
            height: 6,
        }
    }
}

#[derive(Clone)]
struct Screen {
    pixels: Vec<Point>,
    width: isize,
    height: isize,
}

impl Screen {
    fn new(width: isize, height: isize) -> Self {
        Self {
            pixels: Vec::new(),
            width,
            height,
        }
    }

    fn apply(&mut self, instruction: Instruction) {
        match instruction {
            Rect { width, height } => {
                for y in 0..height {
                    for x in 0..width {
                        self.pixels.push(Point::new(x, y));
                    }
                }
            }
            RotateRow { row, by } => self.pixels.iter_mut().filter(|p| p.y == row).for_each(|p| {
                let new_x = (p.x + by) % self.width;

                *p = Point::new(new_x, p.y);
            }),
            RotateColumn { col, by } => {
                self.pixels.iter_mut().filter(|p| p.x == col).for_each(|p| {
                    let new_y = (p.y + by) % self.height;

                    *p = Point::new(p.x, new_y);
                })
            }
        }
    }

    fn count_pixels_lit(&self) -> usize {
        self.pixels.len()
    }
}

#[derive(Debug)]
enum Instruction {
    Rect { width: isize, height: isize },
    RotateRow { row: isize, by: isize },
    RotateColumn { col: isize, by: isize },
}

impl FromStr for Instruction {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split_whitespace().collect();

        match parts.as_slice() {
            ["rect", dimensions] => {
                let (width, height) = dimensions.split_once('x').ok_or("Invalid rect format")?;

                Ok(Rect {
                    width: width.parse().map_err(|e| format!("Invalid width: {}", e))?,
                    height: height
                        .parse()
                        .map_err(|e| format!("Invalid height: {}", e))?,
                })
            }
            ["rotate", "row", row_spec, "by", amount] => {
                let row = row_spec
                    .strip_prefix("y=")
                    .ok_or("Invalid row format")?
                    .parse()
                    .map_err(|e| format!("Invalid row number: {}", e))?;

                let by = amount
                    .parse()
                    .map_err(|e| format!("Invalid amount: {}", e))?;

                Ok(RotateRow { row, by })
            }
            ["rotate", "column", col_spec, "by", amount] => {
                let col = col_spec
                    .strip_prefix("x=")
                    .ok_or("Invalid column format")?
                    .parse()
                    .map_err(|e| format!("Invalid column number: {}", e))?;

                let by = amount
                    .parse()
                    .map_err(|e| format!("Invalid amount: {}", e))?;

                Ok(RotateColumn { col, by })
            }
            _ => Err(format!("Unknown instruction: {}", s)),
        }
    }
}

impl From<Screen> for Grid<char> {
    fn from(value: Screen) -> Self {
        let mut grid = Grid::filled(SurfaceRange::rectangle(value.width, value.height), '.');

        for pixel in value.pixels {
            grid.modify(pixel, '#');
        }

        grid
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::grid::Grid;

    #[test]
    fn part_one_example() {
        let mut screen = Screen::new(7, 3);

        // First instruction
        let instruction = Instruction::from_str("rect 3x2").unwrap();
        screen.apply(instruction);

        let expected = r#"###....
###....
.......
"#;

        assert_eq!(expected, Grid::from(screen.clone()).to_string());

        // Second instruction
        let instruction = Instruction::from_str("rotate column x=1 by 1").unwrap();
        screen.apply(instruction);

        let expected = r#"#.#....
###....
.#.....
"#;

        assert_eq!(expected, Grid::from(screen.clone()).to_string());

        // Third instruction
        let instruction = Instruction::from_str("rotate row y=0 by 4").unwrap();
        screen.apply(instruction);

        let expected = r#"....#.#
###....
.#.....
"#;

        assert_eq!(expected, Grid::from(screen.clone()).to_string());

        // Fourth instruction
        let instruction = Instruction::from_str("rotate column x=1 by 1").unwrap();
        screen.apply(instruction);

        let expected = r#".#..#.#
#.#....
.#.....
"#;

        assert_eq!(expected, Grid::from(screen.clone()).to_string());
    }
}
