use crate::utils::direction::Direction;
use crate::utils::filled_region::FilledRegion;
use crate::utils::point::Point;
use crate::utils::range::Range;
use crate::utils::surface_range::SurfaceRange;
use itertools::Itertools;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::fmt;
use std::fmt::{Debug, Display};
use std::hash::Hash;

#[derive(Debug, Clone)]
pub struct Grid<T> {
    cells: HashMap<Point, T>,
    columns_range: Range,
    rows_range: Range,
}

impl<T> Grid<T>
where
    T: PartialEq,
{
    pub fn new(cells: HashMap<Point, T>) -> Self {
        let columns_range = Self::calculate_columns_range(&cells);
        let rows_range = Self::calculate_rows_range(&cells);

        Self {
            cells,
            columns_range,
            rows_range,
        }
    }

    pub fn from_custom(input: &str, func: fn(char) -> T) -> Self {
        let cells: HashMap<Point, T> = input
            .lines()
            .enumerate()
            .flat_map(|(y, line)| -> Vec<(Point, T)> {
                line.chars()
                    .enumerate()
                    .map(|(x, c)| (Point::new(x as isize, y as isize), func(c)))
                    .collect()
            })
            .collect();

        Self::new(cells)
    }

    pub fn from_custom_as_bytes(input: &str, func: fn(&u8) -> T) -> Self {
        let cells: HashMap<Point, T> = input
            .lines()
            .enumerate()
            .flat_map(|(y, line)| -> Vec<(Point, T)> {
                line.as_bytes()
                    .iter()
                    .enumerate()
                    .map(|(x, c)| (Point::new(x as isize, y as isize), func(c)))
                    .collect()
            })
            .collect();

        Self::new(cells)
    }

    #[allow(dead_code)]
    pub fn filled(surface_range: SurfaceRange, element: T) -> Self
    where
        T: Clone,
    {
        let mut cells: HashMap<Point, T> = HashMap::with_capacity(surface_range.area());

        for x in surface_range.columns().iter() {
            for y in surface_range.rows().iter() {
                cells.insert(Point::new(x, y), element.clone());
            }
        }

        Self::new(cells)
    }

    pub fn get(&self, x: isize, y: isize) -> Option<&T> {
        self.cells.get(&Point::new(x, y))
    }

    pub fn get_for_point(&self, point: &Point) -> Option<&T> {
        self.cells.get(point)
    }

    pub fn is_for_point(&self, point: &Point, element: T) -> bool {
        self.get_for_point(point).is_some_and(|e| e == &element)
    }

    pub fn get_first_position(&self, element: &T) -> Option<Point> {
        self.cells.iter().find_map(|(p, e)| {
            if element == e {
                return Some(*p);
            }

            None
        })
    }

    pub fn get_all_positions(&self, element: &T) -> Vec<Point> {
        self.cells
            .iter()
            .filter(|(_, e)| element == *e)
            .map(|(p, _)| *p)
            .collect()
    }

    pub fn is_in(&self, point: &Point) -> bool {
        self.columns_range.contains(point.x) && self.rows_range.contains(point.y)
    }

    pub fn rows(&self) -> BTreeMap<isize, BTreeMap<&Point, &T>> {
        self.rows_range
            .iter()
            .map(|y| {
                let cells_in_row = self
                    .cells
                    .iter()
                    .filter(|&(&point, _)| point.y == y)
                    .collect();

                (y, cells_in_row)
            })
            .collect()
    }

    pub fn columns(&self) -> BTreeMap<isize, BTreeMap<&Point, &T>> {
        self.columns_range
            .iter()
            .map(|x| {
                let cells_in_column = self
                    .cells
                    .iter()
                    .filter(|&(&point, _)| point.x == x)
                    .collect();

                (x, cells_in_column)
            })
            .collect()
    }

    pub fn insert_rows(&mut self, rows: Vec<isize>, element: T)
    where
        T: Clone,
    {
        for row in rows.iter().sorted().rev() {
            self.insert_row(*row, element.clone());
        }
    }

    pub fn insert_row(&mut self, row: isize, element: T)
    where
        T: Clone,
    {
        self.move_rows_to_south_from(row);
        self.add_row(row, element);
        self.recalculate_ranges();
    }

    pub fn insert_columns(&mut self, columns: Vec<isize>, element: T)
    where
        T: Clone,
    {
        for column in columns.iter().sorted().rev() {
            self.insert_column(*column, element.clone());
        }
    }

    pub fn insert_column(&mut self, column: isize, element: T)
    where
        T: Clone,
    {
        self.move_columns_to_east_from(column);
        self.add_column(column, element);
        self.recalculate_ranges();
    }

    pub fn rows_range(&self) -> Range {
        self.rows_range
    }

    pub fn columns_range(&self) -> Range {
        self.columns_range
    }

    pub fn surface(&self) -> SurfaceRange {
        SurfaceRange::new(self.columns_range(), self.rows_range())
    }

    pub fn modify(&mut self, point: Point, new_value: T) {
        *self.cells.get_mut(&point).unwrap() = new_value;
    }

    #[allow(dead_code)]
    pub fn modify_many(&mut self, points: Vec<Point>, new_value: T)
    where
        T: Clone,
    {
        for point in points {
            self.modify(point, new_value.clone())
        }
    }

    pub fn modify_many_with<F>(&mut self, points: Vec<Point>, mut func: F)
    where
        F: FnMut(&mut T),
    {
        for point in points {
            self.cells.entry(point).and_modify(&mut func);
        }
    }

    fn move_rows_to_south_from(&mut self, from: isize) {
        for y in self
            .rows_range
            .iter()
            .skip(from as usize)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
        {
            for x in self.columns_range.iter() {
                let old = Point::new(x, y);
                let new = old.move_in(Direction::South);

                self.replace_position(&old, new);
            }
        }
    }

    fn replace_position(&mut self, old: &Point, new: Point) {
        if let Some(v) = self.cells.remove(old) {
            self.cells.insert(new, v);
        }
    }

    fn move_columns_to_east_from(&mut self, from: isize) {
        for x in self
            .columns_range
            .iter()
            .skip(from as usize)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
        {
            for y in self.rows_range.iter() {
                let old = Point::new(x, y);
                let new = old.move_in(Direction::East);

                self.replace_position(&old, new);
            }
        }
    }

    fn add_row(&mut self, row: isize, element: T)
    where
        T: Clone,
    {
        for x in self.columns_range.iter() {
            let new = Point::new(x, row);

            self.cells.insert(new, element.clone());
        }
    }

    fn add_column(&mut self, column: isize, element: T)
    where
        T: Clone,
    {
        for y in self.rows_range.iter() {
            let new = Point::new(column, y);

            self.cells.insert(new, element.clone());
        }
    }

    fn calculate_rows_range(cells: &HashMap<Point, T>) -> Range {
        let y: Vec<isize> = cells.keys().map(|k| k.y).collect();

        Range::new(*y.iter().min().unwrap(), *y.iter().max().unwrap()).unwrap()
    }

    fn calculate_columns_range(cells: &HashMap<Point, T>) -> Range {
        let x: Vec<isize> = cells.keys().map(|k| k.x).collect();

        Range::new(*x.iter().min().unwrap(), *x.iter().max().unwrap()).unwrap()
    }

    fn recalculate_ranges(&mut self) {
        self.columns_range = Self::calculate_columns_range(&self.cells);
        self.rows_range = Self::calculate_rows_range(&self.cells)
    }

    pub fn elements_with_points(&self) -> HashMap<T, Vec<Point>>
    where
        T: Eq + Hash + Clone,
    {
        let mut elements: HashMap<T, Vec<Point>> = HashMap::new();
        let surface_range = self.surface();

        for x in surface_range.columns().iter() {
            for y in surface_range.rows().iter() {
                let element = self.get(x, y).unwrap();

                elements
                    .entry(element.clone())
                    .or_default()
                    .push(Point::new(x, y));
            }
        }

        elements
    }

    pub fn find<F>(&self, find_func: &F) -> Option<(&Point, &T)>
    where
        F: Fn(&Point, &T) -> bool,
    {
        self.cells
            .iter()
            .find(|(point, element)| find_func(point, element))
    }

    pub fn get_all_regions(&self) -> Vec<FilledRegion> {
        let surface = self.surface();
        let mut visited: HashSet<Point> = HashSet::new();

        let mut regions: Vec<FilledRegion> = Vec::new();

        while visited.len() != surface.area() {
            let not_visited_func = |point: &Point, _element: &T| !visited.contains(point);
            let not_visited = self.find(&not_visited_func).unwrap();

            let region = self.extract_region(not_visited.0);

            visited.extend(region.points());
            regions.push(region);
        }

        regions
    }

    /// It is flood fill algorithm implementation
    fn extract_region(&self, starting_point: &Point) -> FilledRegion {
        let element = self.get_for_point(starting_point).unwrap();
        let mut visited: HashSet<Point> = HashSet::from_iter(vec![*starting_point]);
        let mut queue = VecDeque::from(vec![*starting_point]);

        while let Some(point) = queue.pop_front() {
            let adjacent = point.adjacent();
            let neighbours_with_the_same_element = adjacent
                .iter()
                .filter(|p| {
                    self.get_for_point(p).is_some_and(|e| e == element) && !visited.contains(p)
                })
                .collect_vec();

            visited.extend(neighbours_with_the_same_element.clone());

            for neighbour in neighbours_with_the_same_element {
                queue.push_back(*neighbour);
            }
        }

        FilledRegion::try_from(visited).unwrap()
    }

    pub fn _elements_in_surface(&self, element: T, surface: SurfaceRange) -> Vec<Point> {
        self.cells
            .iter()
            .filter_map(|(point, e)| {
                if e == &element && surface.contains(*point) {
                    Some(*point)
                } else {
                    None
                }
            })
            .collect()
    }

    pub fn top_left_corner_element(&self) -> Option<&T> {
        let top_left = self.surface().top_left_corner();

        self.get_for_point(&top_left)
    }

    #[allow(dead_code)]
    pub fn print<P>(&mut self, printable: &P)
    where
        P: PrintableOnGrid<Cell = T> + ?Sized,
    {
        printable.print(self)
    }

    pub fn all(&self) -> HashMap<Point, T>
    where
        T: Clone,
    {
        self.cells.clone()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&Point, &T)> {
        self.cells.iter()
    }
}

impl<T> Display for Grid<T>
where
    T: Display + Ord,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut printed_grid = String::new();
        for y in self.rows_range.iter() {
            for x in self.columns_range.iter() {
                let el = self.get(x, y).unwrap();

                printed_grid += el.to_string().as_str()
            }

            printed_grid += "\n";
        }

        write!(f, "{}", printed_grid)
    }
}

impl<T> From<&str> for Grid<T>
where
    T: From<char> + PartialEq,
{
    fn from(value: &str) -> Self {
        let cells: HashMap<Point, T> = value
            .lines()
            .enumerate()
            .flat_map(|(y, line)| -> Vec<(Point, T)> {
                line.chars()
                    .enumerate()
                    .map(|(x, c)| (Point::new(x as isize, y as isize), T::from(c)))
                    .collect()
            })
            .collect();

        Grid::new(cells)
    }
}

pub trait PrintableOnGrid {
    type Cell;
    fn print(&self, grid: &mut Grid<Self::Cell>);
}

impl<U> PrintableOnGrid for [U]
where
    U: PrintableOnGrid,
{
    type Cell = U::Cell;
    fn print(&self, grid: &mut Grid<Self::Cell>) {
        for item in self {
            item.print(grid);
        }
    }
}

impl<T> IntoIterator for Grid<T>
where
    T: PartialEq,
{
    type Item = (Point, T);
    type IntoIter = std::collections::hash_map::IntoIter<Point, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.cells.into_iter()
    }
}

impl<'a, T> IntoIterator for &'a Grid<T>
where
    T: PartialEq,
{
    type Item = (&'a Point, &'a T);
    type IntoIter = std::collections::hash_map::Iter<'a, Point, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.cells.iter()
    }
}

impl<T> FromIterator<(Point, T)> for Grid<T>
where
    T: PartialEq,
{
    fn from_iter<I: IntoIterator<Item = (Point, T)>>(iter: I) -> Self {
        let cells: HashMap<Point, T> = iter.into_iter().collect();
        Grid::new(cells)
    }
}

#[cfg(test)]
mod tests {
    use crate::utils::grid::Grid;
    use crate::utils::point::Point;
    use std::collections::{BTreeMap, HashMap};

    #[test]
    fn get() {
        let grid: Grid<char> = grid();

        assert_eq!(Some(&'A'), grid.get(0, 0));
        assert_eq!(Some(&'B'), grid.get(1, 0));
        assert_eq!(Some(&'C'), grid.get(0, 1));
        assert_eq!(Some(&'D'), grid.get(1, 1));

        assert!(grid.get(1, 2).is_none())
    }

    #[test]
    fn get_first_position() {
        let mut hash_map: HashMap<Point, char> = HashMap::new();
        hash_map.insert(Point::new(2, 3), 'X');

        let grid = Grid::new(hash_map);

        assert_eq!(Point::new(2, 3), grid.get_first_position(&'X').unwrap());

        assert!(grid.get_first_position(&'A').is_none())
    }

    #[test]
    fn display() {
        let grid: Grid<char> = grid();

        assert_eq!("AB\nCD\n", grid.to_string());
    }

    #[test]
    fn rows() {
        let grid: Grid<char> = grid();
        let rows = grid.rows();

        let row_1: Vec<char> = get_chars(&rows, 0);
        assert_eq!(2, row_1.len());
        assert!(row_1.contains(&'A'));
        assert!(row_1.contains(&'B'));

        let row_2: Vec<char> = get_chars(&rows, 1);
        assert_eq!(2, row_2.len());
        assert!(row_2.contains(&'C'));
        assert!(row_2.contains(&'D'));
    }

    #[test]
    fn columns() {
        let grid: Grid<char> = grid();
        let columns = grid.columns();

        let column_1: Vec<char> = get_chars(&columns, 0);
        assert_eq!(2, column_1.len());
        assert!(column_1.contains(&'A'));
        assert!(column_1.contains(&'C'));

        let column_2: Vec<char> = get_chars(&columns, 1);
        assert_eq!(2, column_2.len());
        assert!(column_2.contains(&'B'));
        assert!(column_2.contains(&'D'));
    }

    #[test]
    fn insert_row() {
        let mut grid: Grid<char> = grid();

        grid.insert_row(1, '.');
        assert_eq!("AB\n..\nCD\n", grid.to_string());

        grid.insert_row(3, '.');
        assert_eq!("AB\n..\nCD\n..\n", grid.to_string());

        grid.insert_row(0, '.');
        assert_eq!("..\nAB\n..\nCD\n..\n", grid.to_string());
    }

    #[test]
    fn insert_column() {
        let mut grid: Grid<char> = grid();

        grid.insert_column(1, '.');
        assert_eq!("A.B\nC.D\n", grid.to_string());

        grid.insert_column(3, '.');
        assert_eq!("A.B.\nC.D.\n", grid.to_string());

        grid.insert_column(0, '.');
        assert_eq!(".A.B.\n.C.D.\n", grid.to_string());
    }

    #[test]
    fn insert_columns() {
        let mut grid: Grid<char> = grid();

        grid.insert_columns(vec![1, 2, 0], '.');

        assert_eq!(".A.B.\n.C.D.\n", grid.to_string());
    }

    #[test]
    fn insert_rows() {
        let mut grid: Grid<char> = grid();

        grid.insert_rows(vec![1, 2, 0], '.');

        assert_eq!("..\nAB\n..\nCD\n..\n", grid.to_string());
    }

    #[test]
    fn elements_with_points() {
        const GRID: &str = r#".....
..a.b
a..a.
.....
....a"#;

        let mut expected: HashMap<char, Vec<Point>> = HashMap::new();
        expected.insert(
            'a',
            vec![
                Point::new(2, 1),
                Point::new(0, 2),
                Point::new(3, 2),
                Point::new(4, 4),
            ],
        );
        expected.insert('b', vec![Point::new(4, 1)]);

        let grid: Grid<char> = Grid::from(GRID);
        let mut result = grid.elements_with_points();
        result.remove(&'.');

        for value in expected.values_mut() {
            value.sort();
        }
        for value in result.values_mut() {
            value.sort();
        }

        assert_eq!(expected, result);
    }

    #[test]
    fn test_iter_map_collect() {
        let grid: Grid<char> = Grid::from("ab\ncd");

        let upper: Grid<char> = grid
            .iter()
            .map(|(&point, &c)| (point, c.to_ascii_uppercase()))
            .collect();

        assert_eq!(upper.to_string(), "AB\nCD\n");
    }

    #[test]
    fn test_into_iter_map_collect() {
        let grid: Grid<char> = Grid::from("12\n34");

        let numbers: Grid<u32> = grid
            .into_iter()
            .map(|(point, c)| (point, c.to_digit(10).unwrap()))
            .collect();

        assert_eq!(Some(&1), numbers.get(0, 0));
        assert_eq!(Some(&2), numbers.get(1, 0));
        assert_eq!(Some(&3), numbers.get(0, 1));
        assert_eq!(Some(&4), numbers.get(1, 1));
    }

    #[test]
    fn test_for_loop() {
        let grid: Grid<char> = Grid::from("AB\nCD");

        let mut chars = Vec::new();
        for (_, c) in &grid {
            chars.push(*c);
        }

        assert_eq!(chars.len(), 4);
        assert!(chars.contains(&'A'));
    }

    fn grid() -> Grid<char> {
        let mut hash_map: HashMap<Point, char> = HashMap::new();
        hash_map.insert(Point::new(0, 0), 'A');
        hash_map.insert(Point::new(0, 1), 'C');
        hash_map.insert(Point::new(1, 1), 'D');
        hash_map.insert(Point::new(1, 0), 'B');

        Grid::new(hash_map)
    }

    fn get_chars(
        data: &BTreeMap<isize, BTreeMap<&Point, &char>>,
        row_or_column: isize,
    ) -> Vec<char> {
        data.get(&row_or_column)
            .unwrap()
            .iter()
            .map(|(_, &&c)| c)
            .collect()
    }
}
