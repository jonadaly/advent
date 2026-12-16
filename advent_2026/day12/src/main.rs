use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::fs;

const NORTH: usize = 0;
const EAST: usize = 1;
const SOUTH: usize = 2;
const WEST: usize = 3;
const EXPANSIONS: usize = 8;

/// Fewest steps from one door to another, indexed as `distances[from][to]`.
/// `None` means the destination is unreachable.
type DoorDistances = [[Option<usize>; 4]; 4];
type DoorPosition = (usize, usize, usize); // (row, column, side)

struct Room {
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<char>>,
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("Could not read file");
    let rooms: HashMap<char, Room> = input
        .split("Room ")
        .filter(|block| !block.trim().is_empty())
        .map(parse_room)
        .collect();

    // Start with open cells and walls, then use Dijkstra to find the shortest paths between each room’s four middle doors.
    // Build larger rooms by reusing those door distances and adding one step to pass between rooms, then read off the
    // west-to-east distance for room T after eight expansions.

    // To initialise, create single-cell "rooms". All four doors of an open cell share one square. A wall can't be crossed.
    let cells = HashMap::from([('.', [[Some(0); 4]; 4]), ('#', [[None; 4]; 4])]);
    let mut distances: HashMap<char, DoorDistances> = rooms
        .iter()
        .map(|(&name, room)| (name, room_door_distances(&room.mundane, &cells)))
        .collect();

    // The first pass builds the diagrams as written. Each further pass expands
    // every room using the door distances from the previous pass.
    for _ in 0..=EXPANSIONS {
        distances = rooms
            .iter()
            .map(|(&name, room)| (name, room_door_distances(&room.recursive, &distances)))
            .collect();
    }

    let answer = distances[&'T'][WEST][EAST].unwrap();
    println!("Part 1: fewest steps is {answer}"); // 960368508048404
}

fn parse_room(block: &str) -> (char, Room) {
    let lines: Vec<&str> = block.lines().filter(|line| !line.is_empty()).collect();
    let name = lines[0].chars().nth(1).unwrap();
    // Each diagram is square, so its width tells us how many rows to read.
    let (recursive, mundane) = lines[1..].split_at(lines[1].len());
    let parse_grid = |rows: &[&str]| rows.iter().map(|row| row.chars().collect()).collect();
    (
        name,
        Room {
            recursive: parse_grid(recursive),
            mundane: parse_grid(mundane),
        },
    )
}

/// Summarize a grid of smaller rooms using only its four middle edge doors.
fn room_door_distances(
    grid: &[Vec<char>],
    smaller_rooms: &HashMap<char, DoorDistances>,
) -> DoorDistances {
    let size = grid.len();
    let last = size - 1;
    let middle = size / 2;

    let mut edge_doors = Vec::with_capacity(4 * size);
    for offset in 0..size {
        let is_middle = offset == middle;
        edge_doors.extend([
            ((0, offset, NORTH), is_middle),
            ((offset, last, EAST), is_middle),
            ((last, offset, SOUTH), is_middle),
            ((offset, 0, WEST), is_middle),
        ]);
    }

    let mut distances = [[None; 4]; 4];
    for &(start, start_is_middle) in &edge_doors {
        let steps_to = shortest_steps(grid, smaller_rooms, start);
        let (_, _, from_side) = start;

        for &(destination, destination_is_middle) in &edge_doors {
            let (row, col, to_side) = destination;
            if start_is_middle && destination_is_middle {
                distances[from_side][to_side] = steps_to[row][col][to_side];
            } else if start != destination {
                // Only middle openings can connect to other openings on the room's boundary.
                assert!(
                    steps_to[row][col][to_side].is_none(),
                    "unexpected connection"
                );
            }
        }
    }
    distances
}

/// Dijkstra from one door to all doors in the grid. Crossing a room costs
/// a variable number of steps. Stepping through a door to its neighbor costs one.
fn shortest_steps(
    grid: &[Vec<char>],
    smaller_rooms: &HashMap<char, DoorDistances>,
    start: DoorPosition,
) -> Vec<Vec<[Option<usize>; 4]>> {
    let size = grid.len();
    let mut steps_to = vec![vec![[None; 4]; size]; size];
    let mut queue = BinaryHeap::from([Reverse((0, start))]);

    while let Some(Reverse((steps, (row, col, door)))) = queue.pop() {
        // The first time a door comes off the heap is its shortest path.
        if steps_to[row][col][door].is_some() {
            continue;
        }
        steps_to[row][col][door] = Some(steps);

        // Walk to another door in the same room.
        let room = grid[row][col];
        for (other_door, distance) in smaller_rooms[&room][door].into_iter().enumerate() {
            if let Some(distance) = distance {
                queue.push(Reverse((steps + distance, (row, col, other_door))));
            }
        }

        // Step into the neighboring room and arrive at its opposite door.
        let neighbor = match door {
            NORTH if row > 0 => (row - 1, col, SOUTH),
            EAST if col + 1 < size => (row, col + 1, WEST),
            SOUTH if row + 1 < size => (row + 1, col, NORTH),
            WEST if col > 0 => (row, col - 1, EAST),
            _ => continue,
        };
        queue.push(Reverse((steps + 1, neighbor)));
    }
    steps_to
}
