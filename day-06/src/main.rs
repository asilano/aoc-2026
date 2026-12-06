use std::collections::{HashMap, HashSet, VecDeque};

use input_curler::input_for;

const SAMPLE: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

fn main() {
    let data = input_for(6).unwrap();

    let sample_connections = parse_connections(SAMPLE);
    let connections = parse_connections(&data);

    let sample_one = part_one(sample_connections.clone());
    println!("Sample one: {}", sample_one);

    let answer_one = part_one(connections.clone());
    println!("Answer one: {}", answer_one);

    let sample_two = part_two(sample_connections.clone(), (11, 20), (10, 22), (12, 20), 7);
    println!("Sample two: {:?}", sample_two);

    let answer_two = part_two(connections.clone(), (47, 30), (29, 59), (56, 35), 2026);
    println!("Answer two: {:?}", answer_two);
}

fn parse_connections(input: &str) -> HashMap<u32, HashSet<u32>> {
    input.lines().fold(HashMap::new(), |mut builder, line| {
        let (source_str, targets_str) = line.split_once('-').expect("No hyphen found");
        let source: u32 = source_str.parse().expect("Source not an integer");
        let targets = targets_str
            .split(',')
            .map(|t| t.parse::<u32>().expect("Target not an integer"))
            .collect::<HashSet<_>>();

        builder.entry(source).or_default().extend(targets.clone());
        for target in targets {
            builder.entry(target).or_default().insert(source);
        }

        builder
    })
}

fn part_one(mut connections: HashMap<u32, HashSet<u32>>) -> u32 {
    while connections.len() > 1 {
        let edge_nodes = connections
            .keys()
            .cloned()
            .filter(|node| connections.get(node).unwrap().len() < 4)
            .collect::<Vec<_>>();
        for edge_node in edge_nodes {
            connections.remove(&edge_node);
            for neighbours in connections.values_mut() {
                (*neighbours).remove(&edge_node);
            }
        }
    }

    *connections.keys().next().unwrap()
}

fn part_two(
    connections: HashMap<u32, HashSet<u32>>,
    coords1: (i32, i32),
    coords2: (i32, i32),
    _coords3: (i32, i32),
    target: u32,
) -> (i32, i32) {
    let vector_map = form_vector_map(connections);

    // We know the grid is laid out orthogonally in some arrangement, so we only need to check which distance is bigger
    let vec1 = vector_map.get(&1).unwrap();
    let vec2 = vector_map.get(&2).unwrap();
    let vec_target = vector_map.get(&target).unwrap();
    if (coords2.0.abs_diff(coords1.0) < coords2.1.abs_diff(coords1.1))
        == (vec2.0.abs_diff(vec1.0) < vec2.1.abs_diff(vec1.1))
    {
        let scale_x = (coords2.0 - coords1.0) / (vec2.0 - vec1.0);
        let scale_y = (coords2.1 - coords1.1) / (vec2.1 - vec1.1);
        let dx = (vec_target.0 - vec1.0) * scale_x;
        let dy = (vec_target.1 - vec1.1) * scale_y;
        (coords1.0 + dx, coords1.1 + dy)
    } else {
        let scale_x = (coords2.0 - coords1.0) / (vec2.1 - vec1.1);
        let scale_y = (coords2.1 - coords1.1) / (vec2.0 - vec1.0);
        let dx = (vec_target.1 - vec1.1) * scale_x;
        let dy = (vec_target.0 - vec1.0) * scale_y;
        (coords1.0 + dx, coords1.1 + dy)
    }
}

fn form_vector_map(connections: HashMap<u32, HashSet<u32>>) -> HashMap<u32, (i32, i32)> {
    let mut vector_map = HashMap::new();

    // First, find a corner - that is any node with 2 neighbours
    let corner = connections
        .iter()
        .find(|&(_, neighbours)| neighbours.len() == 2)
        .expect("No corner?");
    vector_map.insert(*corner.0, (0, 0));

    // Assign its two neighbours to be (1, 0) and (0, 1) arbitrarily
    let xy_neighbours = Vec::from_iter(corner.1);
    let x_neighbour = xy_neighbours[0];
    let y_neighbour = xy_neighbours[1];
    vector_map.insert(*x_neighbour, (1, 0));
    vector_map.insert(*y_neighbour, (0, 1));

    // Create a searchfront of those two nodes' neighbours as a Deque. It's important we work breadth-first
    let x_neighbour_neighbours = connections.get(x_neighbour).unwrap();
    let y_neighbour_neighbours = connections.get(y_neighbour).unwrap();
    let mut searchfront: VecDeque<u32> = VecDeque::from_iter(
        x_neighbour_neighbours
            .iter()
            .cloned()
            .chain(y_neighbour_neighbours.iter().cloned()),
    );
    while let Some(node) = searchfront.pop_front() {
        if vector_map.contains_key(&node) {
            continue;
        }

        let neighbours = connections
            .get(&node)
            .expect("Node not in original connections");
        let (known_neighbours, unknown): (Vec<&u32>, Vec<&u32>) =
            neighbours.iter().partition(|n| vector_map.contains_key(n));

        match known_neighbours.len() {
            1 => {
                let &neighbour_coord = vector_map.get(known_neighbours.first().unwrap()).unwrap();
                assert_ne!(neighbour_coord.0, neighbour_coord.1);
                if neighbour_coord.0 > neighbour_coord.1 {
                    vector_map.insert(node, (neighbour_coord.0 + 1, neighbour_coord.1));
                } else {
                    vector_map.insert(node, (neighbour_coord.0, neighbour_coord.1 + 1));
                }
            }
            2 => {
                let &neighbour_coord_a = vector_map.get(known_neighbours.first().unwrap()).unwrap();
                let &neighbour_coord_b = vector_map.get(known_neighbours.get(1).unwrap()).unwrap();
                vector_map.insert(
                    node,
                    (
                        neighbour_coord_a.0.max(neighbour_coord_b.0),
                        neighbour_coord_a.1.max(neighbour_coord_b.1),
                    ),
                );
            }
            _ => panic!("0 or more than 2 known neighbours"),
        }

        searchfront.extend(unknown.iter().cloned());
    }

    vector_map
}
