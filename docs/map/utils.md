<!-- Maintained by the /commit skill. Facts only: no hints, no diagnoses. -->
# Reference map of `src/utils/` (import as `crate::utils::<module>`)

Conventions: `Point` = 2D `isize` (x right, y down presumably; North = y-1). Grid coordinates are `isize` everywhere except `LightGrid` (`usize`).

## `utils/point.rs` — 2D integer point + neighbour/move helpers
- **Types/traits:** `Point{x,y: isize}` (Copy, Hash, Ord; `Add/Sub/Neg/Mul<isize>`, `FromStr` "x,y", `Display`, `Into<(usize,usize)>`)
- **Key API:** `Point::new(x,y)`; `adjacent()->[Point;4]`; `adjacent_with_diagonals()->[Point;8]`; `adjacent_vectors()->[Vector;4]`; `adjacent_with_diagonal_vectors()->[Vector;8]`; `adjacent_in_directions(Vec<Direction>)`; `move_in(Direction)`; `move_in_with_length(Direction,isize)`; `north()/south()/east()/west()/north_east()...`; `manhattan_distance(&Point)->isize`; `direction(&Point)->Direction`; `with_x(x)/with_y(y)`
- **Good for:** any 2D coordinate puzzle: 4/8-neighbour walking, Manhattan distance, offsets via `+`/`*`, parsing "x,y".
- **Used in:** 2015/day03 2015/day06 2016/day01 2016/day08 2016/day13 2023/day10 2023/day11 2023/day13 2023/day14 2023/day16 2023/day17 2023/day18 2023/day21 2023/day23 2023/day24 2024/day04 2024/day06 2024/day08 2024/day10 2024/day13 2024/day14 2024/day15 2024/day16 2024/day18 2024/day20 2024/day21 2025/day04 2025/day07 2025/day09

## `utils/point3d.rs` — 3D integer point
- **Types/traits:** `Point3D{x,y,z: isize}` (`Add/Sub/Mul<isize>`, `FromStr`/`From<&str>` "x,y,z", `Display`)
- **Key API:** `new(x,y,z)`; `down()`/`up()` (z-1 / z+1); `distance(&Self)->f64` (Euclidean)
- **Good for:** 3D coordinates: falling bricks, hailstones, junction boxes / nearest-point clustering.
- **Used in:** 2023/day22 2023/day24 2025/day08

## `utils/direction.rs` — compass direction enum
- **Types/traits:** `Direction` {North, East, South, West, NorthEast, SouthEast, SouthWest, NorthWest} (Copy, Hash, Ord, Display)
- **Key API:** `cw()`, `ccw()`, `opposite()` (90-degree turns on the 4 cardinals; internal ordered DIRECTIONS arrays are private)
- **Good for:** facing/turning (robots, beams, guards), direction state in search.
- **Used in:** 2016/day01 2016/day02 2023/day10 2023/day14 2023/day16 2023/day17 2023/day18 2023/day23 2024/day06 2024/day15 2024/day16 2024/day21

## `utils/rotation.rs` — turn enum
- **Types/traits:** `Rotation{Clockwise, CounterClockwise}`
- **Key API:** none (consumed by `Vector::rotate`)
- **Good for:** parsing "L"/"R" turn instructions.
- **Used in:** 2016/day01

## `utils/vector.rs` — position + facing (a "walker")
- **Types/traits:** `Vector{position: Point, facing: Direction}` (Hash/Copy, Display) — handy as a search-state key
- **Key API:** `new(Point,Direction)`; `position()`, `facing()`; `forward()`, `forward_with_length(n)`, `backward()`; `rotate(Rotation)`, `rotate_cw()`, `rotate_ccw()`, `rotate_to_direction(Direction)`, `opposite()`
- **Good for:** state = (pos, dir) in Dijkstra/BFS (mazes, mirrors, crucibles), turtle-style walkers.
- **Used in:** 2016/day01 2023/day16 2023/day17 2023/day23 2024/day06 2024/day16

## `utils/grid.rs` — sparse char/cell grid backed by `HashMap<Point,T>`
- **Types/traits:** `Grid<T>` (Display, `From<&str>`, `FromIterator<(Point,T)>`, `IntoIterator`; caches row/column ranges); `PrintableOnGrid` trait (`print(&self,&mut Grid)`; blanket for `[U]`) to draw items onto a grid
- **Key API:** parse: `Grid::from(&str)`, `from_custom(input, fn(char)->T)`, `from_custom_as_bytes(input, fn(&u8)->T)`, `filled(SurfaceRange, elem)`, `new(HashMap)`
  - read: `get(x,y)`, `get_for_point(&Point)`, `is_for_point(&Point, elem)`, `is_in(&Point)`, `get_first_position(&T)`, `get_all_positions(&T)`, `find(&fn)`, `elements_with_points()->HashMap<T,Vec<Point>>`, `iter()`, `all()`, `top_left_corner_element()`
  - shape: `rows()`, `columns()` (BTreeMaps), `rows_range()`, `columns_range()`, `surface()->SurfaceRange`
  - mutate: `modify(Point,T)`, `modify_many(..)`, `modify_many_with(.., fn)`, `insert_row(s)/insert_column(s)(..)` (shifts others; galaxy expansion), `print(&impl PrintableOnGrid)`
  - regions: `get_all_regions()->Vec<FilledRegion>` (flood-fill of equal cells)
- **Good for:** most char-grid puzzles (mazes, maps, garden plots, rock platforms), flood-fill regions, expanding universes, rendering results.
- **Used in:** 2016/day08 2023/day10 2023/day11 2023/day13 2023/day14 2023/day16 2023/day17 2023/day21 2023/day23 2024/day04 2024/day06 2024/day08 2024/day10 2024/day12 2024/day15 2024/day16 2024/day20 2024/day21 2024/day25 2025/day04 2025/day07

## `utils/light_grid.rs` — dense Vec-backed grid, `usize` coords
- **Types/traits:** `LightGrid<T>` (`FromStr` for `u8` and `char` cells, Display)
- **Key API:** `new(cells,w,h)`; `from_str_with(input, fn)`; `get(x,y)`, `get_mut`, `set`; `width()`, `height()`; `iter()`/`iter_mut()` yielding `(x,y,&T)`; `map(fn)`; `count(pred)`; `count_equal(&T)`; `adjacent_with_diagonals(x,y)->Vec<(usize,usize)>`
- **Good for:** fast cellular automata / Game-of-Life style simulation on a bounded grid (no negative coords).
- **Used in:** 2015/day18

## `utils/surface_range.rs` — axis-aligned rectangle (x Range x y Range)
- **Types/traits:** `SurfaceRange{x_range,y_range}`; `From<(Point,Point)>`
- **Key API:** `new(Range,Range)`; `from_points(x0,x1,y0,y1)`; `square(n)`, `rectangle(w,h)`; `x()/columns()`, `y()/rows()`; `contains(Point)`; `area()`, `perimeter()`; `top_left_corner()`, `bottom_right_corner()`; `vectors_pointing_inwards()`; `points()->Vec<Point>`
- **Good for:** bounds checks ("is point inside the map"), enumerating all points of a rectangle, area/perimeter.
- **Used in:** 2015/day06 2016/day08 2023/day14 2023/day24 2024/day06 2024/day08 2024/day14 2024/day15 2024/day18 2025/day09

## `utils/range.rs` — inclusive `isize` interval
- **Types/traits:** `Range{start,end}` (Display, `From<RangeInclusive<isize>>`, `TryFrom<(&str,&str)>`); constructors return `Result<_,String>`
- **Key API:** `new(a,b)`, `from_unordered(a,b)`, `with_length(start,len)`; `start()/end()/len()`; `contains(n)`; `collide(&other)->bool`; `intersect(&other)->Result<Range>`; `diff(&other)->Vec<Range>` (subtract); `move_start_at(s)`; `iter()`, `rev_iter()`; `is_before(v)`, `is_after(v)`
- **Good for:** interval puzzles: seed/ID ranges, overlapping/merging, splitting ranges by maps, 1D mirrors/segments.
- **Used in:** 2023/day05 2023/day13 2023/day14 2023/day19 2024/day15 2025/day02 2025/day05

## `utils/line.rs` — general 2D line segment
- **Types/traits:** `Line{start,end: Point}`
- **Key API:** `new(Point,Point)`; `intersect(self,&other)->Option<Point>`; `is_on(&Point)`
- **Good for:** arbitrary (diagonal) segment intersection, point-on-line tests (hailstone paths, beams).
- **Used in:** 2023/day24 2025/day07

## `utils/grid_line.rs` — axis-aligned segment (horizontal/vertical only)
- **Types/traits:** `GridLine::{Horizontal{y,x_start,x_end}, Vertical{x,y_start,y_end}}`; implements `Intersect<GridLine>`
- **Key API:** `new(Point,Point)->Option<Self>`; `start()/end()`; `is_vertical()/is_horizontal()`; `points()`; `is_on(&Point)`; `extend()` (grow by 1 each side); `moved(Direction)`; `direction()`
- **Good for:** rectilinear polygon edges / trench outlines, segment-segment overlap tests on grids.
- **Used in:** only indirectly via `polygon` (2025/day09); no direct solution import

## `utils/polygon.rs` — rectilinear polygon from points
- **Types/traits:** `Polygon` (`FromIterator<Point>`); implements `IsInside<Point>`, `IsInside<Polygon>`, `Intersect<Polygon>`, `Intersect<GridLine>`
- **Key API:** `points()`; `Polygon::rectangle(corner_a, corner_b)`; `extend()` (outward by 1); trait calls `is_inside(&Point)`, `is_inside(&Polygon)`, `intersect(..)`
- **Good for:** "is this rectangle fully inside the red/green loop" tests, point-in-polygon.
- **Used in:** 2025/day09

## `utils/filled_region.rs` — hole-free connected point set
- **Types/traits:** `FilledRegion` (`TryFrom<HashSet<Point>>` fails if disconnected/holey; `From<Polygon>`; implements `IsInside<Polygon>`)
- **Key API:** `area()`, `perimeter()`, `corners()` (== number of sides), `points()->HashSet<Point>`
- **Good for:** garden-plot fence price (perimeter / sides x area), region measurements; produced by `Grid::get_all_regions()`.
- **Used in:** 2025/day09 directly; 2024/day12 via `Grid::get_all_regions` (grep suggests day12 uses regions)

## `utils/shoelace_formula.rs` — polygon area
- **Types/traits:** none
- **Key API:** `shoelace_formula(&[Point]) -> isize` (signed-area based; combine with Pick's theorem for lattice-point counts)
- **Good for:** area of a loop / lava lagoon outline, interior-point count.
- **Used in:** 2023/day10 2023/day18

## `utils/deltoid_surface.rs` — Manhattan-distance diamond
- **Types/traits:** `DeltoidSurface{point, distance}`
- **Key API:** `new(Point, distance)`; `points()->Vec<Point>` (all points within Manhattan distance)
- **Good for:** "cheat"/teleport radius, sensor ranges (Manhattan balls).
- **Used in:** 2024/day20

## `utils/moving_point.rs` — position + velocity
- **Types/traits:** `MovingPoint{position, velocity: Point}`; `From<(Point,Point)>`
- **Key API:** `position()`, `velocity()`, `with_position(Point)`
- **Good for:** robots/particles moving each tick (wrap-around done by caller).
- **Used in:** 2024/day14

## `utils/math.rs` — gcd / lcm / divisors
- **Types/traits:** `Math` (impl for `usize`); `MathSlice` (impl for `[usize]`); `Divisors` iterator
- **Key API:** `a.gcd(b)`, `a.lcm(b)`, `n.divisors()`; slice `.lcm()`, `.gcd()` (fold over all)
- **Good for:** cycle synchronisation (ghosts, module pulses -> LCM of periods), divisor-sum puzzles (e.g. infinite elves/presents).
- **Used in:** 2023/day08 2023/day20 (`divisors` currently unused in solutions)

## `utils/binary.rs` — usize wrapper with binary parse/format
- **Types/traits:** `Binary(usize)` (`FromStr` from "0101", `Display`/`fmt::Binary`, `From<usize>`)
- **Key API:** `Binary::new(v)`, `get()`
- **Good for:** bitmask puzzles (lights/buttons as bit patterns).
- **Used in:** 2025/day10

## `utils/pair_generator.rs` — pair combinations
- **Key API:** `pairs(Vec<T>)->Vec<(T,T)>` (all unordered pairs); `unique_pairs(Vec<T>, k)->Vec<Vec<(T,T)>>` (sets of k pairwise-disjoint pairs)
- **Good for:** all-pairs distances (galaxies, antennas), pairing up gates/wires.
- **Used in:** 2023/day11 2023/day24 2024/day24

## `utils/chain_pattern_finder.rs` — cycle detection in a stream of states
- **Types/traits:** `Chain` (stores `Vec<String>` states)
- **Key API:** `Chain::new(Vec<String>)`; `push(String)->Option<(usize,usize)>` (returns indices of first repeat => cycle start/end); `last()`; `push_and_start_watch(String)`
- **Good for:** spotting repetition so you can skip a huge number of iterations (spin cycles, billion-step simulations).
- **Used in:** 2023/day08

## `utils/traits.rs` — shared geometry traits
- **Types/traits:** `IsInside<T>{ is_inside(&self,&T)->bool }`, `Intersect<T>{ intersect(&self,&T)->bool }`
- **Good for:** implemented by Polygon/GridLine/FilledRegion; import to call the methods.
- **Used in:** 2025/day09

## `utils/crypto/md5.rs` — MD5 digest helpers (crate `md5`)
- **Types/traits:** `DigestExt` for `md5::Digest`
- **Key API:** `starts_with_five_zeros()`, `starts_with_six_zeros()` (byte-level check, no hex formatting)
- **Good for:** AdventCoin / door-password hashing loops.
- **Used in:** 2015/day04 2016/day05

## `utils/combinatorics/subset_sum.rs` — subset sums
- **Key API:** `find_subset_sum<T>(&[T], target: T)->Vec<Vec<T>>` (all subsets summing to target; `T: Copy+Default+Ord+Sub`)
- **Good for:** container-filling / exact-sum combination counts.
- **Used in:** 2015/day17

## `utils/graphs/graph.rs` — simple generic graph
- **Types/traits:** `Graph<T>` (directed or undirected; nodes/edges/neighbour map)
- **Key API:** `Graph::undirected()`, `directed()`; `add_edge(a,b)`; `nodes()`; `neighbours(&n)`; `cycles()`; `cycles_3_elements()` (triangles); `maximal_cliques()`
- **Good for:** LAN-party style cliques/triangles, reachability over named nodes; feeds `AllPaths`.
- **Used in:** 2024/day23 2025/day11

## `utils/graphs/all_paths.rs` — enumerate / count paths
- **Types/traits:** `AllPaths<'a,T>` (`From<&Graph>`, `From<&HashMap<T,Vec<T>>>`); `IsEnd<T>` (end = single node or any of a Vec)
- **Key API:** `AllPaths::new(adjacency fn)`; `paths(start,end)->Vec<VecDeque<T>>`; `count_paths(start,end)->usize`
- **Good for:** DAG path counting/enumeration (device wiring).
- **Used in:** 2025/day11

## `utils/graphs/dijkstra.rs` — Dijkstra with multiple starts
- **Types/traits:** `Dijkstra<T>` (boxed neighbours + cost closures; uses private `state_utils::State`)
- **Key API:** `Dijkstra::new(Box<neighbours>, Box<cost>)`; `cost(starts, &is_end)->Option<usize>`; `all_paths(starts,&is_end)->Vec<VecDeque<T>>` (all optimal paths)
- **Good for:** weighted shortest path over arbitrary states (e.g. `Vector` states with turn costs), counting best-path tiles.
- **Used in:** 2023/day17 2024/day16 2024/day21

## `utils/graphs/a_star.rs` — A* with builder
- **Types/traits:** `AStar<T,I>`, `AStarBuilder<T,I>`
- **Key API:** `AStarBuilder::init(&neighbours, &distance_heuristic).memory_size(n).build()`; `path(start,end)->Option<Vec<T>>`
- **Good for:** shortest path to a single target on grids/mazes with a heuristic (BFS-like unit-cost grids).
- **Used in:** 2016/day13 2024/day18

## `utils/graphs/longest_path.rs` — longest path
- **Key API:** `LongestPath::new(&adjacency, &cost)`; `cost(start,end)->usize`
- **Good for:** longest simple path on a (compressed) graph, like long hiking trails.
- **Used in:** 2023/day23

## `utils/graphs/travelling_salesman.rs` — TSP over a weighted graph
- **Types/traits:** `TravellingSalesman<T>` (Default)
- **Key API:** `add(from,to,weight)`; `find_shortest_path_cost()->Option<usize>`; `find_longest_path_cost()->Option<usize>` (visit-all-nodes permutations; small inputs only)
- **Good for:** "visit every city exactly once" shortest/longest route, seating-like permutation problems.
- **Used in:** 2015/day09

## `utils/graphs/state_utils.rs` — private `State{node,cost}` min-heap ordering helper (internal to Dijkstra/A*; not exported).

## Observations
- All modules are `pub mod` in `utils/mod.rs`; `graphs::state_utils` is private.
- Unused in solutions: `grid_line` (only via `polygon`), `rotation` only 2016/day01, `Math::divisors`/`Divisors`, `MathSlice::gcd`.
- Overlap: `Grid` (HashMap, isize, negative coords OK) vs `LightGrid` (Vec, usize, bounded); `Line` (general) vs `GridLine` (axis-aligned); `AStar` vs `Dijkstra` vs `AllPaths` for path finding; `Range`/`SurfaceRange` for 1D/2D bounds; `shoelace_formula` vs `Polygon` for area/inside tests.
